#!/usr/bin/env python3
import importlib.util
import json
import os
import re
import sys

import content as C
import mathtree as MT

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

INLINE_OK = ('br', 'u', 'keep', 'math')
TAG = re.compile(r'<\s*(/?)\s*([A-Za-z][\w-]*)')
KEEP = re.compile(r'<keep\b[^>]*/>')
SYNTAX_FLAGS = ('wrong_syntax', 'unknown_command', 'outside_subset', 'unbalanced', 'bad_math', 'dollar_in_math',
                'display_dollars', 'unclosed_tag', 'unknown_tag', 'changed_keep', 'bad_front_matter')
NOTATION = {'A': 'LaTeX', 'B': 'the linear format'}


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
        self.keeps = set(unit.get('keeps', []))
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


def math_close(s, start):
    y = start
    while y < len(s):
        c = s[y]
        if c == '\\':
            y += 2
            continue
        if c == '$':
            prev_ok = not s[y - 1].isspace()
            next_digit = y + 1 < len(s) and s[y + 1].isascii() and s[y + 1].isdigit()
            if prev_ok and not next_digit and y > start:
                return y
        y += 1
    return None


def math_segment(body, ln, col, ctx):
    try:
        return ('m', MT.tree(body, ctx.cand))
    except MT.MathError as e:
        ctx.add(e.flag, ln, col + 1 + e.col, '%s (the equation %s, written in %s)' % (
            e.msg, shorten(body), NOTATION[ctx.cand]))
        return ('m', ('?', body))


def shorten(body):
    return '"%s"' % (body if len(body) <= 60 else body[:57] + '…')


def scan_line(s, ln, ctx):
    segs = []
    text = []
    i = 0

    def flush():
        if text:
            segs.append(('t', ''.join(text)))
            text.clear()

    while i < len(s):
        c = s[i]
        if c == '\\' and i + 1 < len(s) and not s[i + 1].isalnum() and not s[i + 1].isspace():
            text.append(s[i + 1])
            i += 2
            continue
        if c == '$':
            if i + 1 < len(s) and s[i + 1] == '$':
                ctx.add('display_dollars', ln, i + 1, '$$…$$ is not an equation here: an equation is $…$, and one '
                                                      'alone in its paragraph is a display equation.')
                i += 2
                continue
            nxt = s[i + 1] if i + 1 < len(s) else ''
            close = math_close(s, i + 1) if nxt and not nxt.isspace() else None
            if close is None:
                text.append('$')
                i += 1
                continue
            flush()
            segs.append(math_segment(s[i + 1:close], ln, i + 1, ctx))
            i = close + 1
            continue
        if c == '<':
            m = KEEP.match(s, i)
            if m:
                if m.group(0) not in ctx.keeps:
                    ctx.add('changed_keep', ln, i + 1, 'this <keep/> is not one of the file\'s: leave each <keep/> '
                                                       'exactly as it is, or delete it.')
                text.append(m.group(0))
                i = m.end()
                continue
            if s.startswith('<math>', i):
                end = s.find('</math>', i + 6)
                if end < 0:
                    ctx.add('unclosed_tag', ln, i + 1, '<math> is not closed by </math> on the same line.')
                    text.append(s[i:])
                    break
                flush()
                segs.append(math_segment(s[i + 6:end], ln, i + 6, ctx))
                i = end + 7
                continue
            m = TAG.match(s, i)
            if m:
                name = m.group(2)
                if name == 'math':
                    ctx.add('unclosed_tag', ln, i + 1, '</math> closes no <math>.')
                elif name not in INLINE_OK:
                    ctx.add('unknown_tag', ln, i + 1, 'unknown tag <%s…>.' % name)
        text.append(c)
        i += 1
    flush()
    return segs


def parse(text, unit):
    ctx = Ctx(unit)
    lines = text.split('\n')
    if lines and lines[-1] == '':
        lines = lines[:-1]
    if not lines or lines[0].strip() != '---':
        ctx.add('bad_front_matter', 1, 1, 'the file starts with its front matter between two --- lines.')
        return {'fm': [], 'lines': []}, ctx
    try:
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == '---')
    except StopIteration:
        ctx.add('bad_front_matter', 1, 1, 'the front matter is not closed by ---.')
        return {'fm': [], 'lines': []}, ctx
    fm = [l.rstrip() for l in lines[1:end]]
    out = []
    for i in range(end + 1, len(lines)):
        s = lines[i].rstrip()
        if not s.strip():
            continue
        out.append(scan_line(s, i + 1, ctx))
    return {'fm': fm, 'lines': out}, ctx


def dollar_ok(body):
    return bool(body) and not body[0].isspace() and not body[-1].isspace() and body[-1] != '\\' and '$' not in body


def render_line(line, cand):
    parts = []
    pos = 0
    for m in C.TOKEN.finditer(line):
        if m.start() > pos:
            parts.append(['t', line[pos:m.start()]])
        parts.append(['m', C.eq(m.group(1), cand)])
        pos = m.end()
    if pos < len(line):
        parts.append(['t', line[pos:]])
    for k, p in enumerate(parts):
        if p[0] != 'm':
            continue
        after = parts[k + 1][1] if k + 1 < len(parts) and parts[k + 1][0] == 't' else ''
        digit = after[:1].isascii() and after[:1].isdigit()
        p[1] = '$%s$' % p[1] if dollar_ok(p[1]) and not digit else '<math>%s</math>' % p[1]
    flat = []
    for p in parts:
        if p[0] == 'm':
            flat.append(('m', p[1]))
        else:
            flat.extend(('t', ch) for ch in p[1])
    out = []
    for k, (kind, v) in enumerate(flat):
        if kind == 'm':
            out.append(v)
            continue
        if v == '$':
            nxt = flat[k + 1] if k + 1 < len(flat) else None
            opens = nxt is not None and (nxt[0] == 'm' or not nxt[1].isspace())
            closer = any(f[0] == 'm' or (f[1] == '$' and not flat[j - 1][1][-1:].isspace())
                         for j, f in enumerate(flat[k + 1:], k + 1))
            if opens and closer:
                out.append('\\$')
                continue
        out.append(v)
    return ''.join(out)


def render(model, cand):
    out = ['---'] + model['fm'] + ['---']
    out += [render_line(l, cand) for l in model['items']]
    return '\n'.join(out) + '\n'


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


def sem_line(segs):
    out = []
    for kind, v in segs:
        if kind == 't':
            t = ws(v)
            if t:
                out.append(['t', t])
        else:
            out.append(['m', v])
    return out


def semantic(model):
    return {'fm': [ws(l) for l in model['fm']], 'lines': [sem_line(l) for l in model['lines']]}


def show_sem(sem):
    return {'fm': sem['fm'], 'lines': [' '.join(v if k == 't' else '$' + MT.show(v) + '$' for k, v in l)
                                       for l in sem['lines']]}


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
    for ch in '`"\'${}\\':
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
    res['detail'] = first_diff(show_sem(got_s), show_sem(want_s))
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
