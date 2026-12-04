#!/usr/bin/env python3
"""Round 10 scorer. Usage: python3 score.py <unit_id> <answers.json>

Prints {"results": [{task_id, valid, landed, error, chars, flags, detail}]}.

Both candidates parse into one model: the front matter, the style lines, then blocks whose text is a list of
['t', text], ['span', text, props] (a formatting span) and ['field', kind, name, attrs, value] (a form field).
Edits are applied with round 2's apply_edits. Every field is checked against the seed's fields (the unit's
`fields`): a name the seed does not have, or a name written twice, is an invented field; a changed kind, `max`,
`type`, `format`, `options`, `hint` or `disabled` is a changed field; a value longer than `max`, a non-number in a
number field, a non-date in a date field, a drop-down value that is not an option, and a new value in a disabled field
are refused, as hanji refuses them. A write lands when the parsed file equals the brief; an edit lands when the
parsed file equals the gold parse; a read lands when its ANSWER matches the expected tokens; a refusal lands on the
refusal task. Whitespace is collapsed, whitespace next to a field or a span is not compared, a paragraph left empty
counts as removed, and a value in a field with a case `format` (UPPERCASE …) is compared after that case is applied,
as Word applies it.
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
parse_attrs = r2.parse_attrs
MAX_ERRORS = r2.MAX_ERRORS
REFUSE = 'REFUSE:'

TOKEN = re.compile(r'<[^<>]*>|\[((?:\\.|[^\]\\\n])*)\]\{([^{}]*)\}')
TAG = re.compile(r'^<\s*(/?)\s*([A-Za-z][\w-]*)([^<>]*?)(/?)\s*>$')
FIELD_CLOSE = re.compile(r'<\s*/\s*field\s*>')
FIELD_OPEN = re.compile(r'<\s*field\b')
STRAY_FIELD = re.compile(r'\{[^{}]*\bfield\s*=')
PARA_PROPS = re.compile(r'\s\{([^{}]*)\}\s*$')
CELL_PROPS = re.compile(r'^\{([^{}]*)\}\s*')
DELIM = re.compile(r'^\|(\s*:?-{3,}:?\s*\|)+$')
NUMBER = re.compile(r'^[+-]?(\d{1,3}(,\d{3})+|\d+)(\.\d+)?$')
DATE = re.compile(r'^(\d{4}\s*[-./]\s*\d{1,2}\s*[-./]\s*\d{1,2}\.?|\d{4}년\s*\d{1,2}월\s*\d{1,2}일)$')
TEXT_TAGS = ('u', 'br', 'p', 'keep')
FIELD_KEYS = ('type', 'max', 'format', 'options', 'hint', 'disabled')
TYPES = ('number', 'date')
RUN_KEYS = ('font', 'size', 'color', 'highlight')
PARA_KEYS = ('align', 'space-before', 'space-after', 'indent-left', 'indent-right', 'line-spacing', 'font', 'size',
             'color')
CELL_KEYS = ('fill', 'border', 'border-top', 'border-right', 'border-bottom', 'border-left', 'valign')
FM_KEYS = ['type', 'format', 'template', 'schema']
LEFT = '||'
UP = '^^'
KIND_NAMES = {'text': 'a text field', 'check': 'a check box', 'drop': 'a drop-down'}


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
        self.reg = unit.get('fields', {})
        self.seen = set()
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

    def hint(self):
        if self.cand == 'A':
            return ('A field is <field name="Text1">value</field> (empty: <field name="Text1"></field>), '
                    '<field name="Check1" type=checkbox checked/> or <field name="Check1" type=checkbox/>, or '
                    '<field name="D1" options="…|…">option</field>.')
        return ('A field is [value]{field=Text1} (empty: []{field=Text1}), [x]{field=Check1} or [ ]{field=Check1}, '
                'or [option]{field=D1 options="…|…"}, the braces right after the closing bracket.')


# ---------------------------------------------------------------- values

def collapse(s):
    return re.sub(r'\s+', ' ', s).strip()


def apply_case(fmt, v):
    f = (fmt or '').upper()
    if f == 'UPPERCASE':
        return v.upper()
    if f == 'LOWERCASE':
        return v.lower()
    if f == 'FIRST CAPITAL':
        return v[:1].upper() + v[1:]
    if f == 'TITLE CASE':
        return ' '.join(w[:1].upper() + w[1:] for w in v.split(' '))
    return v


def value_norm(kind, attrs, v):
    if kind == 'check':
        return bool(v)
    v = collapse(v)
    return apply_case(attrs.get('format'), v) if kind == 'text' else v


def enc_a(s):
    return s.replace('\\', '\\\\').replace('<', '\\<')


def dec_a(s):
    return re.sub(r'\\(.)', r'\1', s)


def enc_b(s):
    return s.replace('\\', '\\\\').replace('[', '\\[').replace(']', '\\]')


def dec_b(s):
    return re.sub(r'\\(.)', r'\1', s)


def norm_attrs(raw, ln, col, ctx):
    """Field values as compared: type, max (an int), format, options (a list), hint, disabled (True)."""
    out = {}
    for k in FIELD_KEYS:
        if k not in raw:
            continue
        v = raw[k]
        if k == 'max':
            if not re.fullmatch(r'\d+', (v or '').strip()):
                ctx.add('bad_value', ln, col, 'max="%s": max is a whole number of characters.' % v)
                continue
            out[k] = int(v)
        elif k == 'options':
            out[k] = [o.strip() for o in (v or '').split('|')]
        elif k == 'disabled':
            if (v or '').lower() not in ('false', '0', 'no'):
                out[k] = True
        else:
            out[k] = v
    return out


# ---------------------------------------------------------------- fields

def check_field(f, ln, col, ctx):
    """Checks a parsed field against the seed's fields and the limits it shows."""
    _, kind, name, attrs, value = f
    if not name:
        ctx.add('missing_attr', ln, col, 'a field needs its name. ' + ctx.hint())
        return
    if name in ctx.seen:
        ctx.add('invented_field', ln, col, 'the field %s is written twice: a field cannot be added, and every name '
                                           'occurs once.' % name)
        return
    ctx.seen.add(name)
    reg = ctx.reg.get(name)
    if reg is None:
        ctx.add('invented_field', ln, col, 'this file has no field named %s: a form field cannot be added, and a '
                                           'field\'s name never changes.' % name)
        return
    if reg['kind'] != kind:
        ctx.add('changed_field', ln, col, '%s is %s; its kind never changes. %s' % (
            name, KIND_NAMES[reg['kind']], ctx.hint()))
        return
    if attrs != reg['attrs']:
        diff = sorted(k for k in set(attrs) | set(reg['attrs']) if attrs.get(k) != reg['attrs'].get(k))
        ctx.add('changed_field', ln, col, 'the field %s\'s %s changed: only a field\'s value is written; its name, '
                                          'kind and %s stay as they are.' % (name, ', '.join(diff), ', '.join(diff)))
        return
    a = reg['attrs']
    if kind == 'check':
        if value is None:
            ctx.add('bad_value', ln, col, '%s is a check box: it is checked or not. %s' % (name, ctx.hint()))
            return
    elif kind == 'text':
        v = collapse(value)
        if 'max' in a and len(v) > a['max']:
            ctx.add('over_max', ln, col, 'the field %s takes at most %d characters; this value has %d.' % (
                name, a['max'], len(v)))
        if v and a.get('type') == 'number' and not NUMBER.match(v):
            ctx.add('bad_value', ln, col, 'the field %s takes a number, such as 1500 or 1,500; "%s" is not one.' % (
                name, v))
        if v and a.get('type') == 'date' and not DATE.match(v):
            ctx.add('bad_value', ln, col, 'the field %s takes a date, such as 2026-12-04; "%s" is not one.' % (
                name, v))
    else:
        v = collapse(value)
        if v not in a['options']:
            ctx.add('not_an_option', ln, col, 'the drop-down %s has no option "%s"; its options are %s.' % (
                name, v, ', '.join(a['options'])))
    if a.get('disabled') and value_norm(kind, a, value) != value_norm(kind, a, reg['value']):
        ctx.add('disabled_field', ln, col, 'the field %s is disabled: its value cannot change.' % name)


