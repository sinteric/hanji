#!/usr/bin/env python3
import importlib.util
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
UNITS = os.path.join(HERE, 'data', 'units')
GOLD = os.path.join(HERE, 'data', 'gold')

_spec = importlib.util.spec_from_file_location('hanji_r2score', os.path.join(HERE, '..', 'round2', 'score.py'))
r2 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(r2)

count_occ = r2.count_occ
apply_edits = r2.apply_edits
first_diff = r2.first_diff
ntext = r2.ntext
MAX_ERRORS = r2.MAX_ERRORS
REFUSE = 'REFUSE:'

_s12 = importlib.util.spec_from_file_location('hanji_r12score', os.path.join(HERE, '..', 'round12', 'score.py'))
r12 = importlib.util.module_from_spec(_s12)
_s12.loader.exec_module(r12)
PRESETS = r12.PRESETS

TYPES = ('column', 'stacked-column', 'percent-column', 'bar', 'stacked-bar', 'percent-bar', 'line',
         'stacked-line', 'area', 'stacked-area', 'pie', 'doughnut', 'scatter')
LOOKS = ('header-row', 'total-row', 'banded-rows', 'first-column', 'last-column', 'banded-columns')
FMT_KEYS = ('font', 'size', 'color')
KEYS = {
    'picture': ('id', 'name', 'slot', 'box', 'src', 'crop', 'mask', 'alt'),
    'table': ('id', 'name', 'slot', 'box', 'cols', 'style', 'look') + FMT_KEYS,
    'chart': ('id', 'name', 'slot', 'box', 'type', 'title', 'categories', 'series'),
}
ACCEPTS = {'content': ('picture', 'table', 'chart'), 'picture': ('picture',), 'table': ('table',),
           'chart': ('chart',), 'text': ()}
FORM = {
    'A': {'slot': '::picture box="…"::, then <picture src="…" crop="…" mask="…" alt="…"/> on the next line',
          'free': '<picture id="…" name="…" box="…" src="…" crop="…" mask="…" alt="…"/>'},
    'B': {'slot': '<picture id="…" name="…" slot=picture box="…" src="…" crop="…" mask="…" alt="…"/>, with no '
                  'marker for that slot',
          'free': '<picture id="…" name="…" box="…" src="…" crop="…" mask="…" alt="…"/>'},
}
ATTR_AT = re.compile(r'\s*([A-Za-z][\w-]*)\s*=\s*(?:"([^"]*)"|([^\s"]+))')
OBJ_TAG = re.compile(r'^<\s*(picture|chart|table)\b(.*?)(/?)\s*>$')
MARKER = re.compile(r'^::\s*([A-Za-z][\w-]*)(.*?)::$')
NUMBER = re.compile(r'^-?(\d+(\.\d*)?|\.\d+)$')
CROP_NUM = re.compile(r'^-?\d+(\.\d0*)?$')
DELIM = re.compile(r'^\|(\s*:?-{3,}:?\s*\|)+$')
OTHER_TAGS = ('shape', 'keep', 'line', 'group')
SYNTAX_FLAGS = ('wrong_syntax', 'unknown_slot', 'duplicate_slot', 'wrong_slot_kind', 'slot_conflict', 'empty_slot',
                'missing_box', 'missing_attr', 'stray_attr', 'bad_box', 'unknown_src', 'bad_crop', 'bad_mask',
                'bad_value', 'bad_type', 'count_mismatch', 'bad_table', 'unclosed_tag', 'changed_id', 'invented_id',
                'duplicate_id', 'unknown_tag', 'unknown_layout', 'stray_row', 'stray_text')


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
        self.images = list(unit['images'])
        self.layouts = {name: {s: [k, b] for s, k, b in slots} for name, slots in unit['layouts']}
        self.objects = unit.get('objects', [])
        self.errors = []
        self.flags = set()

    def add(self, flag, line, col, msg):
        self.flags.add(flag)
        self.errors.append((flag, line, col, msg))

    def error_text(self):
        out = ['line %d, column %d: %s' % (l, c, m) for _, l, c, m in self.errors[:MAX_ERRORS]]
        if len(self.errors) > MAX_ERRORS:
            out.append('(%d more errors)' % (len(self.errors) - MAX_ERRORS))
        return '\n'.join(out)


