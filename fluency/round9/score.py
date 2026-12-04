#!/usr/bin/env python3
"""Round 9 scorer. Usage: python3 score.py <unit_id> <answers.json>

Prints {"results": [{task_id, valid, landed, error, chars, flags, detail}]}.

Both candidates parse into one model: the front matter's lines, then slides, each a list of items. An item is
('raw', line) for every line that is not a table (layout, slot markers and their text, shapes, pictures,
placeholders) or ('table', attributes, rows). Edits are applied with round 2's apply_edits. A write lands when the
parsed file equals the brief; an edit lands when the parsed file equals the gold parse; a read lands when its
ANSWER matches the expected tokens (whitespace collapsed, a `pt` after a number ignored); a refusal lands on the
refusal task. Whitespace in a cell is collapsed, a cell's `{…}` keys are compared in any order, a row's `{…}`
counts as written on each of its cells, and `look` is compared as a set.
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

ATTR = re.compile(r'([A-Za-z][\w-]*)\s*=\s*(?:"([^"]*)"|(\S+))')
TABLE_OPEN = re.compile(r'^<table(\s[^<>]*?)?\s*(/?)>$')
NUM = r'-?\d+(?:\.\d+)?'
LEN = re.compile(r'^(\d+(?:\.\d+)?)pt$')
COLOUR = re.compile(r'^(#[0-9A-Fa-f]{6}|(tx1|tx2|bg1|bg2|lt1|lt2|dk1|dk2|accent[1-6]|hlink)([+-]\d{1,3}%)?)$')
BORDER = re.compile(r'^(none|\d+(?:\.\d+)?pt (solid|dashed|dotted|double) \S+)$')
DELIM = re.compile(r'^\|(\s*:?-{3,}:?\s*\|)+$')
CELL_PROPS = re.compile(r'^\{([^{}]*)\}\s*')
ROW_PROPS = re.compile(r'\|\s*\{([^{}]*)\}\s*$')
RUN_PROPS = re.compile(r'\]\{([^{}]*)\}')
OBJECT_TAGS = ('shape', 'picture', 'keep', 'line', 'group')
TABLE_KEYS = ('id', 'name', 'box', 'cols', 'style', 'look', 'font', 'size', 'color')
LOOKS = ('header-row', 'total-row', 'banded-rows', 'first-column', 'last-column', 'banded-columns')
CELL_KEYS = ('fill', 'border', 'border-top', 'border-right', 'border-bottom', 'border-left', 'valign')
RUN_KEYS = ('font', 'size', 'color')
STYLES = (
    'No Style, No Grid', 'No Style, Table Grid', 'Themed Style 1 - Accent 1', 'Light Style 1 - Accent 1',
    'Light Style 2 - Accent 1', 'Medium Style 1 - Accent 1', 'Medium Style 2', 'Medium Style 2 - Accent 1',
    'Medium Style 2 - Accent 2', 'Medium Style 2 - Accent 6', 'Medium Style 3 - Accent 1', 'Medium Style 4',
    'Dark Style 1 - Accent 1')
LEFT = '||'
UP = '^^'


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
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


# ---------------------------------------------------------------- numbers

def fmt_num(x):
    s = '%.1f' % x
    return s[:-2] if s.endswith('.0') else s


def nums(v, n, ln, ctx, key):
    parts = (v or '').split()
    if (n and len(parts) != n) or not parts or not all(re.fullmatch(NUM, p) for p in parts):
        ctx.add('bad_value', ln, 1, '%s="%s": %s numbers in points, separated by spaces.'
                % (key, v, 'four' if n == 4 else 'one per column,'))
        return None
    return [float(p) for p in parts]


# ---------------------------------------------------------------- rendering

def q(v):
    return v if re.fullmatch(r'[^\s"]+', v) else '"%s"' % v


def cell_str(c):
    if isinstance(c, str):
        return c
    props, text = c
    head = ' '.join('%s=%s' % (k, q(v)) for k, v in props.items())
    return ('{%s} %s' % (head, text)).strip() if head else text


def render_table(t, cand):
    attrs = []
    if t.get('id') is not None:
        attrs.append('id="%s" name="%s"' % (t['id'], t['name']))
    attrs.append('box="%s"' % ' '.join(fmt_num(x) for x in t['box']))
    attrs.append('cols="%s"' % ' '.join(fmt_num(x) for x in t['cols']))
    attrs.append('style="%s"' % t['style'])
    if t.get('look'):
        attrs.append('look="%s"' % ' '.join(x for x in LOOKS if x in t['look']))
    fmt = t.get('fmt', [])
    for k, v in (fmt.items() if isinstance(fmt, dict) else fmt):
        attrs.append('%s=%s' % (k, q(v)))
    out = ['<table %s%s>' % (' '.join(attrs), '/' if cand == 'B' else '')]
    for i, row in enumerate(t['rows']):
        s = '|'
        for c in row:
            c = cell_str(c)
            s += '|' if c == LEFT else '  |' if c == '' else ' %s |' % c
        out.append(s)
        if i == 0:
            out.append('|' + '---|' * len(t['cols']))
    if cand == 'A':
        out.append('</table>')
    return out


def render(model, cand):
    out = ['---'] + model['fm'] + ['---', '']
    for k, slide in enumerate(model['slides']):
        if k:
            out += ['', '---', '']
        for it in slide:
            if it[0] == 'raw':
                out.append(it[1])
            else:
                out.extend(render_table(it[1], cand))
    return '\n'.join(out) + '\n'


# ---------------------------------------------------------------- parsing

def parse_props(body, keys, ln, ctx, what):
    out = {}
    for m in ATTR.finditer(body):
        k, v = m.group(1), m.group(2) if m.group(2) is not None else m.group(3)
        if k not in keys:
            ctx.add('invented_attr', ln, 1, '"%s" is not a %s key; %s keys: %s.' % (k, what, what, ', '.join(keys)))
            continue
        if k in ('fill', 'color') and not COLOUR.match(v):
            ctx.add('bad_value', ln, 1, '%s=%s is not a colour (#RRGGBB or a theme colour such as accent1+40%%).'
                    % (k, v))
        elif k.startswith('border') and not BORDER.match(v):
            ctx.add('bad_value', ln, 1, '%s="%s": a border is "<width>pt <style> <colour>" or none.' % (k, v))
        elif k == 'valign' and v not in ('top', 'middle', 'bottom'):
            ctx.add('bad_value', ln, 1, 'valign is top, middle or bottom.')
        elif k == 'size' and not LEN.match(v):
            ctx.add('bad_value', ln, 1, 'size is in points, as 18pt.')
        out[k] = v
    rest = ATTR.sub('', body).strip()
    if rest:
        ctx.add('bad_value', ln, 1, 'in {%s}: only key=value pairs.' % body)
    return out


def split_cells(s):
    """Cells of a pipe row, '||' marking a cell merged into the one on its left."""
    inner = s.strip()[1:-1] if s.strip().endswith('|') else s.strip()[1:]
    return [LEFT if c == '' else c.strip() for c in inner.split('|')]


def parse_cell(c, ln, ctx):
    if c in (LEFT, UP):
        return c
    props = {}
    m = CELL_PROPS.match(c)
    if m:
        props = parse_props(m.group(1), CELL_KEYS, ln, ctx, 'cell')
        c = c[m.end():]
    for rm in RUN_PROPS.finditer(c):
        parse_props(rm.group(1), RUN_KEYS, ln, ctx, 'text')
    return props, re.sub(r'\s+', ' ', c).strip()


def parse_table(tag, rows, ln0, ctx):
    attrs = {}
    for m in ATTR.finditer(tag or ''):
        attrs[m.group(1)] = m.group(2) if m.group(2) is not None else m.group(3)
    t = {'id': attrs.get('id'), 'name': attrs.get('name'), 'style': attrs.get('style'), 'fmt': {}}
    for k in attrs:
        if k not in TABLE_KEYS:
            ctx.add('invented_attr', ln0, 1, '"%s" is not a table attribute; they are %s.' % (k, ', '.join(TABLE_KEYS)))
    if (t['id'] is None) != (t['name'] is None):
        ctx.add('missing_attr', ln0, 1, 'a table has both id and name (an existing one) or neither (a new one).')
    if t['id'] is not None and t['id'] not in ctx.unit.get('table_ids', []):
        ctx.add('invented_id', ln0, 1, 'id="%s" is not a table of this file: a new table has no id or name.' % t['id'])
    for k in ('box', 'cols', 'style'):
        if k not in attrs:
            ctx.add('missing_attr', ln0, 1, 'a table needs box, cols and style.')
    t['box'] = nums(attrs.get('box'), 4, ln0, ctx, 'box') if 'box' in attrs else None
    t['cols'] = nums(attrs.get('cols'), 0, ln0, ctx, 'cols') if 'cols' in attrs else None
    if t['style'] is not None and t['style'] not in STYLES:
        ctx.add('unknown_style', ln0, 1, 'style "%s" is not a table style; the styles are %s.'
                % (t['style'], ', '.join(STYLES)))
    look = (attrs.get('look') or '').split()
    for x in look:
        if x not in LOOKS:
            ctx.add('bad_value', ln0, 1, 'look holds %s.' % ', '.join(LOOKS))
    t['look'] = sorted(set(look))
    for k in ('font', 'size', 'color'):
        if k in attrs:
            t['fmt'][k] = parse_props('%s="%s"' % (k, attrs[k]), RUN_KEYS, ln0, ctx, 'text')[k] if attrs[k] else ''
    if len(rows) < 2 or not DELIM.match(rows[1][1].strip()):
        ctx.add('bad_table', ln0, 1, 'a table is a header row, a delimiter row (|---|---|), then its rows.')
        t['rows'] = []
        return t
    grid = []
    for k, (ln, s) in enumerate(rows):
        if k == 1:
            continue
        rp = {}
        m = ROW_PROPS.search(s)
        if m and s[:m.start() + 1].strip().endswith('|'):
            rp = parse_props(m.group(1), CELL_KEYS, ln, ctx, 'cell')
            s = s[:m.start() + 1]
        cells = [parse_cell(c, ln, ctx) for c in split_cells(s)]
        if rp:
            cells = [c if c in (LEFT, UP) else (dict(rp, **c[0]), c[1]) for c in cells]
        if cells and cells[0] == LEFT:
            ctx.add('bad_table', ln, 1, 'a row cannot start with ||.')
        if not grid and UP in cells:
            ctx.add('bad_table', ln, 1, 'the header row has no cell above it to merge into (^^).')
        grid.append(cells)
    n = len(grid[0]) if grid else 0
    for k, cells in enumerate(grid):
        if len(cells) != n:
            ctx.add('bad_table', rows[k + (1 if k else 0)][0], 1,
                    'every row has one cell per column: %d here, %d in the header row.' % (len(cells), n))
    if t['cols'] is not None and len(t['cols']) != n:
        ctx.add('bad_cols', ln0, 1, 'cols has %d widths for %d columns.' % (len(t['cols']), n))
    elif t['cols'] and t['box'] and abs(sum(t['cols']) - t['box'][2]) > 1:
        ctx.add('bad_cols', ln0, 1, 'the columns add up to %spt but the box is %spt wide: they must be equal.'
                % (fmt_num(sum(t['cols'])), fmt_num(t['box'][2])))
    t['rows'] = grid
    return t


def parse(text, unit):
    ctx = Ctx(unit)
    lines = text.split('\n')
    if not lines or lines[0].strip() != '---':
        ctx.add('bad_front_matter', 1, 1, 'the file starts with its front matter between two --- lines.')
        return {'fm': [], 'slides': []}, ctx
    try:
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == '---')
    except StopIteration:
        ctx.add('bad_front_matter', 1, 1, 'the front matter is not closed by ---.')
        return {'fm': [], 'slides': []}, ctx
    fm = [l.rstrip() for l in lines[1:end]]
    slides = [[]]
    ids = []
    i = end + 1
    while i < len(lines):
        ln, s = i + 1, lines[i].rstrip()
        st = s.strip()
        if st == '---':
            slides.append([])
            i += 1
            continue
        if not st:
            i += 1
            continue
        m = TABLE_OPEN.match(st)
        if m:
            closed = m.group(2) == '/'
            rows = []
            j = i + 1
            if ctx.cand == 'A':
                if closed:
                    ctx.add('wrong_syntax', ln, 1, 'a table is <table …>, its rows, then </table> on its own line.')
                while j < len(lines) and lines[j].strip().startswith('|'):
                    rows.append((j + 1, lines[j].strip()))
                    j += 1
                if not closed:
                    if j < len(lines) and lines[j].strip() == '</table>':
                        j += 1
                    else:
                        ctx.add('unclosed_tag', ln, 1, 'this <table> is not closed by a </table> line right after '
                                                       'its last row.')
            else:
                if not closed:
                    ctx.add('wrong_syntax', ln, 1, 'a table is a <table …/> line closed by />, then its rows.')
                while j < len(lines) and lines[j].strip().startswith('|'):
                    rows.append((j + 1, lines[j].strip()))
                    j += 1
            t = parse_table(m.group(1), rows, ln, ctx)
            if t['id'] is not None:
                if t['id'] in ids:
                    ctx.add('duplicate_id', ln, 1, 'two tables have id="%s".' % t['id'])
                ids.append(t['id'])
            slides[-1].append(('table', t))
            i = j
            continue
        if st.startswith('|'):
            ctx.add('stray_row', ln, 1, 'a table row outside a table.')
        elif st == '</table>':
            ctx.add('wrong_syntax' if ctx.cand == 'B' else 'stray_row', ln, 1, '</table> without its table.')
        elif st.startswith('<'):
            tm = re.match(r'<\s*/?\s*([A-Za-z][\w-]*)', st)
            if not tm or tm.group(1) not in OBJECT_TAGS:
                ctx.add('unknown_tag', ln, 1, 'unknown tag: %s' % st[:40])
        slides[-1].append(('raw', s))
        i += 1
    if not slides[0]:
        slides = slides[1:]
    return {'fm': fm, 'slides': slides}, ctx


# ---------------------------------------------------------------- comparison

def norm_cell(c):
    if c in (LEFT, UP):
        return c
    props, text = c
    return [sorted(props.items()), text.replace('<p/>', ' <p/> ').replace('  ', ' ').strip()]


def semantic(model):
    out = {'fm': [re.sub(r'\s+', ' ', l).strip() for l in model['fm']], 'slides': []}
    for slide in model['slides']:
        items = []
        for it in slide:
            if it[0] == 'raw':
                items.append(['raw', re.sub(r'\s+', ' ', it[1]).strip()])
            else:
                t = it[1]
                items.append(['table', {
                    'id': t['id'], 'name': t['name'], 'style': t['style'], 'look': t['look'],
                    'box': [round(x, 1) for x in t['box'] or []], 'cols': [round(x, 1) for x in t['cols'] or []],
                    'fmt': sorted(t['fmt'].items()), 'rows': [[norm_cell(c) for c in r] for r in t['rows']]}])
        out['slides'].append(items)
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


def read_norm(s):
    s = ntext(s)
    if s.upper().startswith('ANSWER:'):
        s = ntext(s[7:])
    s = re.sub(r'(\d)\s*pt\b', r'\1', s)
    s = re.sub(r'(\d)\.0\b', r'\1', s)
    return s.replace(' ', '').replace('`', '').replace('"', '').replace('–', '-').lower()


def read_ok(got, want):
    return read_norm(got) == read_norm(want)


def edit_chars(a):
    return len(a.get('text') or '') + sum(len(e.get('old') or '') + len(e.get('new') or '')
                                          for e in (a.get('edits') or []) if isinstance(e, dict))


def score_answer(unit_id, answers):
    unit = load_unit(unit_id)
    gold = load_gold(unit_id)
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
            wunit = dict(unit, table_ids=[])
            model, ctx = parse(t, wunit)
            if ctx.errors:
                res['error'] = ctx.error_text()
                res['flags'] = sorted(ctx.flags)
                continue
            res['valid'] = True
            want, _ = parse(g['text'], wunit)
            if semantic(model) == semantic(want):
                res['landed'] = True
            else:
                res['flags'] = ['brief_unmet']
                res['detail'] = first_diff(semantic(model), semantic(want))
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
        if semantic(model) == semantic(want):
            res['landed'] = True
        else:
            res['flags'] = ['not_landed']
            res['detail'] = first_diff(semantic(model), semantic(want))
    return results


def main():
    if len(sys.argv) != 3:
        print('usage: python3 score.py <unit_id> <answers.json>', file=sys.stderr)
        sys.exit(2)
    answers = json.load(open(sys.argv[2], encoding='utf-8'))
    print(json.dumps({'results': score_answer(sys.argv[1], answers)}, ensure_ascii=False, indent=1))


if __name__ == '__main__':
    main()