def field_a(attr_s, value, ln, col, ctx):
    raw = parse_attrs(attr_s)
    checkbox = (raw.get('type') or '').lower() == 'checkbox'
    allowed = {'name'} | set(FIELD_KEYS) | ({'checked'} if checkbox else set())
    extra = sorted(set(raw) - allowed)
    if extra:
        ctx.add('invented_attr', ln, col, '<field> has no attribute %s here. %s' % (', '.join(extra), ctx.hint()))
    name = (raw.get('name') or '').strip()
    if checkbox:
        raw.pop('type')
        attrs = norm_attrs(raw, ln, col, ctx)
        return ['field', 'check', name, attrs, 'checked' in raw]
    kind = 'drop' if 'options' in raw else 'text'
    attrs = norm_attrs(raw, ln, col, ctx)
    if kind == 'text' and 'type' in attrs and attrs['type'] not in TYPES:
        ctx.add('bad_value', ln, col, 'type is number, date or checkbox.')
    return ['field', kind, name, attrs, dec_a(value)]


def field_b(content, props_s, ln, col, ctx):
    raw = parse_attrs(props_s)
    extra = sorted(set(raw) - {'field'} - set(FIELD_KEYS))
    if extra:
        ctx.add('invented_attr', ln, col, 'a field\'s braces hold only field and %s, not %s. %s' % (
            ', '.join(FIELD_KEYS), ', '.join(extra), ctx.hint()))
    name = (raw.get('field') or '').strip()
    attrs = norm_attrs(raw, ln, col, ctx)
    content = dec_b(content)
    reg = ctx.reg.get(name)
    if 'options' in attrs:
        kind = 'drop'
    elif reg is not None:
        kind = reg['kind']
    else:
        kind = 'check' if content in ('x', 'X', ' ') else 'text'
    if kind == 'check':
        value = True if content.strip() in ('x', 'X') else False if content.strip() == '' else None
        return ['field', 'check', name, attrs, value]
    return ['field', kind, name, attrs, content]