class Slide:
    def __init__(self, index):
        self.index = index
        self.layout = None
        self.used = {}
        self.mode = None
        self.pending = None
        self.ids = set()


def fmt_num(x):
    s = '%.1f' % x
    return s[:-2] if s.endswith('.0') else s


def enc(v):
    return v.replace('&', '&amp;').replace('"', '&quot;')


def dec(v):
    return v.replace('&quot;', '"').replace('&amp;', '&')


def scan_attrs(body):
    out = []
    pos = 0
    while True:
        m = ATTR_AT.match(body, pos)
        if not m:
            break
        out.append((m.group(1), m.group(2) if m.group(2) is not None else m.group(3)))
        pos = m.end()
    return out, body[pos:].strip()


def split_cells(s):
    st = s.strip()
    inner = st[1:-1] if st.endswith('|') and len(st) > 1 else st[1:]
    return [None if c == '' else c.strip() for c in inner.split('|')]


def parse_box(v, ln, ctx, where):
    parts = (v or '').split()
    if len(parts) != 4 or not all(NUMBER.match(p) for p in parts):
        ctx.add('bad_box', ln, 1, '%s box="%s": four numbers in points (x y width height), separated by spaces.'
                % (where, v))
        return None
    return [float(p) for p in parts]


def slot_info(ctx, sl, name):
    return ctx.layouts.get(sl.layout or '', {}).get(name)


def close_pending(sl, ctx):
    if sl.pending is not None:
        name, ln = sl.pending
        if ctx.cand == 'B':
            msg = ('the marker ::%s:: holds nothing: a slot with text has its text after the marker, and an object '
                   'fills a slot by naming it with slot=, with no marker.' % name)
        else:
            msg = 'the marker ::%s:: holds nothing: write the slot\'s text or its object right after it.' % name
        ctx.add('empty_slot', ln, 1, msg)
        sl.pending = None


def check_slot_name(name, sl, ln, ctx):
    info = slot_info(ctx, sl, name)
    if sl.layout in ctx.layouts and info is None:
        ctx.add('unknown_slot', ln, 1, 'layout %s has no slot "%s"; its slots are %s.'
                % (sl.layout, name, ', '.join(ctx.layouts[sl.layout]) or 'none'))
    return info


def check_accepts(kind, name, info, ln, ctx):
    if info is not None and kind not in ACCEPTS[info[0]]:
        what = {'text': 'text only', 'content': 'text, a picture, a table or a chart', 'picture': 'a picture only',
                'table': 'a table only', 'chart': 'a chart only'}[info[0]]
        ctx.add('wrong_slot_kind', ln, 1, 'the slot %s takes %s, not a %s.' % (name, what, kind))


def check_id(o, sl, ln, ctx):
    if (o['id'] is None) != (o['name'] is None):
        ctx.add('missing_attr', ln, 1, 'an object has both id and name (an existing one) or neither (a new one).')
        return
    if o['id'] is None:
        return
    known_list = ctx.objects[sl.index] if sl.index < len(ctx.objects) else []
    known = {i: n for i, n in known_list}
    names = {n: i for i, n in known_list}
    if o['id'] not in known:
        if o['name'] in names:
            ctx.add('changed_id', ln, 1, '"%s" is id="%s"; keep an existing object\'s id and name.'
                    % (o['name'], names[o['name']]))
        else:
            ctx.add('invented_id', ln, 1, 'id="%s" is not an object of this slide: a new object has no id or name.'
                    % o['id'])
    elif known[o['id']] != o['name']:
        ctx.add('changed_id', ln, 1, 'id="%s" is the object named "%s"; keep an existing object\'s id and name.'
                % (o['id'], known[o['id']]))
    if o['id'] in sl.ids:
        ctx.add('duplicate_id', ln, 1, 'two objects of this slide have id="%s".' % o['id'])
    sl.ids.add(o['id'])


