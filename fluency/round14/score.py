#!/usr/bin/env python3
import importlib.util
import json
import os
import re
import sys

import content as C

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

FIELD_NAMES = {'A': ('field',), 'B': ('slidenum', 'date')}
FORM = {
    'A': '<field type=slidenum/> for the slide number, <field type=datetime1/> (or another date type) for a date',
    'B': '<slidenum/> for the slide number, <date type=datetime1/> (or another date type) for a date',
}
OBJECT_KEYS = {
    'shape': ('id', 'name', 'box', 'kind', 'font', 'size', 'color', 'fill'),
    'picture': ('id', 'name', 'box', 'src', 'crop', 'mask', 'alt'),
    'keep': ('id', 'kind', 'summary', 'box'),
}
MARKER_KEYS = ('box', 'font', 'size', 'color')
INLINE_OK = ('br', 'p', 'u')
OTHER_OBJECTS = ('line', 'group')
ATTR_AT = re.compile(r'\s*([A-Za-z][\w-]*)\s*=\s*(?:"([^"]*)"|([^\s"/>]+))')
TAG = re.compile(r'<\s*(/?)\s*([A-Za-z][\w-]*)([^<>]*?)\s*(/?)\s*>')
OBJ_LINE = re.compile(r'^<\s*(shape|picture|keep)\b')
SHAPE = re.compile(r'^<\s*shape\b((?:[^<>"]|"[^"]*")*?)\s*(?:/>|>(.*)</\s*shape\s*>)$')
SELF = re.compile(r'^<\s*(picture|keep)\b((?:[^<>"]|"[^"]*")*?)\s*/\s*>$')
MARKER = re.compile(r'^::\s*([A-Za-z][\w-]*)(.*?)::$')
NUMBER = re.compile(r'^-?(\d+(\.\d*)?|\.\d+)$')
SYNTAX_FLAGS = ('wrong_syntax', 'unknown_tag', 'bad_type', 'missing_attr', 'stray_attr', 'unclosed_tag',
                'field_in_attr', 'unknown_slot', 'duplicate_slot', 'empty_slot', 'missing_box', 'bad_box',
                'unknown_src', 'changed_id', 'invented_id', 'duplicate_id', 'unknown_layout', 'stray_text',
                'bad_object', 'bad_front_matter')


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
        self.used = set()
        self.mode = None
        self.pending = None
        self.ids = set()


def fmt_num(x):
    s = '%.1f' % x
    return s[:-2] if s.endswith('.0') else s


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


def parse_box(v, ln, ctx, where):
    parts = (v or '').split()
    if len(parts) != 4 or not all(NUMBER.match(p) for p in parts):
        ctx.add('bad_box', ln, 1, '%s box="%s": four numbers in points (x y width height), separated by spaces.'
                % (where, v))
        return None
    return [float(p) for p in parts]


def field_token(cand, closing, name, body, selfclose, ln, col, ctx):
    shown = '<%s%s%s%s>' % ('/' if closing else '', name, body, '/' if selfclose else '')
    if closing or not selfclose:
        ctx.add('unclosed_tag', ln, col, '%s: a field is one tag closed by />: %s.' % (shown, FORM[cand]))
        return '{{?}}'
    pairs, rest = scan_attrs(body)
    if rest:
        ctx.add('stray_attr', ln, col, '%s: "%s" is not a key=value pair.' % (shown, rest[:40]))
    a = {}
    for k, v in pairs:
        if k in a:
            ctx.add('stray_attr', ln, col, '%s: %s is written twice.' % (shown, k))
        a[k] = v
    allowed = () if (cand == 'B' and name == 'slidenum') else ('type',)
    for k in a:
        if k not in allowed:
            ctx.add('stray_attr', ln, col, '%s: "%s" is not an attribute of this tag (%s).' % (shown, k, FORM[cand]))
    if cand == 'B' and name == 'slidenum':
        return '{{slidenum}}'
    t = a.get('type')
    if t is None or t == '':
        ctx.add('missing_attr', ln, col, '%s: the tag needs its type (%s).' % (shown, FORM[cand]))
        return '{{?}}'
    known = C.FIELD_TYPES if cand == 'A' else C.DATE_TYPES
    if t not in known:
        if cand == 'B' and t == 'slidenum':
            hint = 'the slide number is <slidenum/>'
        else:
            hint = 'PowerPoint\'s fields are %s' % ('the slide number (slidenum) and the date types datetime1 to '
                                                     'datetime13' if cand == 'A' else
                                                     'the date types datetime1 to datetime13')
        ctx.add('bad_type', ln, col, '%s: type=%s is not a field PowerPoint has; %s.' % (shown, t, hint))
        return '{{?}}'
    return '{{%s}}' % t


