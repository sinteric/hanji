#!/usr/bin/env python3
"""Round 11 scorer. Usage: python3 score.py <unit_id> <answers.json>

Prints {"results": [{task_id, valid, landed, error, chars, flags, detail}]}.

Both candidates parse into one model: the front matter's lines, then a list of items. An item is ('raw', line) for
every line that is not a chart (slide separators, slots, shapes, pictures, tables, sheets, data blocks, blank
lines) or ('chart', attributes and data). Edits are applied with round 2's apply_edits. A write lands when the
parsed file equals the brief; an edit lands when the parsed file equals the gold parse; a read lands when its
ANSWER matches the expected tokens; a refusal lands on the refusal task.

Compared: blank lines are dropped and whitespace in a line is collapsed. A Presentation chart's values are
compared as numbers (1.20 is 1.2) and an empty value is a gap. A Spreadsheet chart's references are compared
without `$` and without the quotes around a sheet name, a one-cell range `A1:A1` is the cell A1, and a series
name is a reference or a text. Attributes may come in any order and `type` and `at` may be quoted.
"""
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

TYPES = ('column', 'stacked-column', 'percent-column', 'bar', 'stacked-bar', 'percent-bar', 'line',
         'stacked-line', 'area', 'stacked-area', 'pie', 'doughnut', 'scatter')
ATTR = re.compile(r'([A-Za-z][\w-]*)\s*=\s*(?:"([^"]*)"|(\S+))')
CHART_OPEN = re.compile(r'^<chart(\s[^<>]*?)?\s*(/?)>$')
NUMBER = re.compile(r'^-?(\d+(\.\d*)?|\.\d+)([eE][-+]?\d+)?$')
BOX_NUM = re.compile(r'^-?\d+(\.\d+)?$')
DELIM = re.compile(r'^\|(\s*:?-{3,}:?\s*\|)+$')
CELL = r'\$?([A-Za-z]{1,3})\$?(\d+)'
REF = re.compile(r"^(?:'([^']+)'|([^'!\s:]+))!" + CELL + r'(?::' + CELL + r')?$')
AT = re.compile(r'^' + CELL + r'$')
PRES_KEYS = {'A': ('id', 'name', 'box', 'type', 'title'),
             'B': ('id', 'name', 'box', 'type', 'title', 'categories', 'series')}
SHEET_KEYS = {'A': ('type', 'title', 'at'), 'B': ('type', 'title', 'at', 'categories', 'series')}
PRES_TAGS = ('shape', 'picture', 'keep', 'line', 'group', 'table', 'chart')
SHEET_TAGS = ('sheet', 'format', 'table', 'merge', 'note', 'hyperlink', 'validation', 'conditional-format',
              'shape', 'group', 'keep', 'data', 'chart')
SHEET_HEADER = ['series', 'categories', 'values']


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
        self.dec = unit['decision']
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


def fmt_num(x):
    s = '%.1f' % x
    return s[:-2] if s.endswith('.0') else s


def unescape(v):
    return v.replace('&quot;', '"').replace('&amp;', '&')


def escape(v):
    return v.replace('&', '&amp;').replace('"', '&quot;')


def q(v):
    return v if re.fullmatch(r'[^\s"]+', v) else '"%s"' % v


def tag_attrs(body, keys, ln, ctx):
    """The tag's attributes in order of writing; an unknown one, or text that is no attribute, is an error."""
    out = {}
    for m in ATTR.finditer(body or ''):
        k = m.group(1)
        v = unescape(m.group(2) if m.group(2) is not None else m.group(3))
        if k in out:
            ctx.add('bad_value', ln, 1, '%s is written twice.' % k)
        if k not in keys:
            if k in ('categories', 'series') and ctx.cand == 'A':
                ctx.add('wrong_syntax', ln, 1, 'a chart\'s data is the table under its tag, not "%s".' % k)
            else:
                ctx.add('invented_attr', ln, 1, '"%s" is not a chart attribute; they are %s.' % (k, ', '.join(keys)))
            continue
        out[k] = v
    rest = ATTR.sub('', body or '').strip()
    if rest:
        ctx.add('bad_value', ln, 1, 'in the chart tag, "%s" is not a key=value pair (a " inside a value is '
                                    'written &quot;).' % rest[:40])
    return out


