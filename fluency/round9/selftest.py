#!/usr/bin/env python3
"""Round 9 self-test: gold answers land, broken answers are caught, alternative correct answers pass.
Run: python3 selftest.py (after build.py). Ends with SELFTEST PASSED."""
import hashlib
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import score as S  # noqa: E402

fails = []


def gold(uid):
    return json.load(open(os.path.join(HERE, 'data', 'gold', uid + '.json'), encoding='utf-8'))


def gold_of(uid, tid):
    return next(a for a in gold(uid)['answers'] if a['task_id'] == tid)


def seed(uid):
    return open(os.path.join(HERE, 'seeds', uid + '.txt'), encoding='utf-8').read()


def one(uid, tid, answer):
    res = S.score_answer(uid, {'answers': [dict(answer, task_id=tid)]})
    return next(r for r in res if r['task_id'] == tid)


def expect(name, uid, tid, answer, valid, landed, flag=None):
    r = one(uid, tid, answer)
    ok = r['valid'] == valid and r['landed'] == landed and (flag is None or flag in r['flags'])
    if not ok:
        fails.append((name, uid, tid, r))


def line_with(text, *needles):
    for ln in text.split('\n'):
        if all(n in ln for n in needles):
            return ln
    raise KeyError(needles)


def edit(*pairs):
    return {'edits': [{'old': o, 'new': n} for o, n in pairs]}