def inline(text, ln, ctx):
    cand = ctx.cand
    out = []
    pos = 0
    for m in TAG.finditer(text):
        out.append(text[pos:m.start()])
        pos = m.end()
        closing, name, body, selfclose = m.group(1) == '/', m.group(2), m.group(3), m.group(4) == '/'
        col = m.start() + 1
        if name in FIELD_NAMES[cand]:
            out.append(field_token(cand, closing, name, body, selfclose, ln, col, ctx))
            continue
        out.append(m.group(0))
        other = FIELD_NAMES['B' if cand == 'A' else 'A']
        if name in other:
            ctx.add('wrong_syntax', ln, col, '<%s…>: a field is written %s.' % (name, FORM[cand]))
        elif name not in INLINE_OK:
            ctx.add('unknown_tag', ln, col, 'unknown tag <%s…> in text.' % name)
    out.append(text[pos:])
    return ''.join(out)


def has_field_tag(v):
    return re.search(r'<\s*/?\s*(field|slidenum|date)\b', v) is not None or '{{' in v


def check_ids(kind, a, sl, ln, ctx):
    i, n = a.get('id'), a.get('name')
    if kind == 'keep':
        if i is None:
            ctx.add('missing_attr', ln, 1, 'a <keep/> keeps its id.')
        return
    if (i is None) != (n is None):
        ctx.add('missing_attr', ln, 1, 'an object has both id and name (an existing one) or neither (a new one).')
        return
    if i is None:
        return
    n = dec(n)
    known_list = ctx.objects[sl.index] if sl.index < len(ctx.objects) else []
    known = {x: y for x, y in known_list}
    names = {y: x for x, y in known_list}
    if i not in known:
        if n in names:
            ctx.add('changed_id', ln, 1, '"%s" is id="%s"; keep an existing object\'s id and name.' % (n, names[n]))
        else:
            ctx.add('invented_id', ln, 1, 'id="%s" is not an object of this slide: a new object has no id or name.'
                    % i)
    elif known[i] != n:
        ctx.add('changed_id', ln, 1, 'id="%s" is the object named "%s"; keep an existing object\'s id and name.'
                % (i, known[i]))
    if i in sl.ids:
        ctx.add('duplicate_id', ln, 1, 'two objects of this slide have id="%s".' % i)
    sl.ids.add(i)


def read_object(s, ln, ctx, sl):
    st = s.strip()
    m = SHAPE.match(st)
    if m:
        kind, head, body = 'shape', m.group(1), m.group(2)
    else:
        m = SELF.match(st)
        if not m:
            ctx.add('bad_object', ln, 1, 'this line is not a whole object: <shape …>text</shape>, <picture …/> or '
                                         '<keep …/>.')
            return inline(s, ln, ctx)
        kind, head, body = m.group(1), m.group(2), None
    pairs, rest = scan_attrs(head)
    if rest:
        ctx.add('stray_attr', ln, 1, '"%s" is not a key="value" pair (a " inside a value is written &quot;).'
                % rest[:40])
    a = {}
    for k, v in pairs:
        if k in a:
            ctx.add('stray_attr', ln, 1, '%s is written twice.' % k)
        if k not in OBJECT_KEYS[kind]:
            ctx.add('stray_attr', ln, 1, '"%s" is not a %s attribute.' % (k, kind))
        if has_field_tag(v):
            ctx.add('field_in_attr', ln, 1, 'the %s attribute "%s" holds a field: a field is text, in a slot or a '
                                            'text box, never in an attribute.' % (kind, k))
        a[k] = v
    check_ids(kind, a, sl, ln, ctx)
    if 'box' in a:
        parse_box(a['box'], ln, ctx, 'the %s\'s' % kind)
    elif kind != 'keep':
        ctx.add('missing_box', ln, 1, 'a %s needs its box.' % kind)
    if kind == 'picture':
        src = (a.get('src') or '').strip()
        if not src:
            ctx.add('missing_attr', ln, 1, 'a picture has a src, one of the file\'s images.')
        elif src not in ctx.images:
            ctx.add('unknown_src', ln, 1, 'src="%s" is not one of the file\'s images; they are %s.'
                    % (src, ', '.join(ctx.images)))
    if body is None:
        return s.rstrip()
    indent = s[:len(s) - len(s.lstrip())]
    return indent + st[:m.start(2)] + inline(body, ln, ctx) + st[m.end(2):]