def split_cells(s):
    """A pipe row's cells, None for a cell with nothing between its pipes (`||`)."""
    st = s.strip()
    inner = st[1:-1] if st.endswith('|') and len(st) > 1 else st[1:]
    return [None if c == '' else c.strip() for c in inner.split('|')]


# ---------------------------------------------------------------- Presentation charts

def check_value(v, ln, ctx, where):
    if v == '':
        return None
    if not NUMBER.match(v):
        ctx.add('bad_value', ln, 1, '%s: "%s" is not a number (plain digits, a - and a decimal point; an empty '
                                    'value is a gap).' % (where, v))
    return v


def pres_data_A(rows, ln0, ctx):
    cats, series = [], []
    if len(rows) < 3 or not DELIM.match(rows[1][1]):
        ctx.add('bad_table', ln0, 1, 'a chart\'s table is a header row, a delimiter row (|---|---|), then one row '
                                     'per category.')
        return cats, series
    header = split_cells(rows[0][1])
    for c in header[1:]:
        if not c:
            ctx.add('bad_table', rows[0][0], 1, 'every series has a name in the header row.')
    series = [[c or '', []] for c in header[1:]]
    for ln, s in rows[2:]:
        cells = split_cells(s)
        if None in cells:
            ctx.add('bad_table', ln, 1, 'a chart\'s table has no merged cells (||); an empty cell is |  |.')
            cells = ['' if c is None else c for c in cells]
        if len(cells) != len(header):
            ctx.add('count_mismatch', ln, 1, 'this row has %d cells for %d columns: a category\'s name, then one '
                                             'value per series.' % (len(cells), len(header)))
            cells = (cells + [''] * len(header))[:len(header)]
        if not cells[0]:
            ctx.add('bad_value', ln, 1, 'every category has a name.')
        cats.append(cells[0])
        for k, v in enumerate(cells[1:]):
            series[k][1].append(check_value(v, ln, ctx, 'series %s' % series[k][0]))
    return cats, series


def pres_data_B(attrs, ln, ctx):
    cats, series = [], []
    if 'categories' not in attrs or 'series' not in attrs:
        ctx.add('missing_attr', ln, 1, 'a chart has categories and series.')
        return cats, series
    cats = [c.strip() for c in attrs['categories'].split('|')]
    for c in cats:
        if not c:
            ctx.add('bad_value', ln, 1, 'every category has a name.')
    for part in attrs['series'].split(';'):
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
        if len(vs) != len(cats):
            ctx.add('count_mismatch', ln, 1, 'series %s has %d values for %d categories.' % (name, len(vs),
                                                                                           len(cats)))
        series.append([name, vs])
    if not series:
        ctx.add('missing_attr', ln, 1, 'a chart has at least one series.')
    return cats, series


def pres_chart(attrs, rows, ln, ctx, slide_ids):
    c = {'id': attrs.get('id'), 'name': attrs.get('name'), 'type': attrs.get('type'), 'title': attrs.get('title'),
         'box': None}
    if (c['id'] is None) != (c['name'] is None):
        ctx.add('missing_attr', ln, 1, 'a chart has both id and name (an existing one) or neither (a new one).')
    if c['id'] is not None:
        known = {i: n for i, n in ctx.unit.get('chart_ids', [])}
        names = {n: i for i, n in ctx.unit.get('chart_ids', [])}
        if c['id'] not in known:
            if c['name'] in names:
                ctx.add('changed_id', ln, 1, 'chart "%s" is id="%s"; keep an existing chart\'s id and name.'
                        % (c['name'], names[c['name']]))
            else:
                ctx.add('invented_id', ln, 1, 'id="%s" is not a chart of this file: a new chart has no id or name.'
                        % c['id'])
        elif known[c['id']] != c['name']:
            ctx.add('changed_id', ln, 1, 'id="%s" is the chart named "%s"; keep an existing chart\'s id and name.'
                    % (c['id'], known[c['id']]))
        if c['id'] in slide_ids:
            ctx.add('duplicate_id', ln, 1, 'two objects of this slide have id="%s".' % c['id'])
        slide_ids.add(c['id'])
    if 'box' not in attrs:
        ctx.add('missing_attr', ln, 1, 'a chart needs a box.')
    else:
        parts = attrs['box'].split()
        if len(parts) != 4 or not all(BOX_NUM.match(p) for p in parts):
            ctx.add('bad_value', ln, 1, 'box="%s": four numbers in points, separated by spaces.' % attrs['box'])
        else:
            c['box'] = [float(p) for p in parts]
    check_type(c, ln, ctx)
    if ctx.cand == 'A':
        c['cats'], c['series'] = pres_data_A(rows, ln, ctx)
    else:
        c['cats'], c['series'] = pres_data_B(attrs, ln, ctx)
    return c


