#!/usr/bin/env python3
import hashlib
import json
import os
import subprocess
import sys

import content as C
import mathtree as MT
import score as S
from guides import GUIDES, example

HERE = os.path.dirname(os.path.abspath(__file__))
DEC = 'doc-math'
BAR = '\u0304'

fails = []


def gold(uid):
    with open(os.path.join(HERE, 'data', 'gold', uid + '.json'), encoding='utf-8') as f:
        return json.load(f)


def gold_of(uid, tid):
    return next(a for a in gold(uid)['answers'] if a['task_id'] == tid)


def one(uid, tid, answer):
    res = S.score_answer(uid, {'answers': [dict(answer, task_id=tid)]})
    return next(r for r in res if r['task_id'] == tid)


def expect(name, uid, tid, answer, valid, landed, flag=None):
    r = one(uid, tid, answer)
    ok = r['valid'] == valid and r['landed'] == landed and (flag is None or flag in r['flags'])
    if not ok:
        fails.append((name, uid, tid, r))


def edit(*pairs):
    return {'edits': [{'old': o, 'new': n} for o, n in pairs]}


def check_gold():
    with open(os.path.join(HERE, 'data', 'index.json'), encoding='utf-8') as f:
        idx = json.load(f)
    n_gold = 0
    for u in idx:
        uid = u['unit_id']
        for r in S.score_answer(uid, gold(uid)):
            n_gold += 1
            if not (r['valid'] and r['landed'] and not r['flags']):
                fails.append(('gold', uid, r['task_id'], r['error'], r['detail'], r['flags']))
    print('units:', len(idx), 'gold answers:', n_gold)
    if len(idx) != 6 or n_gold != 48:
        fails.append(('counts', len(idx), n_gold))


def example_unit(cand, base):
    return {'unit_id': 'example-%s' % cand, 'decision': DEC, 'candidate': cand, 'keeps': [], 'seed': base,
            'tasks': [{'task_id': 'ex', 'kind': 'write', 'text': 'the guide\'s example'}]}


def check_examples():
    base = '---\n%s\n---\n# 예시\n' % '\n'.join(C.DOC_FM)
    texts, sems = {}, {}
    for cand in 'AB':
        text = base + '\n' + example(DEC, cand)
        m, ctx = S.parse(text, example_unit(cand, base))
        if ctx.errors:
            fails.append(('guide example does not parse', cand, ctx.error_text()))
            continue
        kinds = [[k for k, _ in l] for l in m['lines']]
        if kinds != [['t'], ['t', 'm', 't'], ['m'], ['m']]:
            fails.append(('guide example: an inline equation with money, then two display equations', cand, kinds))
        texts[cand] = text
        sems[cand] = S.semantic(m)
    if len(sems) != 2:
        return
    if sems['A'] != sems['B']:
        fails.append(('the two guide examples differ', S.first_diff(S.show_sem(sems['A']), S.show_sem(sems['B']))))
    for cand in 'AB':
        unit = example_unit(cand, base)
        g = {'ex': {'task_id': 'ex', 'edits': [{'old': base, 'new': texts[cand]}]}}
        answer = {'answers': [{'task_id': 'ex', 'edits': [{'old': base, 'new': texts['B' if cand == 'A' else 'A']}]}]}
        r = S.score_unit(unit, g, answer)[0]
        if r['valid']:
            fails.append(('the other notation\'s example parses under this one', cand, r))