def check_picture(o, a, ln, ctx):
    o['src'] = (a.get('src') or '').strip() or None
    o['crop'] = a.get('crop')
    o['mask'] = a.get('mask')
    o['alt'] = dec(a['alt']) if a.get('alt') is not None else None
    if o['src'] is None:
        ctx.add('missing_attr', ln, 1, 'a picture has a src, one of the file\'s images.')
    elif o['src'] not in ctx.images:
        ctx.add('unknown_src', ln, 1, 'src="%s" is not one of the file\'s images; they are %s.'
                % (o['src'], ', '.join(ctx.images)))
    c = o['crop']
    if c is not None:
        parts = c.split()
        ok = len(parts) == 4 and all(CROP_NUM.match(x) for x in parts)
        if ok:
            l, t, r, b = (float(x) for x in parts)
            ok = l + r < 100 and t + b < 100
        if not ok:
            ctx.add('bad_crop', ln, 1, 'crop="%s": four numbers, the percent cut off the left, top, right and bottom, '
                                       'at most one decimal each, left and right (and top and bottom) together under '
                                       '100.' % c)
    if o['mask'] is not None and o['mask'] not in PRESETS:
        ctx.add('bad_mask', ln, 1, 'mask=%s is not a DrawingML preset shape name (ellipse, roundRect, hexagon, …).'
                % o['mask'])


def check_value(v, ln, ctx, where):
    if v == '':
        return None
    if not NUMBER.match(v):
        ctx.add('bad_value', ln, 1, '%s: "%s" is not a number (plain digits, a - and a decimal point; an empty '
                                    'value is a gap).' % (where, v))
    return v


def check_chart(o, a, ln, ctx):
    o['type'] = a.get('type')
    o['title'] = dec(a['title']) if a.get('title') not in (None, '') else None
    o['cats'], o['series'] = [], []
    if o['type'] is None:
        ctx.add('missing_attr', ln, 1, 'a chart needs a type.')
    elif o['type'] not in TYPES:
        ctx.add('bad_type', ln, 1, 'type=%s is not a chart type; the types are %s.' % (o['type'], ', '.join(TYPES)))
    if 'categories' not in a or 'series' not in a:
        ctx.add('missing_attr', ln, 1, 'a chart has categories and series.')
        return
    o['cats'] = [c.strip() for c in dec(a['categories']).split('|')]
    if not all(o['cats']):
        ctx.add('bad_value', ln, 1, 'every category has a name.')
    for part in dec(a['series']).split(';'):
        part = part.strip()
        if not part:
            continue
        if ':' not in part:
            ctx.add('bad_value', ln, 1, 'a series is "name: value|value|…"; "%s" has no colon.' % part[:40])
            continue
        name, vals = part.split(':', 1)
        name = name.strip()
        if not name:
            ctx.add('bad_value', ln, 1, 'every series has a name.')
        vs = [check_value(v.strip(), ln, ctx, 'series %s' % name) for v in vals.split('|')]
        if len(vs) != len(o['cats']):
            ctx.add('count_mismatch', ln, 1, 'series %s has %d values for %d categories.' % (name, len(vs),
                                                                                           len(o['cats'])))
        o['series'].append([name, vs])
    if not o['series']:
        ctx.add('missing_attr', ln, 1, 'a chart has at least one series.')