def check_type(c, ln, ctx):
    if c['type'] is None:
        ctx.add('missing_attr', ln, 1, 'a chart needs a type.')
    elif c['type'] not in TYPES:
        ctx.add('bad_type', ln, 1, 'type=%s is not a chart type; the types are %s.' % (c['type'], ', '.join(TYPES)))
    if c['title'] == '':
        c['title'] = None


def render_pres_chart(c, cand):
    attrs = []
    if c.get('id') is not None:
        attrs.append('id="%s" name="%s"' % (c['id'], c['name']))
    attrs.append('box="%s"' % ' '.join(fmt_num(x) for x in c['box']))
    attrs.append('type=%s' % q(c['type']))
    if c.get('title') is not None:
        attrs.append('title="%s"' % escape(c['title']))
    if cand == 'B':
        attrs.append('categories="%s"' % escape('|'.join(c['cats'])))
        attrs.append('series="%s"' % escape('; '.join(
            '%s: %s' % (n, '|'.join('' if v is None else v for v in vs)) for n, vs in c['series'])))
        return ['<chart %s/>' % ' '.join(attrs)]
    out = ['<chart %s>' % ' '.join(attrs), '|  |' + ''.join(' %s |' % n for n, _ in c['series']),
           '|' + '---|' * (len(c['series']) + 1)]
    for k, cat in enumerate(c['cats']):
        out.append('| %s |' % cat + ''.join('  |' if vs[k] is None else ' %s |' % vs[k] for _, vs in c['series']))
    out.append('</chart>')
    return out


# ---------------------------------------------------------------- Spreadsheet charts

def ref_cells(m):
    c1, r1 = m.group(3).upper(), int(m.group(4))
    c2, r2_ = (m.group(5).upper(), int(m.group(6))) if m.group(5) else (c1, r1)
    return c1, r1, c2, r2_


def col_num(c):
    n = 0
    for ch in c:
        n = n * 26 + ord(ch) - 64
    return n


def check_ref(v, kind, ln, ctx, sheets):
    """Checks a reference; returns its number of cells, or None when it is not a usable reference."""
    m = REF.match(v.strip())
    if not m:
        ctx.add('bad_range', ln, 1, '%s "%s" is not a reference such as 매출!$B$4:$B$13 (with its sheet).'
                % (kind, v))
        return None
    sheet = m.group(1) or m.group(2)
    if sheet not in sheets:
        ctx.add('unknown_sheet', ln, 1, '%s "%s": the workbook has no sheet "%s"; its sheets are %s.'
                % (kind, v, sheet, ', '.join(sheets)))
        return None
    c1, r1, c2, r2_ = ref_cells(m)
    w = abs(col_num(c2) - col_num(c1)) + 1
    h = abs(r2_ - r1) + 1
    if kind == 'name' and w * h != 1:
        ctx.add('bad_range', ln, 1, 'a series name is one cell or a text in quotes, not the range "%s".' % v)
        return None
    if w > 1 and h > 1:
        ctx.add('bad_range', ln, 1, '%s "%s" spans several rows and columns: one column or one row.' % (kind, v))
        return None
    return w * h


def is_literal(v):
    v = v.strip()
    return len(v) >= 2 and v[0] == '"' and v[-1] == '"'


def sheet_series(name, cats, vals, ln, ctx, sheets):
    if not name:
        ctx.add('bad_value', ln, 1, 'every series has a name: a cell or a text in quotes.')
    elif not is_literal(name):
        check_ref(name, 'name', ln, ctx, sheets)
    nc = check_ref(cats, 'categories', ln, ctx, sheets)
    nv = check_ref(vals, 'values', ln, ctx, sheets)
    if nc is not None and nv is not None and nc != nv:
        ctx.add('count_mismatch', ln, 1, 'values %s has %d cells for %d categories (%s).' % (vals, nv, nc, cats))
    return [name, cats, vals]


def split_series_B(part):
    m = re.match(r'^(.*?):\s+(\S.*)$', part)
    if m:
        return m.group(1).strip(), m.group(2).strip()
    for k, ch in enumerate(part):
        if ch == ':' and '!' in part[k + 1:] and part[:k].strip():
            return part[:k].strip(), part[k + 1:].strip()
    return None