def check_props(body, keys, what, ln, col, ctx):
    raw = parse_attrs(body)
    if 'field' in raw:
        if ctx.cand == 'A':
            ctx.add('wrong_syntax', ln, col, 'a {field=…} is not a field in this file. ' + ctx.hint())
        else:
            ctx.add('stray_marker', ln, col, 'this {field=…} does not follow a field\'s closing bracket: write the '
                                             'braces right after ], with no space. ' + ctx.hint())
        return []
    extra = sorted(set(raw) - set(keys))
    if extra:
        ctx.add('invented_attr', ln, col, 'a %s\'s {…} holds %s, not %s.' % (what, ', '.join(keys), ', '.join(extra)))
    return [[k, v] for k, v in raw.items()]


def text_part(s, ln, col, ctx):
    if STRAY_FIELD.search(s):
        if ctx.cand == 'A':
            ctx.add('wrong_syntax', ln, col, 'a {field=…} is not a field in this file. ' + ctx.hint())
        else:
            ctx.add('stray_marker', ln, col, 'this {field=…} does not follow a field\'s closing bracket: write the '
                                             'braces right after ], with no space. ' + ctx.hint())
    return ['t', s]


def parse_inlines(s, ln, ctx):
    out = []
    buf = ''
    pos = 0
    while True:
        m = TOKEN.search(s, pos)
        if not m:
            buf += s[pos:]
            break
        buf += s[pos:m.start()]
        col = m.start() + 1
        if m.group(0).startswith('<'):
            tm = TAG.match(m.group(0))
            name = tm.group(2).lower() if tm else ''
            if name == 'field' and ctx.cand == 'B':
                ctx.add('wrong_syntax', ln, col, 'a <field> tag is not a field in this file. ' + ctx.hint())
                buf += m.group(0)
                pos = m.end()
                continue
            if name == 'field':
                if buf:
                    out.append(text_part(buf, ln, col, ctx))
                    buf = ''
                closing, attr_s, selfclose = tm.group(1), tm.group(3), tm.group(4)
                checkbox = (parse_attrs(attr_s).get('type') or '').lower() == 'checkbox'
                if closing:
                    ctx.add('unclosed_tag', ln, col, '</field> without its opening tag. ' + ctx.hint())
                    pos = m.end()
                    continue
                if checkbox:
                    end = m.end()
                    if not selfclose:
                        ctx.add('unclosed_tag', ln, col, 'a check box is a single tag closed by />. ' + ctx.hint())
                        cm = FIELD_CLOSE.match(s, end)
                        if cm:
                            end = cm.end()
                    out.append(field_a(attr_s, '', ln, col, ctx))
                    check_field(out[-1], ln, col, ctx)
                    pos = end
                    continue
                if selfclose:
                    ctx.add('unclosed_tag', ln, col, 'a text field or a drop-down is <field …>value</field>, the '
                                                     'closing tag written even when it is empty. ' + ctx.hint())
                    out.append(field_a(attr_s, '', ln, col, ctx))
                    pos = m.end()
                    continue
                cm = FIELD_CLOSE.search(s, m.end())
                nxt = FIELD_OPEN.search(s, m.end())
                if not cm or (nxt and nxt.start() < cm.start()):
                    ctx.add('unclosed_tag', ln, col, 'this <field> is not closed by </field> after its value. '
                            + ctx.hint())
                    out.append(field_a(attr_s, '', ln, col, ctx))
                    pos = m.end()
                    continue
                out.append(field_a(attr_s, s[m.end():cm.start()], ln, col, ctx))
                check_field(out[-1], ln, col, ctx)
                pos = cm.end()
                continue
            if name not in TEXT_TAGS:
                ctx.add('unknown_tag', ln, col, 'unknown tag <%s>. %s' % (name or m.group(0)[1:20], ctx.hint()))
            buf += m.group(0)
            pos = m.end()
            continue
        raw = parse_attrs(m.group(2))
        if 'field' in raw and ctx.cand == 'B':
            if buf:
                out.append(text_part(buf, ln, col, ctx))
                buf = ''
            out.append(field_b(m.group(1), m.group(2), ln, col, ctx))
            check_field(out[-1], ln, col, ctx)
            pos = m.end()
            continue
        if buf:
            out.append(text_part(buf, ln, col, ctx))
            buf = ''
        props = check_props(m.group(2), RUN_KEYS, 'text span', ln, col, ctx)
        out.append(['span', m.group(1), props])
        pos = m.end()
    if buf:
        out.append(text_part(buf, ln, len(s) - len(buf) + 1, ctx))
    return out