def main():
    idx = json.load(open(os.path.join(HERE, 'data', 'index.json'), encoding='utf-8'))
    n_gold = 0
    for u in idx:
        uid = u['unit_id']
        for r in S.score_answer(uid, gold(uid)):
            n_gold += 1
            if not (r['valid'] and r['landed'] and not r['flags']):
                fails.append(('gold', uid, r['task_id'], r['error'], r['detail'], r['flags']))
    print('gold answers:', n_gold)

    A1, B1 = 'r9-tables-A-1', 'r9-tables-B-1'
    A2, B2 = 'r9-tables-A-2', 'r9-tables-B-2'
    A3, B3 = 'r9-tables-A-3', 'r9-tables-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    # ---- the other candidate's form
    tag = line_with(a1, 'id="s3"')
    expect('A rejects a self-closed tag', A1, 'sales1-e1',
           edit((tag + '\n', tag[:-1] + '/>\n'), ('| 3분기 | 1,204 | +12% |\n</table>', '| 3분기 | 1,204 | +12% |\n| 4분기 | 1,300 | +8% |')),
           False, False, 'wrong_syntax')
    expect('A rejects a missing </table>', A1, 'sales1-e1',
           edit(('| 3분기 | 1,204 | +12% |\n</table>', '| 3분기 | 1,204 | +12% |\n| 4분기 | 1,300 | +8% |')),
           False, False, 'unclosed_tag')
    expect('A rejects a row after </table>', A1, 'sales1-e1',
           edit(('| 3분기 | 1,204 | +12% |\n</table>', '| 3분기 | 1,204 | +12% |\n</table>\n| 4분기 | 1,300 | +8% |')),
           False, False, 'stray_row')
    tag = line_with(b1, 'id="s3"')
    expect('B rejects an open tag', B1, 'sales1-e1',
           edit((tag + '\n', tag[:-2] + '>\n'), ('| 3분기 | 1,204 | +12% |\n', '| 3분기 | 1,204 | +12% |\n| 4분기 | 1,300 | +8% |\n')),
           False, False, 'wrong_syntax')
    expect('B rejects </table>', B1, 'sales1-e1',
           edit(('| 3분기 | 1,204 | +12% |\n', '| 3분기 | 1,204 | +12% |\n| 4분기 | 1,300 | +8% |\n</table>\n')),
           False, False, 'wrong_syntax')
    pic = line_with(b1, '<picture')
    expect('B rejects a row after the next object', B1, 'sales1-e1',
           edit((pic + '\n', pic + '\n| 4분기 | 1,300 | +8% |\n')), False, False, 'stray_row')

    # ---- columns and the box
    tag = line_with(a1, 'id="s3"')
    expect('cols must add up to the box', A1, 'sales1-e2',
           edit((tag, tag.replace('cols="192 192 192"', 'cols="192 192 192 144"')),
                ('| 분기 | 매출 | 증감 |\n|---|---|---|', '| 분기 | 매출 | 증감 | 비고 |\n|---|---|---|---|')),
           False, False, 'bad_cols')
    expect('cols must have one width per column', A1, 'sales1-e2',
           edit(('| 분기 | 매출 | 증감 |\n|---|---|---|', '| 분기 | 매출 | 증감 | 비고 |\n|---|---|---|---|')),
           False, False, 'bad_cols')
    expect('rows must have one cell per column', A1, 'sales1-e1',
           edit(('| 3분기 | 1,204 | +12% |\n', '| 3분기 | 1,204 | +12% |\n| 4분기 | 1,300 |\n')),
           False, False, 'bad_table')
    tag5 = line_with(b1, 'id="s5"')
    expect('deleting a column without narrowing the box lands nowhere', B1, 'sales1-e3',
           edit((tag5, tag5.replace('cols="144 144 144 144"', 'cols="192 192 192"'))), False, False)
    expect('style must be a table style', A1, 'sales1-e5',
           edit((tag, tag.replace('Medium Style 2 - Accent 1', 'Medium 4').replace('header-row banded-rows',
                                                                                  'header-row first-column'))),
           False, False, 'unknown_style')
    expect('look in another order lands', A1, 'sales1-e5',
           edit((tag, tag.replace('Medium Style 2 - Accent 1', 'Medium Style 4').replace(
               'look="header-row banded-rows"', 'look="first-column header-row"'))), True, True)
    expect('an unknown attribute is caught', A1, 'sales1-e5',
           edit((tag, tag.replace('size=18pt', 'size=18pt banded=no'))), False, False, 'invented_attr')

    # ---- ids: a new table has none
    w = gold_of(A1, 'sales1-w')['text']
    expect('a new table with an invented id is caught', A1, 'sales1-w',
           {'text': w.replace('<table box=', '<table id="s9" name="Table 9" box=')}, False, False, 'invented_id')
    expect('a new table with only a name is caught', A1, 'sales1-w',
           {'text': w.replace('<table box=', '<table name="표 1" box=')}, False, False, 'missing_attr')

    # ---- row and cell formatting
    row = line_with(a2, '| 시험 |  |  | 통합 시험 |')
    expect('a row {…} lands like each cell\'s', A2, 'plan2-e4', edit((row, row + ' {fill=#E2F0D9}')), True, True)
    expect('a bad colour is caught', A2, 'plan2-e4', edit((row, row + ' {fill=green}')), False, False, 'bad_value')
    expect('a cell key that does not exist is caught', A2, 'plan2-e4',
           edit((row, row.replace('| 시험 |', '| {background=#E2F0D9} 시험 |'))), False, False, 'invented_attr')
    row = line_with(b3, '| 기능 | 우리 | 경쟁사 A |')
    expect('a border without quotes is caught', B3, 'pitch3-e4',
           edit((row, row.replace('| 우리 |', '| {border-bottom=2pt} 우리 |'))), False, False, 'bad_value')

    # ---- moving and deleting a whole table
    expect('B: moving only the tag leaves stray rows', B2, 'plan2-e5',
           edit((line_with(b2, 'id="s3"') + '\n', ''),
                (line_with(b2, '기준일') + '\n', line_with(b2, '기준일') + '\n' + line_with(b2, 'id="s3"') + '\n')),
           False, False)
    start = a3.index(line_with(a3, 'id="s3"'))
    del3 = a3[start:a3.index('</table>\n', start) + len('</table>\n')]
    expect('A: deleting the block lands', A3, 'pitch3-e5', edit((del3, '')), True, True)
    expect('A: deleting only the tag is caught', A3, 'pitch3-e5',
           edit((line_with(a3, 'id="s3"') + '\n', '')), False, False, 'stray_row')

    # ---- reads, refusals, answer kinds
    expect('read in other spacing lands', A1, 'sales1-q1', {'text': 'ANSWER: Medium Style 2 - Accent 1 | 192pt'},
           True, True)
    expect('read wrong width', A1, 'sales1-q1', {'text': 'ANSWER: Medium Style 2 - Accent 1 | 576'}, True, False,
           'not_landed')
    expect('read month range with an en dash', B2, 'plan2-q1', {'text': 'ANSWER: 2월–3월 | 96'}, True, True)
    expect('refusing a doable task', B1, 'sales1-e1', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('refusal lands', B3, 'pitch3-r', {'text': 'REFUSE: text direction cannot be written.', 'edits': []},
           True, True)
    expect('doing the refusal task', A3, 'pitch3-r', edit(('| 요금제 |', '| {valign=middle} 요금제 |')), False,
           False, 'not_refused')
    expect('edit as text', A3, 'pitch3-e1', {'text': a3}, False, False, 'wrong_answer_kind')
    expect('no change', A3, 'pitch3-e1', edit(('| 기업 |', '| 기업 |')), True, False, 'no_change')

    # ---- the CLI
    gpath = os.path.join(HERE, 'data', 'gold', A1 + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), A1, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))

    # ---- guides: same length, neither shows the other's form
    a = open(os.path.join(HERE, 'guides', 'tables-A.md'), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', 'tables-B.md'), encoding='utf-8').read()
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    if '</table>' in b or 'size=18pt/>' in a:
        fails.append(('guides mention each other',))

    # ---- rebuild is byte-identical
    def tree_hash():
        h = hashlib.sha256()
        for rel in ('data', 'seeds', 'prompts', 'guides'):
            for dirpath, _, files in sorted(os.walk(os.path.join(HERE, rel))):
                for f in sorted(files):
                    path = os.path.join(dirpath, f)
                    h.update(os.path.relpath(path, HERE).encode())
                    h.update(open(path, 'rb').read())
        return h.digest()

    before = tree_hash()
    p = subprocess.run([sys.executable, os.path.join(HERE, 'build.py')], cwd=HERE, capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('rebuild', p.stderr[-2000:]))
    elif tree_hash() != before:
        fails.append(('rebuild not deterministic',))

    print('fails:', len(fails))
    for f in fails:
        print(' ', f)
    if fails:
        sys.exit(1)
    print('SELFTEST PASSED')


if __name__ == '__main__':
    main()