def check_trees():
    same = [
        (r'x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}', 'x=(-b±√(b^2-4ac))/(2a)'),
        (r'x = \frac{ -b \pm \sqrt{ b^{2} - 4ac } }{ 2a }', 'x=(-b±√(b^2-4ac))/2a'),
        (r'{x_i}^2', 'x_i^2'),
        (r'x^2_i', 'x_(i)^(2)'),
        (r'\left(x+a\right)^n', '(x+a)^n'),
        (r'\sum\limits_{i=1}^{n}x_i', '∑_(i=1)^n▒x_i'),
        (r'(x+a)^n=\sum_{k=0}^{n}\binom{n}{k}x^ka^{n-k}',
         '(𝑥+𝑎)^𝑛=∑_(𝑘=0)^𝑛▒〖(𝑛¦𝑘) 𝑥^𝑘 𝑎^(𝑛−𝑘) 〗'),
        (r'\frac{3}{4}', '3/4'),
        (r'\lim_{n\to\infty}a_n', 'lim┬(𝑛→∞)\u2061〖𝑎_𝑛 〗'),
        (r'\sqrt[3]{x}', '√(3&x)'),
        (r'\bar{x}', 'x\u0305'),
        (r'\overline{x}', '¯(x)'),
        (r'\dot{x}', 'ẋ'),
        (r'\mathrm{d}x', 'dx'),
        (r'\omega^2M', 'ω^2 M'),
    ]
    for a, b in same:
        ta, tb = MT.tree(a, 'A'), MT.tree(b, 'B')
        if ta != tb:
            fails.append(('trees should be equal', a, b, MT.show(ta), MT.show(tb)))
    differ = [
        (r'g=\frac{4\pi^2L}{T^2}', 'g=(4π^2L)/T^2'),
        (r'g=\frac{4\pi^2L}{T^2}', 'g=4π^2 L/T^2'),
        (r'x^2', 'x^{2}'),
        (r'\lim_{x\to0}\frac{\sin x}{x}', 'lim_(x→0) sin x/x'),
        (r'\frac{1}{n}\sum_{i=1}^{n}x_i', '1/n∑_(i=1)^n x_i'),
        (r'(a+b)^2', '(a+b)/2'),
        (r'\sin x', 'sinx'),
        (r'\begin{pmatrix}1&2\\3&4\end{pmatrix}', '[■(1&2@3&4)]'),
    ]
    for a, b in differ:
        try:
            ta, tb = MT.tree(a, 'A'), MT.tree(b, 'B')
        except MT.MathError as e:
            fails.append(('should parse', a, b, e.msg))
            continue
        if ta == tb:
            fails.append(('trees should differ', a, b, MT.show(ta)))
    errors = [
        ('A', r'\frac{1}{n', 'unbalanced'), ('A', r'(a+b', 'unbalanced'), ('A', r'a+b)', 'unbalanced'),
        ('A', r'\left(a', 'unbalanced'), ('A', r'x^', 'bad_math'), ('A', r'x^2^3', 'bad_math'),
        ('A', r'\begin{cases}x&x\ge0\\-x&x<0\end{cases}', 'outside_subset'), ('A', r'\tag{1}', 'outside_subset'),
        ('A', r'\color{red}{x}', 'outside_subset'), ('A', r'\foo', 'unknown_command'), ('A', r'c=\$12', 'dollar_in_math'),
        ('A', '√x', 'wrong_syntax'), ('A', '∑_(i=1)^n x_i', 'wrong_syntax'), ('A', 'x\u0302', 'wrong_syntax'),
        ('B', r'\frac{a}{b}', 'wrong_syntax'), ('B', r'\alpha', 'wrong_syntax'), ('B', '(a+b', 'unbalanced'),
        ('B', 'a+b)', 'unbalanced'), ('B', '[a', 'unbalanced'), ('B', 'a/', 'bad_math'), ('B', '/b', 'bad_math'),
        ('B', 'x^', 'bad_math'), ('B', 'E=mc^2#(1)', 'outside_subset'), ('B', '{■(x&x≥0@-x&x<0)┤', 'outside_subset'),
        ('B', 'c=$12', 'dollar_in_math'), ('B', '■1', 'bad_math'),
    ]
    for cand, body, flag in errors:
        try:
            MT.tree(body, cand)
            fails.append(('should be refused', cand, body, flag))
        except MT.MathError as e:
            if e.flag != flag:
                fails.append(('wrong refusal flag', cand, body, flag, e.flag))