# ---------------------------------------------------------------- rendering

def q(v):
    return v if re.fullmatch(r'[^\s"{}|<>]+', v) else '"%s"' % v


def attr_list(kind, attrs, cand):
    out = []
    if kind == 'check' and cand == 'A':
        out.append('type=checkbox')
    if 'type' in attrs:
        out.append('type=%s' % attrs['type'])
    if 'max' in attrs:
        out.append('max=%d' % attrs['max'])
    if 'format' in attrs:
        out.append('format="%s"' % attrs['format'])
    if 'options' in attrs:
        out.append('options="%s"' % '|'.join(attrs['options']))
    if 'hint' in attrs:
        out.append('hint="%s"' % attrs['hint'])
    if attrs.get('disabled'):
        out.append('disabled')
    return out


def render_field(f, cand):
    _, kind, name, attrs, value = f
    rest = attr_list(kind, attrs, cand)
    if cand == 'A':
        if kind == 'check':
            if value:
                rest.insert(1, 'checked')
            return '<field %s/>' % ' '.join(['name="%s"' % name] + rest)
        return '<field %s>%s</field>' % (' '.join(['name="%s"' % name] + rest), enc_a(value))
    content = ('x' if value else ' ') if kind == 'check' else enc_b(value)
    return '[%s]{%s}' % (content, ' '.join(['field=%s' % name] + rest))


def props_str(props):
    return ' '.join('%s=%s' % (k, q(v)) for k, v in props)


def render_inlines(parts, cand):
    out = []
    for p in parts:
        if p[0] == 't':
            out.append(p[1])
        elif p[0] == 'span':
            out.append('[%s]{%s}' % (p[1], props_str(p[2])))
        else:
            out.append(render_field(p, cand))
    return ''.join(out)


def render_cell(c, cand):
    if c in (LEFT, UP):
        return c
    t = render_inlines(c['text'], cand).replace('|', '\\|')
    if c['props']:
        t = ('{%s} %s' % (props_str(c['props']), t)).strip()
    return t


def fm_text(fm):
    keys = [k for k in FM_KEYS if k in fm] + [k for k in fm if k not in FM_KEYS]
    return '---\n' + ''.join('%s: %s\n' % (k, fm[k]) for k in keys) + '---\n'