def close_pending(sl, ctx):
    if sl.pending is not None:
        name, ln = sl.pending
        ctx.add('empty_slot', ln, 1, 'the marker ::%s:: holds nothing: write its text after it, or delete the marker '
                                     'to leave the slot empty.' % name)
        sl.pending = None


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
    for i in range(end + 1, len(lines)):
        ln, s = i + 1, lines[i].rstrip()
        st = s.strip()
        if st == '---':
            close_pending(sl, ctx)
            sl = Slide(sl.index + 1)
            items.append(s)
            continue
        if not st:
            items.append(s)
            continue
        if st.startswith('layout:'):
            name = st[7:].strip().strip('"\'')
            if name not in ctx.layouts:
                ctx.add('unknown_layout', ln, 1, 'layout "%s" is not one of the file\'s layouts.' % name)
            sl.layout = name
            items.append(s)
            continue
        m = MARKER.match(st)
        if m:
            name = m.group(1)
            close_pending(sl, ctx)
            if name == 'notes':
                sl.mode = 'notes'
                items.append(s)
                continue
            if sl.layout in ctx.layouts and name not in ctx.layouts[sl.layout]:
                ctx.add('unknown_slot', ln, 1, 'layout %s has no slot "%s"; its slots are %s.'
                        % (sl.layout, name, ', '.join(ctx.layouts[sl.layout]) or 'none'))
            if name in sl.used:
                ctx.add('duplicate_slot', ln, 1, 'the slot %s is written twice on this slide.' % name)
            sl.used.add(name)
            pairs, rest = scan_attrs(m.group(2))
            if rest:
                ctx.add('stray_attr', ln, 1, '"%s" is not a key=value pair on the marker.' % rest[:40])
            for k, v in pairs:
                if k not in MARKER_KEYS:
                    ctx.add('stray_attr', ln, 1, '"%s" is not a marker attribute.' % k)
                if has_field_tag(v):
                    ctx.add('field_in_attr', ln, 1, 'a field is text after the marker, not in its attributes.')
                if k == 'box':
                    parse_box(v, ln, ctx, 'the marker\'s')
            if has_field_tag(rest):
                ctx.add('field_in_attr', ln, 1, 'a field is text after the marker, not inside it.')
            sl.mode = ('slot', name)
            sl.pending = (name, ln)
            items.append(s)
            continue
        if OBJ_LINE.match(st):
            close_pending(sl, ctx)
            items.append(read_object(s, ln, ctx, sl))
            sl.mode = None
            continue
        om = re.match(r'^<\s*([A-Za-z][\w-]*)', st)
        if om and om.group(1) in OTHER_OBJECTS:
            close_pending(sl, ctx)
            ctx.add('unknown_tag', ln, 1, 'this file has no <%s> objects.' % om.group(1))
            items.append(s)
            sl.mode = None
            continue
        if sl.mode is None:
            ctx.add('stray_text', ln, 1, 'a line of text outside a slot (text goes after a slot\'s marker or in a '
                                         'text box).')
            items.append(inline(s, ln, ctx))
            continue
        sl.pending = None
        items.append(inline(s, ln, ctx))
    close_pending(sl, ctx)
    return {'fm': fm, 'items': items}, ctx


def field_tag(t, cand):
    if cand == 'A':
        return '<field type=%s/>' % t
    return '<slidenum/>' if t == 'slidenum' else '<date type=%s/>' % t


def render_line(line, cand):
    return C.TOKEN.sub(lambda m: field_tag(m.group(1), cand), line)


def render(model, cand):
    out = ['---'] + model['fm'] + ['---']
    out += [render_line(l, cand) for l in model['items']]
    return '\n'.join(out) + '\n'


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


def sem_attrs(body):
    pairs, rest = scan_attrs(body)
    d = {}
    for k, v in pairs:
        v = dec(v)
        if k == 'box':
            try:
                v = [round(float(x), 1) for x in v.split()]
            except ValueError:
                v = ws(v)
        else:
            v = ws(v)
        d[k] = v
    if rest:
        d['?'] = ws(rest)
    return d


def sem_line(line):
    st = line.strip()
    m = MARKER.match(st)
    if m:
        return ['marker', m.group(1), sem_attrs(m.group(2))]
    m = SHAPE.match(st)
    if m:
        return ['shape', sem_attrs(m.group(1)), ws(m.group(2)) if m.group(2) is not None else None]
    m = SELF.match(st)
    if m:
        return [m.group(1), sem_attrs(m.group(2))]
    return ['text', ws(st)]


def semantic(model):
    return {'fm': [ws(l) for l in model['fm']], 'items': [sem_line(l) for l in model['items'] if l.strip()]}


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