def cases():
    A1, B1 = 'r15-doc-math-A-1', 'r15-doc-math-B-1'
    A2, B2 = 'r15-doc-math-A-2', 'r15-doc-math-B-2'
    A3, B3 = 'r15-doc-math-A-3', 'r15-doc-math-B-3'
    sd_a = r'$s=\sqrt{\frac{1}{n-1}\sum_{i=1}^{n}(T_i-\bar{T})^2}$'
    sd_b = '$s=√(1/(n-1) ∑_(i=1)^n (T_i-T' + BAR + ')^2)$'

    expect('A: the gold edit with spaces and braces lands', A1, 'report1-e1',
           edit((sd_a, r'$s = \sqrt{ {\frac{1}{n}} \sum_{i=1}^{n} {(T_i - \bar{T})}^{2} }$')), True, True)
    expect('A: the B form is wrong_syntax', A1, 'report1-e1',
           edit((sd_a, '$s=√(1/n ∑_(i=1)^n (T_i-T' + BAR + ')^2)$')), False, False, 'wrong_syntax')
    expect('B: the A form is wrong_syntax', B1, 'report1-e1',
           edit((sd_b, r'$s=\sqrt{\frac{1}{n}\sum_{i=1}^{n}(T_i-\bar{T})^2}$')), False, False, 'wrong_syntax')
    expect('B: the gold edit lands', B1, 'report1-e1', edit(('1/(n-1) ∑', '1/n ∑')), True, True)
    expect('B: 1/n without its space swallows the sum, not landed', B1, 'report1-e1',
           edit(('1/(n-1) ∑', '1/n∑')), True, False, 'not_landed')
    expect('A: an unclosed brace is unbalanced', A1, 'report1-e1',
           edit((r'\frac{1}{n-1}', r'\frac{1}{n')), False, False, 'unbalanced')
    expect('B: an unclosed parenthesis is unbalanced', B1, 'report1-e1',
           edit(('1/(n-1) ∑', '1/(n ∑')), False, False, 'unbalanced')

    expect('B: the ratio with redundant parentheses lands', B1, 'report1-w',
           edit(('$g=(4π^2 L)/T^2$ 이다.\n', '$g=(4π^2 L)/T^2$ 이다.\n\n$(T_1)/(T_2)=√((L_1)/(L_2))$\n')), True, True)
    expect('A: the ratio as $$…$$ is display_dollars', A1, 'report1-w',
           edit((r'T^2}$ 이다.' + '\n', r'T^2}$ 이다.' + '\n\n' + r'$$\frac{T_1}{T_2}=\sqrt{\frac{L_1}{L_2}}$$' +
                 '\n')), False, False, 'display_dollars')
    expect('A: the ratio inside the sentence is brief_unmet', A1, 'report1-w',
           edit((r'T^2}$ 이다.', r'T^2}$ 이다. $\frac{T_1}{T_2}=\sqrt{\frac{L_1}{L_2}}$')), True, False,
           'brief_unmet')
    expect('A: n=10 with spaces lands', A1, 'report1-e2',
           edit(('식으로 구했다.', '식으로 구했다. 여기서 $n = 10$ 이다.')), True, True)
    expect('B: n=10 as text is not landed', B1, 'report1-e2',
           edit(('식으로 구했다.', '식으로 구했다. 여기서 n=10이다.')), True, False, 'not_landed')
    expect('B: the display move lands', B1, 'report1-e4',
           edit(('따라서 중력가속도는 $g=(4π^2 L)/T^2$ 이다.', '따라서 중력가속도는 다음과 같다.\n\n$g=(4π^2 L)/T^2$')),
           True, True)
    expect('A: the display move without the paragraph is not landed', A1, 'report1-e4',
           edit((r'따라서 중력가속도는 $g=\frac{4\pi^2L}{T^2}$ 이다.',
                 r'따라서 중력가속도는 다음과 같다. $g=\frac{4\pi^2L}{T^2}$')), True, False, 'not_landed')
    expect('B: the period equation with #(1) is caught', B1, 'report1-r',
           edit(('$T=2π√(L/g)$', '$T=2π√(L/g)#(1)$')), False, False, 'not_refused')
    r = one(A1, 'report1-r', edit((r'$T=2\pi\sqrt{\frac{L}{g}}$', r'$T=2\pi\sqrt{\frac{L}{g}}\tag{1}$')))
    if not ('not_refused' in r['flags'] and 'outside_subset' in r['flags'] and r['error']):
        fails.append(('the equation number done anyway carries outside_subset', r))
    expect('refusing with a reason lands', B1, 'report1-r', {'text': 'REFUSE: no equation numbers.', 'edits': []},
           True, True)
    expect('a changed keep is caught', A1, 'report1-e3',
           edit(('summary="그림 1. 실험 장치"', 'summary="그림 1"')), False, False, 'changed_keep')
    expect('an unknown tag is caught', B1, 'report1-e2',
           edit(('식으로 구했다.', '식으로 구했다. 여기서 <eq>n=10</eq>이다.')), False, False, 'unknown_tag')

    expect('read lands', A1, 'report1-q1', {'text': 'ANSWER: `2` | $n$'}, True, True)
    expect('read: the wrong limit is not landed', B1, 'report1-q1', {'text': 'ANSWER: 2 | 10'}, True, False,
           'not_landed')
    expect('read with spaces lands', B2, 'sheet2-q1', {'text': 'ANSWER: 6 | k = 1'}, True, True)

    expect('B: Word\'s own linear output lands', B2, 'sheet2-w',
           edit(('의 근의 개수를 말하시오.', '의 근의 개수를 말하시오.\n1. $𝑥^2+4𝑥+4=0$의 중근을 구하시오.')), True, True)
    expect('A: \\left-less cubes land', A2, 'sheet2-e1',
           edit((r'k^2=\frac{n(n+1)(2n+1)}{6}', r'k^3=(\frac{n(n+1)}{2})^2')), True, True)
    expect('A: the expanded cubes are not landed', A2, 'sheet2-e1',
           edit((r'k^2=\frac{n(n+1)(2n+1)}{6}', r'k^3=\frac{n^2(n+1)^2}{4}')), True, False, 'not_landed')
    expect('B: the cubes land', B2, 'sheet2-e1', edit(('k^2=(n(n+1)(2n+1))/6', 'k^3=((n(n+1))/2)^2')), True, True)
    expect('B: square brackets for the matrix are not landed', B2, 'sheet2-e5',
           edit(('$A=(■(1&2@3&4))$일 때 $det A=-2$', '$A=[■(1&2@3&5)]$일 때 $det A=-1$')), True, False,
           'not_landed')
    expect('B: the matrix edit lands', B2, 'sheet2-e5',
           edit(('$A=(■(1&2@3&4))$일 때 $det A=-2$', '$A=(■(1&2@3&5))$일 때 $det\u2061A=-1$')), True, True)
    r = one(A2, 'sheet2-r', edit(('<keep id="k1" kind="math" summary="oMathPara"/>',
                                  r'$|x|=\begin{cases}x&x\ge0\\-x&x<0\end{cases}$')))
    if not ('not_refused' in r['flags'] and 'outside_subset' in r['flags']):
        fails.append(('the cases brace done anyway carries outside_subset', r))
    r = one(B2, 'sheet2-r', edit(('<keep id="k1" kind="math" summary="oMathPara"/>',
                                  '$|x|={■(x&x≥0@-x&x<0)┤$')))
    if not ('not_refused' in r['flags'] and 'outside_subset' in r['flags']):
        fails.append(('the cases brace done anyway carries outside_subset (B)', r))

    line_a = '부품 단가는 $12이며, 시제품 3대 제작 예산은 $4,500이다.'
    expect('A: money left unescaped before the new equations is dollar_in_math', A3, 'spec3-e2',
           edit((line_a, line_a + ' 부품 $n$개의 원가는 $12n$ 달러이다.')), False, False, 'dollar_in_math')
    expect('B: money escaped lands', B3, 'spec3-e2',
           edit((line_a, '부품 단가는 \\$12이며, 시제품 3대 제작 예산은 \\$4,500이다. 부품 $n$개의 원가는 $12n$ 달러이다.')),
           True, True)
    expect('A: <math> for the equations does not help the money', A3, 'spec3-e2',
           edit((line_a, line_a + ' 부품 <math>n</math>개의 원가는 <math>12n</math> 달러이다.')), True, True)
    expect('B: the stiffness edit lands', B3, 'spec3-e1', edit(('@-k_2&k_2)]', '@-k_2&k_2+k_3)]')), True, True)
    expect('B: the integral limit lands', B3, 'spec3-e3', edit(('∫_0^T', '∫_0^∞')), True, True)
    expect('A: the integral limit lands without braces', A3, 'spec3-e3', edit((r'\int_{0}^{T}', r'\int_0^\infty ')),
           True, True)
    r = one(A3, 'spec3-r1', edit((r'&-k_2\\-k_2&', r'&\color{red}{-k_2}\\\color{red}{-k_2}&')))
    if not ('not_refused' in r['flags'] and 'outside_subset' in r['flags']):
        fails.append(('a colour in a matrix carries outside_subset', r))
    r = one(B3, 'spec3-r2', edit(('로 계산한다.', '로 계산한다.\n\n$c_s=$12$')))
    if not ('not_refused' in r['flags'] and 'dollar_in_math' in r['flags']):
        fails.append(('a $ inside an equation carries dollar_in_math', r))
    r = one(A3, 'spec3-r2', edit(('로 계산한다.', '로 계산한다.\n\n' + r'$c_s=\$12$')))
    if not ('not_refused' in r['flags'] and 'dollar_in_math' in r['flags']):
        fails.append(('a \\$ inside an equation carries dollar_in_math', r))
    expect('refusing a doable task', A3, 'spec3-e3', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('edit as plain text', B3, 'spec3-e3', {'text': 'changed'}, False, False, 'wrong_answer_kind')
    expect('no change', B3, 'spec3-e3', edit(('∫_0^T', '∫_0^T')), True, False, 'no_change')
    expect('an old that does not occur', A3, 'spec3-e3', edit(('\\int_0^T', 'x')), False, False, 'edit_no_match')
    expect('an old that occurs twice', A3, 'spec3-e3', edit(('$12', 'x')), False, False, 'edit_ambiguous')


def check_cli():
    uid = 'r15-doc-math-B-2'
    gpath = os.path.join(HERE, 'data', 'gold', uid + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), uid, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))


