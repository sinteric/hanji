#!/usr/bin/env python3
"""Round 11 self-test: gold answers land, broken answers are caught, alternative correct answers pass.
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


def block(text, *needles):
    start = text.index(line_with(text, *needles))
    return text[start:text.index('</chart>\n', start) + len('</chart>\n')]


def edit(*pairs):
    return {'edits': [{'old': o, 'new': n} for o, n in pairs]}


def check_gold():
    idx = json.load(open(os.path.join(HERE, 'data', 'index.json'), encoding='utf-8'))
    n_gold = 0
    for u in idx:
        uid = u['unit_id']
        for r in S.score_answer(uid, gold(uid)):
            n_gold += 1
            if not (r['valid'] and r['landed'] and not r['flags']):
                fails.append(('gold', uid, r['task_id'], r['error'], r['detail'], r['flags']))
    print('units:', len(idx), 'gold answers:', n_gold)
    if len(idx) != 12 or n_gold != 96:
        fails.append(('counts', len(idx), n_gold))


def pres_cases():
    A1, B1 = 'r11-pres-charts-A-1', 'r11-pres-charts-B-1'
    A2, B2 = 'r11-pres-charts-A-2', 'r11-pres-charts-B-2'
    A3, B3 = 'r11-pres-charts-A-3', 'r11-pres-charts-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    blk = block(a1, '<chart', 'id="s3"')
    bl = line_with(b1, '<chart', 'id="s3"')
    expect('A rejects the one-line form', A1, 'results1-e1',
           edit((blk, bl.replace('|10.2|', '|10.5|') + '\n')), False, False, 'wrong_syntax')
    expect('A rejects a missing </chart>', A1, 'results1-e2',
           edit(('| 3분기 | 14.6 | 10.9 |\n</chart>\n', '| 3분기 | 14.6 | 10.9 |\n| 4분기 | 15.2 | 11.3 |\n')),
           False, False, 'unclosed_tag')
    expect('A rejects a row after </chart>', A1, 'results1-e2',
           edit(('| 3분기 | 14.6 | 10.9 |\n</chart>\n', '| 3분기 | 14.6 | 10.9 |\n</chart>\n| 4분기 | 15.2 | 11.3 |\n')),
           False, False, 'stray_row')
    expect('B rejects the block form', B1, 'results1-e1',
           edit((bl + '\n', blk.replace('| 2분기 | 13.1 | 10.2 |', '| 2분기 | 13.1 | 10.5 |'))), False, False,
           'wrong_syntax')
    shape = line_with(b1, 'TextBox 3')
    expect('B rejects a row after the chart line', B1, 'results1-e2',
           edit((shape + '\n', '| 4분기 | 15.2 | 11.3 |\n' + shape + '\n')), False, False, 'stray_row')
    expect('B: a category without its values is a count mismatch', B1, 'results1-e2',
           edit(('categories="1분기|2분기|3분기"', 'categories="1분기|2분기|3분기|4분기"'),
                ('14.6; 영업 비용', '14.6|15.2; 영업 비용')), False, False, 'count_mismatch')
    expect('A: a row with a missing value is a count mismatch', A1, 'results1-e2',
           edit(('| 3분기 | 14.6 | 10.9 |\n', '| 3분기 | 14.6 | 10.9 |\n| 4분기 | 15.2 |\n')), False, False,
           'count_mismatch')
    expect('A: a series header without its cells is a count mismatch', A1, 'results1-e3',
           edit(('|  | 매출 | 영업 비용 |\n|---|---|---|', '|  | 매출 | 영업 비용 | 영업 이익 |\n|---|---|---|---|')),
           False, False, 'count_mismatch')
    expect('A: text in a value is caught', A1, 'results1-e1', edit(('| 2분기 | 13.1 | 10.2 |', '| 2분기 | 13.1 | 약 10 |')),
           False, False, 'bad_value')
    expect('B: a thousands separator is caught', B2, 'plan2-e4',
           edit(('8.5|9.1|9.8|"', '8.5|9.1|9.8|1,060"')), False, False, 'bad_value')
    expect('A: a merged cell is caught', A2, 'plan2-e4', edit(('| 2026/4분기 | 61 |  |', '| 2026/4분기 || 10.6 |')),
           False, False, 'bad_table')
    expect('doing the text-value refusal is caught', A1, 'results1-r',
           edit(('| 3분기 | 14.6 | 10.9 |\n', '| 3분기 | 14.6 | 10.9 |\n| 4분기 | 집계 중 | 11.3 |\n')), False, False,
           'not_refused')
    r = one(A1, 'results1-r', edit(('| 3분기 | 14.6 | 10.9 |\n', '| 3분기 | 14.6 | 10.9 |\n| 4분기 | 집계 중 | 11.3 |\n')))
    if 'bad_value' not in r['flags']:
        fails.append(('a done refusal carries what hanji refuses', r))
    expect('a type not in the list is caught', B2, 'plan2-r',
           edit(('type=doughnut', 'type=3d-pie')), False, False, 'bad_type')
    expect('clustered-column is not a type', A1, 'results1-e4',
           edit(('type=pie', 'type=clustered-column')), False, False, 'bad_type')

    w = gold_of(A1, 'results1-w')['text']
    expect('a new chart with an invented id is caught', A1, 'results1-w',
           {'text': w.replace('<chart box=', '<chart id="s9" name="Chart 9" box=')}, False, False, 'invented_id')
    expect('a new chart with only a name is caught', A1, 'results1-w',
           {'text': w.replace('<chart box=', '<chart name="차트 1" box=')}, False, False, 'missing_attr')
    expect('a changed id is caught', B1, 'results1-e4',
           edit(('id="s4" name="Chart 3"', 'id="s9" name="Chart 3"'), ('type=pie', 'type=doughnut')), False, False,
           'changed_id')
    expect('a renamed chart is caught', A1, 'results1-e4',
           edit(('id="s4" name="Chart 3"', 'id="s4" name="매출 구성 차트"'), ('type=pie', 'type=doughnut')), False,
           False, 'changed_id')
    expect('an unknown chart attribute is caught', A1, 'results1-e5',
           edit(('title="분기별 매출과 비용"', 'title="분기별 매출과 영업 비용 (억 원)" legend=right')), False, False,
           'invented_attr')
    expect('A: categories= on the tag is the other form', A3, 'review3-e2',
           edit(('type=column title="채널별 가입 (명)">', 'type=column title="채널별 가입 (명)" categories="9월|10월|11월">')),
           False, False, 'wrong_syntax')

    expect('1.20 lands as 1.2', A1, 'results1-e1', edit(('| 2분기 | 13.1 | 10.2 |', '| 2분기 | 13.1 | 10.50 |')),
           True, True)
    expect('B: spaces around values land', B1, 'results1-e1',
           edit(('영업 비용: 9.8|10.2|10.9', '영업 비용: 9.8 | 10.5 | 10.9')), True, True)
    tag = line_with(a1, '<chart', 'id="s4"')
    expect('attributes in another order land', A1, 'results1-e4',
           edit((tag, '<chart type="doughnut" title="3분기 매출 구성" id="s4" name="Chart 3" box="64 120 400 360">')),
           True, True)
    expect('A: an empty header cell written | | lands', A1, 'results1-e4',
           edit(('|  | 비중 |', '| | 비중 |'), ('type=pie', 'type=doughnut')), True, True)
    expect('title="" counts as no title', B3, 'review3-e4',
           edit(('title="채널별 고객 만족도 (%)"', 'title=""')), True, True)
    expect('a pie with two series is valid (Excel keeps them)', A1, 'results1-e4',
           edit(('|  | 비중 |\n|---|---|\n| 구독 | 55 |\n| 라이선스 | 30 |\n| 유지보수, 교육 | 15 |',
                 '|  | 비중 | 목표 |\n|---|---|---|\n| 구독 | 55 | 50 |\n| 라이선스 | 30 | 30 |\n| 유지보수, 교육 | 15 | 20 |'),
                ('type=pie', 'type=doughnut')), True, False, 'not_landed')
    full = gold_of(B2, 'plan2-e1')
    expect('B: gold of another task does not land', B2, 'plan2-e3', full, True, False, 'not_landed')
    blk3 = block(a3, '<chart', 'id="s4"')
    expect('A: deleting a whole chart is valid', A3, 'review3-e4', edit((blk3, '')), True, False, 'not_landed')
    expect('A: deleting only the tag leaves stray rows', A3, 'review3-e4',
           edit((line_with(a3, '<chart', 'id="s4"') + '\n', '')), False, False, 'stray_row')

    expect('read: 14.60 and spaces land', A1, 'results1-q1', {'text': 'ANSWER: 14.60|15'}, True, True)
    expect('read: wrong value', B1, 'results1-q1', {'text': 'ANSWER: 13.1 | 15'}, True, False, 'not_landed')
    expect('refusing a doable task', B1, 'results1-e1', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('refusal lands', B2, 'plan2-r', {'text': 'REFUSE: 3-D charts cannot be written.', 'edits': []}, True, True)
    expect('edit as text', A3, 'review3-e1', {'text': a3}, False, False, 'wrong_answer_kind')
    expect('no change', A3, 'review3-e1', edit(('| 9월 |', '| 9월 |')), True, False, 'no_change')


def sheet_cases():
    A1, B1 = 'r11-sheet-charts-A-1', 'r11-sheet-charts-B-1'
    A2, B2 = 'r11-sheet-charts-A-2', 'r11-sheet-charts-B-2'
    A3, B3 = 'r11-sheet-charts-A-3', 'r11-sheet-charts-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    blk = block(a1, '지점별 매출')
    bl = line_with(b1, '지점별 매출')
    expect('A rejects the one-line form', A1, 'sales1-e3',
           edit((blk, bl.replace('type=column', 'type=bar') + '\n')), False, False, 'wrong_syntax')
    expect('A rejects a missing </chart>', A1, 'sales1-e2',
           edit(('| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |\n</chart>\n',
                 '| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |\n| 매출!F3 | 매출!$B$4:$B$13 | 매출!$F$4:$F$13 |\n')),
           False, False, 'unclosed_tag')
    expect('B rejects the block form', B1, 'sales1-e3',
           edit((bl + '\n', blk.replace('type=column', 'type=bar'))), False, False, 'wrong_syntax')
    expect('B rejects a row after the chart line', B1, 'sales1-e2',
           edit((bl + '\n', bl + '\n| 매출!F3 | 매출!$B$4:$B$13 | 매출!$F$4:$F$13 |\n')), False, False, 'stray_row')
    expect('A: the wrong header is caught', A2, 'budget2-e1',
           edit(('| 예산!B3 | 예산!$A$4:$A$9 | 예산!$B$4:$B$9 |\n| 예산!C3 | 예산!$A$4:$A$9 | 예산!$C$4:$C$9 |',
                 '| 예산!B3 | 예산!$A$4:$A$9 | 예산!$B$4:$B$9 |'),
                ('<chart type=bar title="부서별 예산" at=G3>\n| series | categories | values |',
                 '<chart type=bar title="부서별 예산" at=G3>\n| 이름 | 항목 | 값 |')), False, False, 'bad_table')

    expect('a range without its sheet is caught', A1, 'sales1-e2',
           edit(('| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |\n',
                 '| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |\n| 매출!F3 | 매출!$B$4:$B$13 | $F$4:$F$13 |\n')),
           False, False, 'bad_range')
    expect('a range of several columns is caught', B1, 'sales1-e2',
           edit(('매출!E3: 매출!$E$4:$E$13"', '매출!E3: 매출!$E$4:$F$13"')), False, False, 'bad_range')
    expect('a name that is a range is caught', B3, 'kpi3-e3',
           edit(('series="월별!B1: 월별!$B$2:$B$13"', 'series="월별!B1: 월별!$B$2:$B$13; 월별!C1:C13: 월별!$C$2:$C$13"')),
           False, False, 'bad_range')
    expect('a sheet the workbook does not have is caught', A2, 'budget2-e4',
           edit(('| 예산!B3 | 예산!$A$4:$A$9 | 예산!$B$4:$B$9 |', '| 연간!D3 | 예산!$A$4:$A$9 | 연간!$D$4:$D$9 |')),
           False, False, 'unknown_sheet')
    r = one(B1, 'sales1-r', edit(('매출!E3: 매출!$E$4:$E$13"', '매출!E3: 매출!$E$4:$E$13; 전년 매출: 2025실적!$D$4:$D$13"')))
    if not ('not_refused' in r['flags'] and 'unknown_sheet' in r['flags']):
        fails.append(('doing the missing-sheet refusal carries unknown_sheet', r))
    expect('only the categories cut to row 8 is a count mismatch', A1, 'sales1-e1',
           edit(('| 매출!D3 | 매출!$B$4:$B$13 |', '| 매출!D3 | 매출!$B$4:$B$8 |'),
                ('| 매출!E3 | 매출!$B$4:$B$13 |', '| 매출!E3 | 매출!$B$4:$B$8 |')), False, False, 'count_mismatch')
    expect('B: only the categories cut is a count mismatch', B1, 'sales1-e1',
           edit(('categories=매출!$B$4:$B$13', 'categories=매출!$B$4:$B$8')), False, False, 'count_mismatch')
    expect('an id on a workbook chart is caught', A3, 'kpi3-e1',
           edit(('<chart type=area title="월별 방문자" at=E2>', '<chart id="c1" type=area title="월별 방문자" at=E16>')),
           False, False, 'invented_attr')
    expect('a 3-D type is caught', B2, 'budget2-r', edit(('type=bar', 'type=3d-bar')), False, False, 'bad_type')
    expect('B: a raw quote in a text name is caught', B1, 'sales1-e5',
           edit(('series="&quot;제품군 비중&quot;: 요약!$B$4:$B$7"', 'series=""제품군 비중": 요약!$B$4:$B$7"')),
           False, False)
    expect('at must be one cell', A1, 'sales1-e4', edit(('at=D22', 'at=J3:N18')), False, False, 'bad_range')
    w = gold_of(A3, 'kpi3-w')['text']
    expect('a chart outside its sheet is caught', A3, 'kpi3-w',
           {'text': w.replace('<chart', '</sheet>\n\n<chart').replace('</chart>\n\n</sheet>', '</chart>')},
           False, False, 'outside_sheet')

    expect('ranges without $ land', A1, 'sales1-e2',
           edit(('| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |\n',
                 '| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |\n| 매출!F3 | 매출!B4:B13 | 매출!F4:F13 |\n')),
           True, True)
    expect('a quoted sheet name and a $-name land', B1, 'sales1-e2',
           edit(('매출!E3: 매출!$E$4:$E$13"', "매출!E3: 매출!$E$4:$E$13; '매출'!$F$3: '매출'!$F$4:$F$13\"")), True, True)
    expect('quoted at and type land', B1, 'sales1-e4', edit(('type=pie title="제품군별 비중" at=D22',
                                                             'title="제품군별 비중" at="J3" type="pie"')), True, True)
    expect('B: a colon with no space before the values lands', B2, 'budget2-e4',
           edit(('series="예산!B3: 예산!$B$4:$B$9;', 'series="예산!D3:예산!$D$4:$D$9;')), True, True)
    expect('A: a text name lands as written in quotes', A1, 'sales1-e5',
           edit(('| "제품군 비중" |', '| 요약!$B$3 |')), True, True)
    expect('B: dropping the text name\'s quotes does not land', B1, 'sales1-e5',
           edit(('&quot;제품군 비중&quot;:', '제품군 비중:')), False, False, 'bad_range')
    expect('A: deleting a series row lands', A2, 'budget2-e1',
           edit(('| 예산!C3 | 예산!$A$4:$A$9 | 예산!$C$4:$C$9 |\n', '')), True, True)
    expect('removing the title lands', B3, 'kpi3-e5', edit(('type=area title="월별 방문자" at=E2', 'type=area at=E2')),
           True, True)

    expect('read without $ lands', A1, 'sales1-q1', {'text': 'ANSWER: 매출!E4:E13 | D22'}, True, True)
    expect('read: wrong range', B1, 'sales1-q1', {'text': 'ANSWER: 매출!$D$4:$D$13 | D22'}, True, False, 'not_landed')
    expect('read: type and range', B3, 'kpi3-q1', {'text': 'ANSWER: Doughnut | `채널!$B$4:$B$9`'}, True, True)
    expect('refusal lands', A3, 'kpi3-r', {'text': 'REFUSE: radar is not a chart type here.', 'edits': []}, True, True)
    expect('refusing a doable task', A2, 'budget2-e3', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')


def check_cli():
    uid = 'r11-sheet-charts-B-2'
    gpath = os.path.join(HERE, 'data', 'gold', uid + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), uid, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))


def check_guides():
    other = {('pres-charts', 'A'): ('categories="', 'series="'),
             ('pres-charts', 'B'): ('</chart>',),
             ('sheet-charts', 'A'): ('categories=', 'series="', '&quot;'),
             ('sheet-charts', 'B'): ('</chart>', '| series | categories | values |')}
    for dec in ('pres-charts', 'sheet-charts'):
        a = open(os.path.join(HERE, 'guides', '%s-A.md' % dec), encoding='utf-8').read()
        b = open(os.path.join(HERE, 'guides', '%s-B.md' % dec), encoding='utf-8').read()
        if len(a) != len(b):
            fails.append(('guide length', dec, len(a), len(b)))
        k = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
        if '### Writing a chart' not in a[k - 40:k + 40]:
            fails.append(('guides differ before the candidate part', dec))
        for cand, g in (('A', a), ('B', b)):
            for needle in other[dec, cand]:
                if needle in g:
                    fails.append(('guide mentions the other candidate', dec, cand, needle))
            if 'candidate' in g.lower():
                fails.append(('guide names a candidate', dec, cand))


def tree_hash():
    h = hashlib.sha256()
    for rel in ('data', 'seeds', 'prompts', 'guides'):
        for dirpath, _, files in sorted(os.walk(os.path.join(HERE, rel))):
            for f in sorted(files):
                path = os.path.join(dirpath, f)
                h.update(os.path.relpath(path, HERE).encode())
                h.update(open(path, 'rb').read())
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
    pres_cases()
    sheet_cases()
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