def check_table(o, a, rows, ln, ctx):
    o['style'] = dec(a['style']) if a.get('style') is not None else None
    o['look'] = a.get('look')
    o['fmt'] = {k: a[k] for k in FMT_KEYS if k in a}
    o['cols'] = []
    o['rows'] = []
    cols = (a.get('cols') or '').split()
    if not cols or not all(NUMBER.match(c) for c in cols):
        ctx.add('bad_value', ln, 1, 'cols="%s": each column\'s width in points, separated by spaces.'
                % a.get('cols', ''))
    else:
        o['cols'] = [float(c) for c in cols]
    for tok in (o['look'] or '').split():
        if tok not in LOOKS:
            ctx.add('bad_value', ln, 1, 'look: "%s" is not a style option; they are %s.' % (tok, ', '.join(LOOKS)))
    if len(rows) < 2 or not DELIM.match(rows[1][1]):
        ctx.add('bad_table', ln, 1, 'a table is a header row, a delimiter row (|---|---|), then one line per row.')
        return
    header = split_cells(rows[0][1])
    n = len(header)
    for rl, s in [rows[0]] + rows[2:]:
        cells = split_cells(s)
        if len(cells) != n:
            ctx.add('count_mismatch', rl, 1, 'this row has %d cells for %d columns.' % (len(cells), n))
        o['rows'].append(['' if c is None else c for c in cells])
    if o['cols'] and len(o['cols']) != n:
        ctx.add('count_mismatch', ln, 1, 'cols gives %d widths for %d columns.' % (len(o['cols']), n))
    if o['cols'] and o['box'] and abs(sum(o['cols']) - o['box'][2]) > 0.6:
        ctx.add('bad_value', ln, 1, 'cols add up to %s, but the box is %s wide: the widths add up to the box\'s '
                                    'width.' % (fmt_num(sum(o['cols'])), fmt_num(o['box'][2])))


def read_object(lines, i, ctx, sl, marker):
    ln = i + 1
    st = lines[i].strip()
    m = OBJ_TAG.match(st)
    kind, body, closed = m.group(1), m.group(2), m.group(3) == '/'
    j = i + 1
    rows = []
    if kind == 'table':
        if closed:
            ctx.add('wrong_syntax', ln, 1, 'a table is <table …>, its rows, then </table> on its own line.')
        while j < len(lines) and lines[j].strip().startswith('|'):
            rows.append((j + 1, lines[j].strip()))
            j += 1
        if j < len(lines) and lines[j].strip() == '</table>':
            j += 1
        else:
            ctx.add('unclosed_tag', ln, 1, 'this <table> is not closed by a </table> line right after its last row.')
    elif not closed:
        ctx.add('wrong_syntax', ln, 1, 'a %s is one tag closed by />.' % kind)
    pairs, rest = scan_attrs(body)
    if rest:
        ctx.add('stray_attr', ln, 1, '"%s" is not a key="value" pair (a " inside a value is written &quot;).'
                % rest[:40])
    a = {}
    for k, v in pairs:
        if k in a:
            ctx.add('stray_attr', ln, 1, '%s is written twice.' % k)
            continue
        if k not in KEYS[kind]:
            ctx.add('stray_attr', ln, 1, '"%s" is not a %s attribute; they are %s.'
                    % (k, kind, ', '.join(x for x in KEYS[kind] if ctx.cand == 'B' or x != 'slot')))
            continue
        a[k] = v
    o = {'kind': kind, 'id': a.get('id'), 'name': dec(a['name']) if a.get('name') is not None else None,
         'slot': None, 'box': None}
    if ctx.cand == 'A':
        if 'slot' in a:
            ctx.add('wrong_syntax', ln, 1, 'a slot\'s object is written under its marker: %s.' % FORM['A']['slot'])
        if marker is not None:
            name, mbox = marker
            o['slot'] = name
            o['box'] = mbox
            o['id'] = o['name'] = None
            if any(k in a for k in ('id', 'name', 'box')):
                ctx.add('wrong_syntax', ln, 1, 'a slot\'s object line has no id, name or box; its box is on the '
                                               'marker: %s.' % FORM['A']['slot'])
            check_accepts(kind, name, slot_info(ctx, sl, name), ln, ctx)
        else:
            if 'box' in a:
                o['box'] = parse_box(a['box'], ln, ctx, 'the %s\'s' % kind)
            elif o['id'] is None and 'slot' not in a:
                if isinstance(sl.mode, tuple):
                    ctx.add('slot_conflict', ln, 1, 'this %s has no box and follows the text of ::%s::: a slot holds '
                                                    'text or one object, not both.' % (kind, sl.mode[1]))
                elif sl.mode == 'slotobj':
                    ctx.add('slot_conflict', ln, 1, 'this %s has no box and follows a slot\'s object: a slot holds '
                                                    'one object.' % kind)
                else:
                    ctx.add('missing_box', ln, 1, 'a new %s on the slide needs its box; in a slot it is written '
                                                  'under the slot\'s marker.' % kind)
            elif o['id'] is not None:
                ctx.add('missing_box', ln, 1, 'the %s needs its box.' % kind)
            check_id(o, sl, ln, ctx)
    else:
        if 'box' in a:
            o['box'] = parse_box(a['box'], ln, ctx, 'the %s\'s' % kind)
        if 'slot' in a:
            name = a['slot'].strip()
            o['slot'] = name
            info = check_slot_name(name, sl, ln, ctx)
            if name in sl.used:
                if sl.used[name] == 'text':
                    ctx.add('slot_conflict', ln, 1, 'the slot %s already holds text: a slot holds text or one '
                                                    'object, not both.' % name)
                else:
                    ctx.add('slot_conflict', ln, 1, 'another object already fills the slot %s: a slot holds one '
                                                    'object.' % name)
            sl.used[name] = 'obj'
            check_accepts(kind, name, info, ln, ctx)
        elif o['box'] is None:
            ctx.add('missing_box', ln, 1, 'a %s that fills no slot needs its box; one in a slot names it with '
                                          'slot=.' % kind)
        check_id(o, sl, ln, ctx)
    if kind == 'picture':
        check_picture(o, a, ln, ctx)
    elif kind == 'chart':
        check_chart(o, a, ln, ctx)
    else:
        check_table(o, a, rows, ln, ctx)
    return o, j