def sheet_chart(attrs, rows, ln, ctx, sheets, in_sheet):
    c = {'type': attrs.get('type'), 'title': attrs.get('title'), 'at': attrs.get('at'), 'series': []}
    if not in_sheet:
        ctx.add('outside_sheet', ln, 1, 'a chart is written inside the <sheet> block it is drawn on.')
    if c['at'] is None:
        ctx.add('missing_attr', ln, 1, 'a chart needs at, the cell of its top-left corner.')
    elif not AT.match(c['at']):
        ctx.add('bad_range', ln, 1, 'at=%s: one cell, such as H5.' % c['at'])
    check_type(c, ln, ctx)
    if ctx.cand == 'A':
        if len(rows) < 3 or not DELIM.match(rows[1][1]):
            ctx.add('bad_table', ln, 1, 'a chart\'s table is the header | series | categories | values |, a '
                                        'delimiter row, then one row per series.')
            return c
        if [x.lower() if x else x for x in split_cells(rows[0][1])] != SHEET_HEADER:
            ctx.add('bad_table', rows[0][0], 1, 'the header row is | series | categories | values |.')
        for rl, s in rows[2:]:
            cells = split_cells(s)
            if len(cells) != 3 or None in cells:
                ctx.add('bad_table', rl, 1, 'a series row has three cells: name, categories, values.')
                continue
            c['series'].append(sheet_series(cells[0], cells[1], cells[2], rl, ctx, sheets))
        return c
    if 'categories' not in attrs or 'series' not in attrs:
        ctx.add('missing_attr', ln, 1, 'a chart has categories and series.')
        return c
    cats = attrs['categories'].strip()
    for part in attrs['series'].split(';'):
        part = part.strip()
        if not part:
            continue
        sp = split_series_B(part)
        if sp is None:
            ctx.add('bad_value', ln, 1, 'a series is "name: values"; "%s" is not.' % part[:60])
            continue
        c['series'].append(sheet_series(sp[0], cats, sp[1], ln, ctx, sheets))
    if not c['series']:
        ctx.add('missing_attr', ln, 1, 'a chart has at least one series.')
    return c


def render_sheet_chart(c, cand):
    attrs = ['type=%s' % q(c['type'])]
    if c.get('title') is not None:
        attrs.append('title="%s"' % escape(c['title']))
    attrs.append('at=%s' % q(c['at']))
    if cand == 'B':
        attrs.append('categories=%s' % q(escape(c['series'][0][1])))
        attrs.append('series="%s"' % escape('; '.join('%s: %s' % (n, v) for n, _, v in c['series'])))
        return ['<chart %s/>' % ' '.join(attrs)]
    out = ['<chart %s>' % ' '.join(attrs), '| series | categories | values |', '|---|---|---|']
    for n, cats, v in c['series']:
        out.append('| %s | %s | %s |' % (n, cats, v))
    out.append('</chart>')
    return out


# ---------------------------------------------------------------- the file

def render(model, cand, dec):
    out = ['---'] + model['fm'] + ['---']
    for it in model['items']:
        if it[0] == 'raw':
            out.append(it[1])
        elif dec == 'pres-charts':
            out.extend(render_pres_chart(it[1], cand))
        else:
            out.extend(render_sheet_chart(it[1], cand))
    return '\n'.join(out) + '\n'


def block_end(lines, i, close):
    j = i + 1
    while j < len(lines) and lines[j].strip() != close and lines[j].strip().startswith('|'):
        j += 1
    if j < len(lines) and lines[j].strip() == close:
        return j + 1
    return j


