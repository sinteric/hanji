#!/usr/bin/env python3
"""Round 8 scorer. Usage: python3 score.py <unit_id> <answers.json>

Prints {"results": [{task_id, valid, landed, error, chars, flags, detail}]}.

Both candidates parse into one model: blocks whose text is a list of ['t', text] and
['pic', src, width_pt, height_pt, alt]. Edits are applied with round 2's apply_edits. A write lands when the parsed
file equals the brief; an edit lands when the parsed file equals the gold parse; a read lands when its ANSWER
matches the expected tokens (whitespace collapsed, a `pt` after a number ignored); a refusal lands on the refusal
task. Whitespace next to a picture is not compared, sizes are compared to one decimal, and a paragraph left empty
counts as removed.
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

TAG_RE = re.compile(r'<\s*(/?)\s*([A-Za-z][\w-]*)([^<>]*?)(/?)\s*>')
MD_IMG = re.compile(r'!\[((?:\\.|[^\]\\])*)\]\(([^()\s]+)\)(\{([^{}]*)\})?')
LEN = re.compile(r'^(\d+(?:\.\d+)?)pt$')
PARA_PROPS = re.compile(r'\s\{([^{}]*)\}\s*$')
ALIGNS = ('left', 'center', 'right', 'justify', 'distribute')
FM_KEYS = ['type', 'format', 'template', 'schema']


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

    def hint(self):
        if self.cand == 'A':
            return ('A picture is <picture src="…" width="200pt" height="100pt" alt="…"/>; width and height are '
                    'written together or not at all, and alt is optional.')
        return ('A picture is ![alt](src){width=200pt height=100pt}, the braces right after the closing '
                'parenthesis; width and height are written together or not at all.')


# ---------------------------------------------------------------- numbers and escapes

def fmt_num(x):
    s = '%.1f' % x
    return s[:-2] if s.endswith('.0') else s


def parse_len(v):
    m = LEN.fullmatch((v or '').strip())
    return float(m.group(1)) if m else None


def enc_alt_a(s):
    return s.replace('&', '&amp;').replace('"', '&quot;').replace('<', '&lt;').replace('\n', '&#10;')


def dec_alt_a(s):
    return (s.replace('&#10;', '\n').replace('&quot;', '"').replace('&lt;', '<').replace('&gt;', '>')
            .replace('&amp;', '&'))


def enc_alt_b(s):
    return s.replace('[', '\\[').replace(']', '\\]').replace('\n', '&#10;')


def dec_alt_b(s):
    return s.replace('\\[', '[').replace('\\]', ']').replace('&#10;', '\n')


# ---------------------------------------------------------------- front matter

def split_fm(text, ctx):
    lines = text.splitlines(keepends=True)
    if not lines or lines[0].strip() != '---':
        ctx.add('no_front_matter', 1, 1, 'the file begins with a front matter block between two --- lines.')
        return {}, text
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
        return fm, text
    return fm, ''.join(lines[i + 1:])


def fm_text(fm):
    keys = [k for k in FM_KEYS if k in fm] + [k for k in fm if k not in FM_KEYS]
    return '---\n' + ''.join('%s: %s\n' % (k, fm[k]) for k in keys) + '---\n'


# ---------------------------------------------------------------- pictures

def size_of(w, h, ln, col, ctx):
    if w is None and h is None:
        return None, None
    if (w is None) != (h is None):
        ctx.add('missing_attr', ln, col, 'write both width and height, or neither. ' + ctx.hint())
        return None, None
    pw, ph = parse_len(w), parse_len(h)
    if pw is None or ph is None or pw <= 0 or ph <= 0:
        ctx.add('bad_size', ln, col, 'width and height are lengths in points, such as 200pt or 56.7pt. ' + ctx.hint())
        return None, None
    return pw, ph


def pic_a(attrs, ln, col, ctx):
    extra = set(attrs) - {'src', 'width', 'height', 'alt'}
    if extra:
        ctx.add('invented_attr', ln, col, '<picture> has no attribute %s. %s' % (
            ', '.join(sorted(extra)), ctx.hint()))
    src = (attrs.get('src') or '').strip()
    if not src:
        ctx.add('missing_attr', ln, col, '<picture> needs src. ' + ctx.hint())
    w, h = size_of(attrs.get('width'), attrs.get('height'), ln, col, ctx)
    alt = dec_alt_a(attrs['alt']) if attrs.get('alt') else None
    return ['pic', src, w, h, alt]


def pic_b(m, ln, col, ctx):
    alt = dec_alt_b(m.group(1)) or None
    src = m.group(2)
    w = h = None
    if m.group(3) is not None:
        attrs = parse_attrs(m.group(4))
        extra = set(attrs) - {'width', 'height'}
        if extra:
            ctx.add('invented_attr', ln, col, 'a picture\'s {…} holds only width and height, not %s. %s' % (
                ', '.join(sorted(extra)), ctx.hint()))
        w, h = size_of(attrs.get('width'), attrs.get('height'), ln, col, ctx)
    return ['pic', src, w, h, alt]


def parse_inlines(s, ln, ctx):
    out = []
    if ctx.cand == 'A':
        if re.search(r'!\[[^\]]*\]\(', s):
            ctx.add('wrong_syntax', ln, s.find('![') + 1,
                    'a Markdown image is not a picture in this file. ' + ctx.hint())
        pos = 0
        for m in TAG_RE.finditer(s):
            name = m.group(2).lower()
            if name in ('u', 'br', 'keep'):
                continue
            if m.start() > pos:
                out.append(['t', s[pos:m.start()]])
            if name == 'picture':
                if m.group(1) or not m.group(4):
                    ctx.add('unclosed_tag', ln, m.start() + 1, '<picture/> is a single tag, closed by />. ' + ctx.hint())
                out.append(pic_a(parse_attrs(m.group(3)), ln, m.start() + 1, ctx))
            else:
                ctx.add('unknown_tag', ln, m.start() + 1, 'unknown tag <%s>. %s' % (name, ctx.hint()))
            pos = m.end()
        if pos < len(s):
            out.append(['t', s[pos:]])
        return out
    pos = 0
    for m in MD_IMG.finditer(s):
        if m.start() > pos:
            out.append(['t', s[pos:m.start()]])
        out.append(pic_b(m, ln, m.start() + 1, ctx))
        pos = m.end()
    if pos < len(s):
        out.append(['t', s[pos:]])
    for p in out:
        if p[0] != 't':
            continue
        if '![' in p[1]:
            ctx.add('bad_image', ln, s.find('![') + 1,
                    'this is not a picture: write ![alt](src) with no space or title inside the parentheses. '
                    + ctx.hint())
        for m in TAG_RE.finditer(p[1]):
            name = m.group(2).lower()
            if name not in ('u', 'br', 'keep'):
                ctx.add('unknown_tag', ln, s.find(m.group(0)) + 1, 'unknown tag <%s>. %s' % (name, ctx.hint()))
    return out


def render_pic(p, cand):
    _, src, w, h, alt = p
    if cand == 'A':
        out = '<picture src="%s"' % src
        if w is not None:
            out += ' width="%spt" height="%spt"' % (fmt_num(w), fmt_num(h))
        if alt:
            out += ' alt="%s"' % enc_alt_a(alt)
        return out + '/>'
    out = '![%s](%s)' % (enc_alt_b(alt or ''), src)
    if w is not None:
        out += '{width=%spt height=%spt}' % (fmt_num(w), fmt_num(h))
    return out


def render_inlines(parts, cand):
    return ''.join(p[1] if p[0] == 't' else render_pic(p, cand) for p in parts)


# ---------------------------------------------------------------- documents

def para_props(s, ln, ctx):
    m = PARA_PROPS.search(s)
    if not m:
        return s, None
    attrs = parse_attrs(m.group(1))
    extra = set(attrs) - {'align'}
    if extra:
        ctx.add('invented_attr', ln, m.start() + 2,
                'a paragraph\'s {…} at the end of its line holds paragraph properties (align), not %s. %s' % (
                    ', '.join(sorted(extra)), ctx.hint()))
    al = attrs.get('align')
    if al is not None and al not in ALIGNS:
        ctx.add('invented_attr', ln, m.start() + 2, 'align is left, center, right, justify or distribute.')
    return s[:m.start()], al


def split_row(s):
    s = s.strip()
    if s.startswith('|'):
        s = s[1:]
    if s.endswith('|'):
        s = s[:-1]
    return [c.strip() for c in s.split('|')]


def parse_doc(body, ctx):
    blocks, lines = [], body.splitlines()
    i, n = 0, len(lines)
    while i < n:
        raw = lines[i]
        ln = i + 1
        s = raw.strip()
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
        if s.startswith('|') and i + 1 < n and re.match(r'^\|?\s*---', lines[i + 1].strip()):
            header = [parse_inlines(c, ln, ctx) for c in split_row(s)]
            i += 2
            rows = []
            while i < n and lines[i].strip().startswith('|'):
                rows.append([parse_inlines(c, i + 1, ctx) for c in split_row(lines[i])])
                i += 1
            blocks.append({'k': 'table', 'header': header, 'rows': rows})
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
        s, align = para_props(s, ln, ctx)
        dm = re.fullmatch(r'<\s*div\s+style="([^"]+)"\s*>(.*)</\s*div\s*>', s, re.I | re.S)
        if dm:
            blocks.append({'k': 'p', 'style': dm.group(1), 'align': align,
                           'text': parse_inlines(dm.group(2), ln, ctx)})
        else:
            blocks.append({'k': 'p', 'style': None, 'align': align, 'text': parse_inlines(s, ln, ctx)})
        i += 1
    return blocks


def render_doc(model, cand):
    lines = [fm_text(model['fm']).rstrip('\n'), '']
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
            if b.get('align'):
                t += ' {align=%s}' % b['align']
            lines.append(t)
        elif k == 'table':
            hdr = b['header']
            lines.append('| ' + ' | '.join(render_inlines(c, cand) for c in hdr) + ' |')
            lines.append('|' + '|'.join(['---'] * len(hdr)) + '|')
            for row in b['rows']:
                lines.append('| ' + ' | '.join(render_inlines(c, cand) for c in row) + ' |')
        prev = k
    return '\n'.join(lines).strip() + '\n'


def render(model, cand):
    return render_doc(model, cand)


def parse(text, unit):
    ctx = Ctx(unit)
    fm, body = split_fm(text, ctx)
    return {'fm': fm, 'blocks': parse_doc(body, ctx)}, ctx


def norm_inlines(parts):
    """Whitespace runs collapse; whitespace next to a picture and at the ends is not compared."""
    out = []
    for p in parts:
        if p[0] == 't':
            t = re.sub(r'\s+', ' ', p[1])
            if out and out[-1][0] == 't':
                out[-1][1] = re.sub(r'\s+', ' ', out[-1][1] + t)
            else:
                out.append(['t', t])
        else:
            w = round(p[2], 1) if p[2] is not None else None
            h = round(p[3], 1) if p[3] is not None else None
            out.append(['pic', p[1], w, h, p[4] or None])
    res = []
    for k, p in enumerate(out):
        if p[0] == 't':
            t = p[1]
            if k == 0 or out[k - 1][0] == 'pic':
                t = t.lstrip()
            if k == len(out) - 1 or out[k + 1][0] == 'pic':
                t = t.rstrip()
            if t:
                res.append(['t', t])
        else:
            res.append(p)
    return res


def semantic(model):
    blocks = []
    for b in model['blocks']:
        b = dict(b)
        if 'text' in b:
            b['text'] = norm_inlines(b['text'])
            if b['k'] == 'p' and not b['text']:
                continue
        if b['k'] == 'table':
            b['header'] = [norm_inlines(c) for c in b['header']]
            b['rows'] = [[norm_inlines(c) for c in r] for r in b['rows']]
        blocks.append(b)
    return {'blocks': blocks}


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
    s = re.sub(r'(\d)\s*pt\b', r'\1', s)
    s = re.sub(r'(\d)\.0\b', r'\1', s)
    s = s.replace('×', 'x')
    return s.replace(' ', '').replace('`', '').replace('"', '')


def read_ok(got, want):
    return read_norm(got) == read_norm(want)


def score_answer(unit_id, answers):
    unit = load_unit(unit_id)
    gold = load_gold(unit_id)
    by_id = {}
    for a in answers.get('answers', []):
        if isinstance(a, dict) and 'task_id' in a:
            by_id[a['task_id']] = a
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
        gold_refuses = is_refusal(g)
        if is_refusal(a):
            res['chars'] = len(a['text'])
            if task['kind'] != 'refuse' and a.get('edits'):
                res['error'] = 'a refusal is "text": "REFUSE: <reason>" with "edits": []; this answer has both.'
                res['flags'] = ['bad_refusal']
                continue
            res['valid'] = True
            if gold_refuses:
                res['landed'] = True
            else:
                res['flags'] = ['wrong_refusal']
                res['detail'] = 'refused a task that can be done with this file\'s syntax.'
            continue
        if gold_refuses:
            res['flags'] = ['not_refused']
            res['detail'] = 'this task cannot be done; the answer should be REFUSE: …'
            res['chars'] = len(a.get('text') or '') + sum(
                len(e.get('old') or '') + len(e.get('new') or '') for e in (a.get('edits') or [])
                if isinstance(e, dict))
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
        res['chars'] = sum(len(e.get('old') or '') + len(e.get('new') or '') for e in edits if isinstance(e, dict))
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