def is_object(st):
    return OBJ_TAG.match(st) is not None


def parse(text, unit):
    ctx = Ctx(unit)
    lines = text.split('\n')
    if lines and lines[-1] == '':
        lines = lines[:-1]
    if not lines or lines[0].strip() != '---':
        ctx.add('bad_front_matter', 1, 1, 'the file starts with its front matter between two --- lines.')
        return {'fm': [], 'items': []}, ctx
    try:
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == '---')
    except StopIteration:
        ctx.add('bad_front_matter', 1, 1, 'the front matter is not closed by ---.')
        return {'fm': [], 'items': []}, ctx
    fm = [l.rstrip() for l in lines[1:end]]
    items = []
    sl = Slide(0)
    i = end + 1
    while i < len(lines):
        ln, s = i + 1, lines[i].rstrip()
        st = s.strip()
        if st == '---':
            close_pending(sl, ctx)
            sl = Slide(sl.index + 1)
            items.append(('raw', s))
            i += 1
            continue
        if not st:
            items.append(('raw', s))
            i += 1
            continue
        if st.startswith('layout:'):
            name = st[7:].strip().strip('"\'')
            if name not in ctx.layouts:
                ctx.add('unknown_layout', ln, 1, 'layout "%s" is not one of the file\'s layouts.' % name)
            sl.layout = name
            items.append(('raw', s))
            i += 1
            continue
        m = MARKER.match(st)
        if m:
            name = m.group(1)
            close_pending(sl, ctx)
            if name == 'notes':
                sl.mode = 'notes'
                items.append(('raw', s))
                i += 1
                continue
            info = check_slot_name(name, sl, ln, ctx)
            if name in sl.used:
                ctx.add('duplicate_slot' if sl.used[name] == 'text' else 'slot_conflict', ln, 1,
                        'the slot %s is written twice on this slide.' % name)
            pairs, rest = scan_attrs(m.group(2))
            if rest:
                ctx.add('stray_attr', ln, 1, '"%s" is not a key=value pair on the marker.' % rest[:40])
            attrs = dict(pairs)
            for k in attrs:
                if k not in ('box',) + FMT_KEYS:
                    ctx.add('stray_attr', ln, 1, '"%s" is not a marker attribute.' % k)
            mbox = parse_box(attrs['box'], ln, ctx, 'the marker\'s') if 'box' in attrs else None
            nxt = lines[i + 1].strip() if i + 1 < len(lines) else ''
            if ctx.cand == 'A' and is_object(nxt):
                if any(k in attrs for k in FMT_KEYS):
                    ctx.add('stray_attr', ln, 1, 'a marker holding an object has only its box.')
                sl.used[name] = 'obj'
                o, j = read_object(lines, i + 1, ctx, sl, (name, mbox))
                items.append(('obj', o))
                sl.mode = 'slotobj'
                i = j
                continue
            sl.used[name] = 'text'
            sl.mode = ('text', name)
            sl.pending = (name, ln)
            items.append(('raw', s))
            i += 1
            continue
        if is_object(st):
            close_pending(sl, ctx)
            o, j = read_object(lines, i, ctx, sl, None)
            items.append(('obj', o))
            sl.mode = None
            i = j
            continue
        if st.startswith('|'):
            ctx.add('stray_row', ln, 1, 'a table row outside a table.')
        elif st.startswith('<') and st != '<p/>':
            tm = re.match(r'<\s*/?\s*([A-Za-z][\w-]*)', st)
            if not tm or tm.group(1) not in OTHER_TAGS:
                ctx.add('unknown_tag', ln, 1, 'unknown tag: %s' % st[:40])
            close_pending(sl, ctx)
            sl.mode = None
        elif isinstance(sl.mode, tuple):
            sl.pending = None
        elif sl.mode == 'notes':
            pass
        elif sl.mode == 'slotobj':
            ctx.add('slot_conflict', ln, 1, 'this text follows a slot\'s object: a slot holds text or one object, '
                                            'not both.')
        else:
            ctx.add('stray_text', ln, 1, 'a line of text outside a slot (text goes after a slot\'s marker).')
        items.append(('raw', s))
        i += 1
    close_pending(sl, ctx)
    return {'fm': fm, 'items': items}, ctx