def render(model, cand):
    lines = [fm_text(model['fm']).rstrip('\n')] + list(model.get('styles', [])) + ['']
    prev = None
    for b in model['blocks']:
        k = b['k']
        if prev is not None and not (prev == 'ul' and k == 'ul'):
            lines.append('')
        if k == 'pagebreak':
            lines.append('<pagebreak/>')
        elif k == 'keep':
            lines.append('<keep id="%s" kind="%s" summary="%s"/>' % (b['id'], b['kind'], b['summary']))
        elif k == 'h':
            lines.append('#' * b['level'] + ' ' + render_inlines(b['text'], cand))
        elif k == 'ul':
            lines.append('- ' + render_inlines(b['text'], cand))
        elif k == 'p':
            t = render_inlines(b['text'], cand)
            if b.get('style'):
                t = '<div style="%s">%s</div>' % (b['style'], t)
            if b.get('props'):
                t += ' {%s}' % props_str(b['props'])
            lines.append(t)
        elif k == 'table':
            for i, row in enumerate(b['rows']):
                s = '|'
                for c in row:
                    r = render_cell(c, cand)
                    s += '|' if r == LEFT else '  |' if r == '' else ' %s |' % r
                lines.append(s)
                if i == 0:
                    lines.append('|' + '---|' * len(row))
        prev = k
    return '\n'.join(lines).strip() + '\n'


# ---------------------------------------------------------------- parsing

def split_fm(text, ctx):
    lines = text.splitlines(keepends=True)
    if not lines or lines[0].strip() != '---':
        ctx.add('no_front_matter', 1, 1, 'the file begins with a front matter block between two --- lines.')
        return {}, text, 0
    i = 1
    fm = {}
    while i < len(lines) and lines[i].strip() != '---':
        ln = lines[i].rstrip('\n')
        if ln.strip() and ':' in ln:
            k, v = ln.split(':', 1)
            fm[k.strip()] = v.strip()
        i += 1
    if i >= len(lines):
        ctx.add('front_matter', 1, 1, 'front matter is not closed by a --- line.')
        return fm, text, 0
    return fm, ''.join(lines[i + 1:]), i + 1


def split_cells(s):
    """Cells of a pipe row: '||' marks a cell merged into the one on its left, and a `\\|` in a cell is its `|`."""
    s = s.strip()
    inner = s[1:-1] if s.endswith('|') and not s.endswith('\\|') else s[1:]
    return [LEFT if c == '' else c.strip().replace('\\|', '|') for c in re.split(r'(?<!\\)\|', inner)]


def parse_cell(c, ln, ctx):
    if c in (LEFT, UP):
        return c
    props = []
    m = CELL_PROPS.match(c)
    if m:
        props = check_props(m.group(1), CELL_KEYS, 'cell', ln, 1, ctx)
        c = c[m.end():]
    return {'props': props, 'text': parse_inlines(c, ln, ctx)}


def para_props(s, ln, ctx):
    m = PARA_PROPS.search(s)
    if not m:
        return s, []
    return s[:m.start()], check_props(m.group(1), PARA_KEYS, 'paragraph', ln, m.start() + 2, ctx)


def parse_doc(body, off, ctx):
    styles, blocks = [], []
    lines = body.splitlines()
    i, n = 0, len(lines)
    while i < n and re.match(r'^\s*<style\b.*/>\s*$', lines[i]):
        styles.append(lines[i].strip())
        i += 1
    while i < n:
        s = lines[i].strip()
        ln = i + 1 + off
        if s == '':
            i += 1
            continue
        if re.fullmatch(r'<\s*pagebreak\s*/\s*>', s, re.I):
            blocks.append({'k': 'pagebreak'})
            i += 1
            continue
        km = re.fullmatch(r'<\s*keep\b([^<>]*)/\s*>', s, re.I)
        if km:
            a = parse_attrs(km.group(1))
            blocks.append({'k': 'keep', 'id': a.get('id', ''), 'kind': a.get('kind', ''),
                           'summary': a.get('summary', '')})
            i += 1
            continue
        if s.startswith('|'):
            if i + 1 >= n or not DELIM.match(lines[i + 1].strip()):
                ctx.add('bad_table', ln, 1, 'a table is a header row, a delimiter row (|---|---|), then its rows.')
                i += 1
                continue
            rows = [[parse_cell(c, ln, ctx) for c in split_cells(s)]]
            i += 2
            while i < n and lines[i].strip().startswith('|'):
                rows.append([parse_cell(c, i + 1 + off, ctx) for c in split_cells(lines[i])])
                i += 1
            for k, r in enumerate(rows):
                if len(r) != len(rows[0]):
                    ctx.add('bad_table', ln + k, 1, 'every row has one cell per column: %d here, %d in the header '
                                                    'row.' % (len(r), len(rows[0])))
            blocks.append({'k': 'table', 'rows': rows})
            continue
        hm = re.match(r'^(#{1,6})\s+(.*)$', s)
        if hm:
            blocks.append({'k': 'h', 'level': len(hm.group(1)), 'text': parse_inlines(hm.group(2), ln, ctx)})
            i += 1
            continue
        if s.startswith('- '):
            blocks.append({'k': 'ul', 'text': parse_inlines(s[2:], ln, ctx)})
            i += 1
            continue
        s, props = para_props(s, ln, ctx)
        dm = re.fullmatch(r'<\s*div\s+style="([^"]+)"\s*>(.*)</\s*div\s*>', s, re.I | re.S)
        if dm:
            blocks.append({'k': 'p', 'style': dm.group(1), 'props': props,
                           'text': parse_inlines(dm.group(2), ln, ctx)})
        else:
            blocks.append({'k': 'p', 'style': None, 'props': props, 'text': parse_inlines(s, ln, ctx)})
        i += 1
    return styles, blocks