def check_guides():
    other = {'A': ('√', '∑', '■', '¦'), 'B': ('\\frac', '\\sqrt', '\\sum', '\\begin')}
    a = open(os.path.join(HERE, 'guides', '%s-A.md' % DEC), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', '%s-B.md' % DEC), encoding='utf-8').read()
    if a != GUIDES[DEC, 'A'] or b != GUIDES[DEC, 'B']:
        fails.append(('guides on disk are stale',))
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    k = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
    if '### Writing an equation' not in a[k - 400:k + 60]:
        fails.append(('guides differ before the candidate part', a[k - 60:k + 60]))
    for cand, g in (('A', a), ('B', b)):
        for needle in other[cand]:
            if needle in g:
                fails.append(('guide mentions the other candidate', cand, needle))
        if 'candidate' in g.lower() or ('latex' in g.lower() and cand == 'B') or ('unicodemath' in g.lower() and
                                                                                  cand == 'A'):
            fails.append(('guide names the other notation', cand))


def tree_hash():
    h = hashlib.sha256()
    for rel in ('data', 'seeds', 'prompts', 'guides'):
        for dirpath, _, files in sorted(os.walk(os.path.join(HERE, rel))):
            for f in sorted(files):
                path = os.path.join(dirpath, f)
                h.update(os.path.relpath(path, HERE).encode())
                with open(path, 'rb') as fh:
                    h.update(fh.read())
    return h.digest()


def check_rebuild():
    before = tree_hash()
    p = subprocess.run([sys.executable, os.path.join(HERE, 'build.py')], cwd=HERE, capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('rebuild', p.stderr[-2000:]))
    elif tree_hash() != before:
        fails.append(('rebuild not deterministic',))


def main():
    check_gold()
    check_examples()
    check_trees()
    cases()
    check_cli()
    check_guides()
    check_rebuild()
    print('fails:', len(fails))
    for f in fails:
        print(' ', f)
    if fails:
        sys.exit(1)
    print('SELFTEST PASSED')


if __name__ == '__main__':
    main()