def box_attr(b):
    return 'box="%s"' % ' '.join(fmt_num(x) for x in b)


def render_object(o, cand):
    in_slot = o.get('slot') is not None
    attrs = []
    out = []
    if cand == 'A' and in_slot:
        out.append('::%s%s::' % (o['slot'], ' ' + box_attr(o['box']) if o.get('box') else ''))
    else:
        if o.get('id') is not None:
            attrs.append('id="%s" name="%s"' % (o['id'], enc(o['name'])))
        if in_slot:
            attrs.append('slot=%s' % o['slot'])
        if o.get('box'):
            attrs.append(box_attr(o['box']))
    if o['kind'] == 'picture':
        attrs.append('src="%s"' % o['src'])
        for k in ('crop', 'mask'):
            if o.get(k) is not None:
                attrs.append('%s="%s"' % (k, o[k]))
        if o.get('alt') is not None:
            attrs.append('alt="%s"' % enc(o['alt']))
        out.append('<picture %s/>' % ' '.join(attrs))
    elif o['kind'] == 'chart':
        attrs.append('type=%s' % o['type'])
        if o.get('title') is not None:
            attrs.append('title="%s"' % enc(o['title']))
        attrs.append('categories="%s"' % enc('|'.join(o['cats'])))
        attrs.append('series="%s"' % enc('; '.join(
            '%s: %s' % (n, '|'.join('' if v is None else v for v in vs)) for n, vs in o['series'])))
        out.append('<chart %s/>' % ' '.join(attrs))
    else:
        attrs.append('cols="%s"' % ' '.join(c if isinstance(c, str) else fmt_num(c) for c in o['cols']))
        if o.get('style') is not None:
            attrs.append('style="%s"' % enc(o['style']))
        if o.get('look'):
            attrs.append('look="%s"' % o['look'])
        for k in FMT_KEYS:
            if k in o.get('fmt', {}):
                attrs.append('%s=%s' % (k, o['fmt'][k]))
        out.append('<table %s>' % ' '.join(attrs))
        rows = o['rows']
        out.append('| ' + ' | '.join(rows[0]) + ' |')
        out.append('|' + '---|' * len(rows[0]))
        for r in rows[1:]:
            out.append('| ' + ' | '.join(r) + ' |')
        out.append('</table>')
    return out