def parse(text, unit):
    ctx = Ctx(unit)
    dec = ctx.dec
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
    sheets = [m.group(1) for m in (re.match(r'^<sheet\s+name="([^"]*)"', l.strip()) for l in lines) if m]
    keys = PRES_KEYS[ctx.cand] if dec == 'pres-charts' else SHEET_KEYS[ctx.cand]
    known_tags = PRES_TAGS if dec == 'pres-charts' else SHEET_TAGS
    items = []
    slide_ids = set()
    in_sheet = False
    i = end + 1
    while i < len(lines):
        ln, s = i + 1, lines[i].rstrip()
        st = s.strip()
        m = CHART_OPEN.match(st)
        if m:
            closed = m.group(2) == '/'
            attrs = tag_attrs(m.group(1), keys, ln, ctx)
            rows = []
            j = i + 1
            if ctx.cand == 'A':
                if closed:
                    ctx.add('wrong_syntax', ln, 1, 'a chart is <chart …>, its table, then </chart> on its own line.')
                while j < len(lines) and lines[j].strip().startswith('|'):
                    rows.append((j + 1, lines[j].strip()))
                    j += 1
                if not closed:
                    if j < len(lines) and lines[j].strip() == '</chart>':
                        j += 1
                    else:
                        ctx.add('unclosed_tag', ln, 1, 'this <chart> is not closed by a </chart> line right after '
                                                       'its table\'s last row.')
            elif not closed:
                ctx.add('wrong_syntax', ln, 1, 'a chart is one <chart …/> line closed by />.')
            if dec == 'pres-charts':
                c = pres_chart(attrs, rows, ln, ctx, slide_ids)
            else:
                c = sheet_chart(attrs, rows, ln, ctx, sheets, in_sheet)
            items.append(('chart', c))
            i = j
            continue
        if st.startswith('<table') or st.startswith('<data'):
            close = '</table>' if st.startswith('<table') else '</data>'
            j = block_end(lines, i, close)
            for k in range(i, j):
                items.append(('raw', lines[k].rstrip()))
            i = j
            continue
        if st.startswith('|'):
            ctx.add('stray_row', ln, 1, 'a table row outside a table or a chart.')
        elif st == '</chart>':
            ctx.add('wrong_syntax' if ctx.cand == 'B' else 'stray_row', ln, 1, '</chart> without its chart.')
        elif dec == 'pres-charts' and st == '---':
            slide_ids = set()
        elif st.startswith('<sheet'):
            in_sheet = True
        elif st == '</sheet>':
            in_sheet = False
        elif st.startswith('<'):
            tm = re.match(r'<\s*/?\s*([A-Za-z][\w-]*)', st)
            if not tm or tm.group(1) not in known_tags:
                ctx.add('unknown_tag', ln, 1, 'unknown tag: %s' % st[:40])
        items.append(('raw', s))
        i += 1
    return {'fm': fm, 'items': items}, ctx


# ---------------------------------------------------------------- comparison

def num(v):
    if v is None or v == '':
        return None
    try:
        return round(float(v), 9)
    except ValueError:
        return v


def norm_ref(v):
    v = (v or '').strip()
    if is_literal(v):
        return ['text', re.sub(r'\s+', ' ', v[1:-1]).strip()]
    m = REF.match(v)
    if not m:
        return ['bad', v]
    c1, r1, c2, r2_ = ref_cells(m)
    return ['ref', m.group(1) or m.group(2), '%s%d' % (c1, r1), '%s%d' % (c2, r2_)]


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


def semantic(model, dec):
    out = {'fm': [ws(l) for l in model['fm']], 'items': []}
    for it in model['items']:
        if it[0] == 'raw':
            if it[1].strip():
                out['items'].append(['raw', ws(it[1])])
            continue
        c = it[1]
        title = ws(c.get('title')) or None
        if dec == 'pres-charts':
            out['items'].append(['chart', {
                'id': c['id'], 'name': c['name'], 'box': [round(x, 1) for x in c['box'] or []], 'type': c['type'],
                'title': title, 'cats': [ws(x) for x in c['cats']],
                'series': [[ws(n), [num(v) for v in vs]] for n, vs in c['series']]}])
        else:
            out['items'].append(['chart', {
                'type': c['type'], 'title': title, 'at': (c['at'] or '').replace('$', '').upper(),
                'series': [[norm_ref(n), norm_ref(cats), norm_ref(v)] for n, cats, v in c['series']]}])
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
    s = ntext(s).replace('`', '').replace('"', '').replace("'", '').replace('$', '').replace('–', '-')
    s = s.replace(' ', '').lower()
    if NUMBER.match(s):
        return float(s)
    return s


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