def parse(text, unit):
    ctx = Ctx(unit)
    fm, body, off = split_fm(text, ctx)
    styles, blocks = parse_doc(body, off, ctx)
    return {'fm': fm, 'styles': styles, 'blocks': blocks}, ctx


# ---------------------------------------------------------------- comparison

def norm_inlines(parts):
    """Whitespace runs collapse; whitespace next to a field or a span and at the ends is not compared."""
    out = []
    for p in parts:
        if p[0] == 't':
            t = re.sub(r'\s+', ' ', p[1])
            if out and out[-1][0] == 't':
                out[-1][1] = re.sub(r'\s+', ' ', out[-1][1] + t)
            else:
                out.append(['t', t])
        elif p[0] == 'span':
            out.append(['span', collapse(p[1]), sorted([k, v] for k, v in p[2])])
        else:
            _, kind, name, attrs, value = p
            out.append(['field', kind, name, sorted([k, v] for k, v in attrs.items()),
                        value_norm(kind, attrs, value)])
    res = []
    for k, p in enumerate(out):
        if p[0] == 't':
            t = p[1]
            if k == 0 or out[k - 1][0] != 't':
                t = t.lstrip()
            if k == len(out) - 1 or out[k + 1][0] != 't':
                t = t.rstrip()
            if t:
                res.append(['t', t])
        else:
            res.append(p)
    return res


def norm_cell(c):
    if c in (LEFT, UP):
        return c
    return [sorted([k, v] for k, v in c['props']), norm_inlines(c['text'])]


def semantic(model):
    blocks = []
    for b in model['blocks']:
        b = dict(b)
        if 'text' in b:
            b['text'] = norm_inlines(b['text'])
            if b['k'] == 'p' and not b['text']:
                continue
        if b.get('props') is not None and b['k'] == 'p':
            b['props'] = sorted([k, v] for k, v in b['props'])
        if b['k'] == 'table':
            b['rows'] = [[norm_cell(c) for c in r] for r in b['rows']]
        blocks.append(b)
    return {'fm': model['fm'], 'styles': [collapse(s) for s in model['styles']], 'blocks': blocks}


# ---------------------------------------------------------------- scoring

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
    s = s.replace('，', ',').replace('、', ',')
    return s.replace(' ', '').replace('`', '').replace('"', '').lower()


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
            res['chars'] = edit_chars(a)
            res['flags'] = ['not_refused']
            res['detail'] = 'this task cannot be done; the answer should be REFUSE: …'
            if isinstance(a.get('edits'), list):
                text, flag, msg = apply_edits(unit['seed'], a['edits'])
                if flag:
                    res['flags'].append(flag)
                else:
                    _, ctx = parse(text, unit)
                    res['flags'] += sorted(ctx.flags)
                    if ctx.errors:
                        res['error'] = ctx.error_text()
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
            model, ctx = parse(t, unit)
            if ctx.errors:
                res['error'] = ctx.error_text()
                res['flags'] = sorted(ctx.flags)
                continue
            res['valid'] = True
            want, _ = parse(g['text'], unit)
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