def render(model, cand):
    out = ['---'] + model['fm'] + ['---']
    for it in model['items']:
        if it[0] == 'raw':
            out.append(it[1])
        else:
            out.extend(render_object(it[1], cand))
    return '\n'.join(out) + '\n'


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


def num(v):
    if v is None or v == '':
        return None
    try:
        return round(float(v), 9)
    except ValueError:
        return v


def norm_crop(c):
    if c is None:
        return None
    try:
        v = [round(float(x), 1) for x in c.split()]
    except ValueError:
        return ws(c)
    return None if all(x == 0 for x in v) else v


def sem_object(o):
    d = {'kind': o['kind'], 'slot': o.get('slot'),
         'box': [round(x, 1) for x in o['box']] if o.get('box') else None}
    if o.get('slot') is None:
        d['id'] = o.get('id')
        d['name'] = o.get('name')
    if o['kind'] == 'picture':
        mask = o.get('mask')
        d.update(src=ws(o.get('src')), crop=norm_crop(o.get('crop')), mask=None if mask in (None, 'rect') else mask,
                 alt=ws(o.get('alt')) or None)
    elif o['kind'] == 'chart':
        d.update(type=o.get('type'), title=ws(o.get('title')) or None, cats=[ws(x) for x in o.get('cats', [])],
                 series=[[ws(n), [num(v) for v in vs]] for n, vs in o.get('series', [])])
    else:
        d.update(cols=[round(float(x), 1) for x in o.get('cols', [])], style=ws(o.get('style')) or None,
                 look=sorted((o.get('look') or '').split()), fmt=o.get('fmt', {}),
                 rows=[[ws(c) for c in r] for r in o.get('rows', [])])
    return d


def semantic(model):
    out = {'fm': [ws(l) for l in model['fm']], 'items': []}
    for it in model['items']:
        if it[0] == 'raw':
            if it[1].strip():
                out['items'].append(['raw', ws(it[1])])
        else:
            out['items'].append(['obj', sem_object(it[1])])
    return out


def is_refusal(a):
    t = a.get('text')
    return isinstance(t, str) and t.strip().upper().startswith(REFUSE)


def load_unit(unit_id):
    with open(os.path.join(UNITS, unit_id + '.json'), encoding='utf-8') as f:
        return json.load(f)


def load_gold(unit_id):
    with open(os.path.join(GOLD, unit_id + '.json'), encoding='utf-8') as f:
        return {a['task_id']: a for a in json.load(f)['answers']}


def read_token(s):
    s = ntext(s).replace('&quot;', '')
    for ch in '`"\'':
        s = s.replace(ch, '')
    return s.replace(' ', '').lower()


def read_ok(got, want):
    def toks(s):
        s = ntext(s)
        if s.upper().startswith('ANSWER:'):
            s = s[7:]
        return [read_token(x) for x in s.split('|')]
    return toks(got) == toks(want)


def edit_chars(a):
    return len(a.get('text') or '') + sum(len(e.get('old') or '') + len(e.get('new') or '')
                                          for e in (a.get('edits') or []) if isinstance(e, dict))


def answer_text(a, seed):
    edits = a.get('edits')
    if isinstance(edits, list) and edits:
        return apply_edits(seed, edits)
    t = a.get('text')
    if isinstance(t, str) and t.lstrip().startswith('---'):
        return t, None, ''
    if isinstance(edits, list):
        return apply_edits(seed, edits)
    return None, 'wrong_answer_kind', ('this task is answered with "edits", a list of {"old", "new"} pairs (or '
                                       'refused with "text": "REFUSE: <reason>" and "edits": []).')