def score_answer(unit_id, answers):
    unit = load_unit(unit_id)
    gold = load_gold(unit_id)
    dec = unit['decision']
    by_id = {a['task_id']: a for a in answers.get('answers', []) if isinstance(a, dict) and 'task_id' in a}
    results = []
    for task in unit['tasks']:
        tid = task['task_id']
        a = by_id.get(tid)
        res = {'task_id': tid, 'valid': False, 'landed': False, 'error': '', 'chars': 0, 'flags': [], 'detail': ''}
        results.append(res)
        if a is None:
            res['error'] = 'no answer for this task.'
            res['flags'] = ['missing_answer']
            continue
        g = gold[tid]
        if is_refusal(a):
            res['chars'] = len(a['text'])
            if a.get('edits'):
                res['error'] = 'a refusal is "text": "REFUSE: <reason>" with "edits": []; this answer has both.'
                res['flags'] = ['bad_refusal']
                continue
            res['valid'] = True
            if is_refusal(g):
                res['landed'] = True
            else:
                res['flags'] = ['wrong_refusal']
                res['detail'] = 'refused a task that can be done with this file\'s syntax.'
            continue
        if is_refusal(g):
            res['flags'] = ['not_refused']
            res['detail'] = 'this task cannot be done; the answer should be REFUSE: …'
            res['chars'] = edit_chars(a)
            edits = a.get('edits')
            if isinstance(edits, list):
                text, flag, _ = apply_edits(unit['seed'], edits)
                if not flag:
                    _, ctx = parse(text, unit)
                    res['flags'] += sorted(ctx.flags - {'not_refused'})
            continue
        if task['kind'] == 'read':
            t = a.get('text')
            res['chars'] = len(t or '')
            if not isinstance(t, str) or not t.strip().upper().startswith('ANSWER:'):
                res['error'] = 'a read answer is `ANSWER: …`.'
                res['flags'] = ['wrong_answer_kind']
                continue
            res['valid'] = True
            if read_ok(t, task['expect']):
                res['landed'] = True
            else:
                res['flags'] = ['not_landed']
                res['detail'] = 'got %s, want %s' % (ntext(t)[:120], ntext(task['expect'])[:120])
            continue
        if task['kind'] == 'write':
            t = a.get('text')
            res['chars'] = len(t or '')
            if not isinstance(t, str):
                res['error'] = 'a write task is answered with "text": the complete new file.'
                res['flags'] = ['wrong_answer_kind']
                continue
            wunit = dict(unit, chart_ids=[])
            model, ctx = parse(t, wunit)
            if ctx.errors:
                res['error'] = ctx.error_text()
                res['flags'] = sorted(ctx.flags)
                continue
            res['valid'] = True
            want, _ = parse(g['text'], wunit)
            if semantic(model, dec) == semantic(want, dec):
                res['landed'] = True
            else:
                res['flags'] = ['brief_unmet']
                res['detail'] = first_diff(semantic(model, dec), semantic(want, dec))
            continue
        edits = a.get('edits')
        if not isinstance(edits, list):
            res['error'] = ('this is an edit task: answer with "edits", a list of {"old", "new"} pairs '
                            '(or refuse it with "text": "REFUSE: <reason>" and "edits": []).')
            res['flags'] = ['wrong_answer_kind']
            res['chars'] = len(a.get('text') or '')
            continue
        res['chars'] = edit_chars(a)
        text, flag, msg = apply_edits(unit['seed'], edits)
        if flag:
            res['error'] = msg
            res['flags'] = [flag]
            continue
        model, ctx = parse(text, unit)
        if ctx.errors:
            res['error'] = ctx.error_text()
            res['flags'] = sorted(ctx.flags)
            continue
        res['valid'] = True
        if text == unit['seed']:
            res['flags'] = ['no_change']
            res['detail'] = 'the edits left the file unchanged.'
            continue
        gtext, gflag, _ = apply_edits(unit['seed'], g['edits'])
        want, wctx = parse(gtext, unit)
        if gflag or wctx.errors:
            raise RuntimeError('gold answer for %s is broken: %s' % (tid, wctx.error_text() if wctx.errors else gflag))
        if semantic(model, dec) == semantic(want, dec):
            res['landed'] = True
        else:
            res['flags'] = ['not_landed']
            res['detail'] = first_diff(semantic(model, dec), semantic(want, dec))
    return results


def main():
    if len(sys.argv) != 3:
        print('usage: python3 score.py <unit_id> <answers.json>', file=sys.stderr)
        sys.exit(2)
    answers = json.load(open(sys.argv[2], encoding='utf-8'))
    print(json.dumps({'results': score_answer(sys.argv[1], answers)}, ensure_ascii=False, indent=1))


if __name__ == '__main__':
    main()