def score_task(unit, task, g, a):
    tid = task['task_id']
    res = {'task_id': tid, 'valid': False, 'landed': False, 'error': '', 'chars': 0, 'flags': [], 'detail': ''}
    if a is None:
        res['error'] = 'no answer for this task.'
        res['flags'] = ['missing_answer']
        return res
    if is_refusal(a):
        res['chars'] = len(a['text'])
        if a.get('edits'):
            res['error'] = 'a refusal is "text": "REFUSE: <reason>" with "edits": []; this answer has both.'
            res['flags'] = ['bad_refusal']
            return res
        res['valid'] = True
        if is_refusal(g):
            res['landed'] = True
        else:
            res['flags'] = ['wrong_refusal']
            res['detail'] = 'refused a task that can be done with this file\'s syntax.'
        return res
    if is_refusal(g):
        res['flags'] = ['not_refused']
        res['detail'] = 'this task cannot be done; the answer should be REFUSE: …'
        res['chars'] = edit_chars(a)
        text, flag, _ = answer_text(a, unit['seed'])
        if not flag and text is not None:
            _, ctx = parse(text, unit)
            res['flags'] += sorted(ctx.flags)
            if ctx.errors:
                res['error'] = ctx.error_text()
        return res
    if task['kind'] == 'read':
        t = a.get('text')
        res['chars'] = len(t or '')
        if not isinstance(t, str) or not t.strip().upper().startswith('ANSWER:'):
            res['error'] = 'a read answer is `ANSWER: …`.'
            res['flags'] = ['wrong_answer_kind']
            return res
        res['valid'] = True
        if read_ok(t, task['expect']):
            res['landed'] = True
        else:
            res['flags'] = ['not_landed']
            res['detail'] = 'got %s, want %s' % (ntext(t)[:120], ntext(task['expect'])[:120])
        return res
    res['chars'] = edit_chars(a)
    text, flag, msg = answer_text(a, unit['seed'])
    if flag:
        res['error'] = msg
        res['flags'] = [flag]
        return res
    model, ctx = parse(text, unit)
    if ctx.errors:
        res['error'] = ctx.error_text()
        res['flags'] = sorted(ctx.flags)
        return res
    res['valid'] = True
    if text == unit['seed']:
        res['flags'] = ['no_change']
        res['detail'] = 'the edits left the file unchanged.'
        return res
    gtext, gflag, _ = apply_edits(unit['seed'], g['edits'])
    want, wctx = parse(gtext, unit)
    if gflag or wctx.errors:
        raise RuntimeError('gold answer for %s is broken: %s' % (tid, wctx.error_text() if wctx.errors else gflag))
    got_s, want_s = semantic(model), semantic(want)
    if got_s == want_s:
        res['landed'] = True
        return res
    res['flags'] = ['brief_unmet' if task['kind'] == 'write' else 'not_landed']
    res['detail'] = first_diff(got_s, want_s)
    return res


def score_unit(unit, gold, answers):
    by_id = {a['task_id']: a for a in answers.get('answers', []) if isinstance(a, dict) and 'task_id' in a}
    return [score_task(unit, t, gold[t['task_id']], by_id.get(t['task_id'])) for t in unit['tasks']]


def score_answer(unit_id, answers):
    return score_unit(load_unit(unit_id), load_gold(unit_id), answers)


def main():
    if len(sys.argv) != 3:
        print('usage: python3 score.py <unit_id> <answers.json>', file=sys.stderr)
        sys.exit(2)
    with open(sys.argv[2], encoding='utf-8') as f:
        answers = json.load(f)
    print(json.dumps({'results': score_answer(sys.argv[1], answers)}, ensure_ascii=False, indent=1))


if __name__ == '__main__':
    main()
