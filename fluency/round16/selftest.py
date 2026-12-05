#!/usr/bin/env python3
import hashlib
import json
import os
import subprocess
import sys

import content as C
import guides as G
import score as S

HERE = os.path.dirname(os.path.abspath(__file__))
DEC = 'pres-diagrams'

fails = []


def gold(uid):
    return json.load(open(os.path.join(HERE, 'data', 'gold', uid + '.json'), encoding='utf-8'))


def seed(uid):
    return open(os.path.join(HERE, 'seeds', uid + '.txt'), encoding='utf-8').read()


def unit(uid):
    return json.load(open(os.path.join(HERE, 'data', 'units', uid + '.json'), encoding='utf-8'))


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
    return text[start:text.index('</diagram>\n', start) + len('</diagram>\n')]


def edit(*pairs):
    return {'edits': [{'old': o, 'new': n} for o, n in pairs]}


def uid(cand, rep):
    return 'r16-%s-%s-%d' % (DEC, cand, rep)


def check_gold():
    idx = json.load(open(os.path.join(HERE, 'data', 'index.json'), encoding='utf-8'))
    n_gold = 0
    for u in idx:
        for r in S.score_answer(u['unit_id'], gold(u['unit_id'])):
            n_gold += 1
            if not (r['valid'] and r['landed'] and not r['flags']):
                fails.append(('gold', u['unit_id'], r['task_id'], r['error'], r['detail'], r['flags']))
    print('units:', len(idx), 'gold answers:', n_gold)
    if len(idx) != 6 or n_gold != 48:
        fails.append(('counts', len(idx), n_gold))


def check_same_meaning():
    n = 0
    for rep in (1, 2, 3):
        ua, ub = unit(uid('A', rep)), unit(uid('B', rep))
        ma, ca = S.parse(ua['seed'], ua)
        mb, cb = S.parse(ub['seed'], ub)
        if ca.errors or cb.errors or S.semantic(ma) != S.semantic(mb):
            fails.append(('seeds differ', rep, S.first_diff(S.semantic(ma), S.semantic(mb))))
        n += 1
        ga = {a['task_id']: a for a in gold(uid('A', rep))['answers']}
        gb = {a['task_id']: a for a in gold(uid('B', rep))['answers']}
        for t in ua['tasks']:
            if t['kind'] != 'edit':
                continue
            ta, _, _ = S.apply_edits(ua['seed'], ga[t['task_id']]['edits'])
            tb, _, _ = S.apply_edits(ub['seed'], gb[t['task_id']]['edits'])
            ma, ca = S.parse(ta, ua)
            mb, cb = S.parse(tb, ub)
            if ca.errors or cb.errors or S.semantic(ma) != S.semantic(mb):
                fails.append(('gold differs', t['task_id'], S.first_diff(S.semantic(ma), S.semantic(mb))))
            n += 1
    print('A and B mean the same: %d seeds and golds' % n)


def launch_cases():
    A1, B1 = uid('A', 1), uid('B', 1)
    a1, b1 = seed(A1), seed(B1)
    blk = block(a1, '<diagram', 'id="s3"')
    bl = line_with(b1, '<diagram', 'id="s3"')
    expect('A rejects the one-line form', A1, 'launch1-e3', edit((blk, bl + '\n')), False, False, 'wrong_syntax')
    expect('A rejects nodes= on the tag', A1, 'launch1-e3',
           edit(('layout=lProcess2>', 'layout=lProcess2 nodes="제품">')), False, False, 'wrong_syntax')
    expect('A rejects a missing </diagram>', A1, 'launch1-e3',
           edit(('  - FAQ; 이용 약관 개정\n</diagram>\n', '  - FAQ; 이용 약관 개정\n')), False, False, 'unclosed_tag')
    expect('A rejects an item after </diagram>', A1, 'launch1-e3',
           edit(('  - FAQ; 이용 약관 개정\n</diagram>\n', '  - FAQ; 이용 약관 개정\n</diagram>\n  - 보도자료 배포\n')),
           False, False, 'stray_item')
    expect('A rejects a three-space indent', A1, 'launch1-e3',
           edit(('  - 인플루언서 협업\n', '  - 인플루언서 협업\n   - 보도자료 배포\n')), False, False, 'bad_indent')
    expect('A rejects a child before any top-level node', A1, 'launch1-e5',
           edit(('layout=lProcess2>\n- 제품', 'layout=lProcess2>\n  - 제품')), False, False, 'bad_indent')
    expect('A rejects &#10; between paragraphs', A1, 'launch1-e1',
           edit(('- 3월: 정식 출시\n', '- 3월: 정식 출시&#10;(iOS/Android)\n')), False, False, 'wrong_syntax')
    r = one(A1, 'launch1-r', edit(('  - 결제/정산 연동\n', '  - 결제/정산 연동\n    - 카드 결제\n    - 계좌 이체\n')))
    if not ('not_refused' in r['flags'] and 'third_level' in r['flags']):
        fails.append(('A: doing the third-level refusal carries third_level', r))
    expect('A: a third level in an edit task is invalid', A1, 'launch1-e3',
           edit(('  - 인플루언서 협업\n', '  - 인플루언서 협업\n    - 보도자료 배포\n')), False, False, 'third_level')
    expect('B rejects the block form', B1, 'launch1-e3', edit((bl + '\n', blk)), False, False, 'wrong_syntax')
    expect('B rejects a lone backslash', B1, 'launch1-e1',
           edit(('3월\\: 정식 출시;', '3월\\: 정식 출시 \\(iOS/Android\\);')), False, False, 'bad_escape')
    expect('B rejects an unescaped | in a step', B1, 'launch1-e1',
           edit(('3월\\: 정식 출시;', '3월\\: 정식 출시 (iOS|Android);')), False, False, 'bad_escape')
    expect('B: an unescaped : makes a child, valid but not landed', B1, 'launch1-e1',
           edit(('3월\\: 정식 출시;', '3월: 정식 출시 (iOS/Android);')), True, False, 'not_landed')
    expect('B rejects <p/> between paragraphs', B1, 'launch1-e2',
           edit(('2월\\: 베타 테스트;', '2월\\: 베타 테스트<p/>2월 말\\: 가격 확정;')), False, False, 'wrong_syntax')
    r = one(B1, 'launch1-r', edit(('|결제/정산 연동|', '|결제/정산 연동: 카드 결제|계좌 이체|')))
    if not ('not_refused' in r['flags'] and 'third_level' in r['flags']):
        fails.append(('B: doing the third-level refusal carries third_level', r))
    expect('B: a child on the wrong parent is not landed', B1, 'launch1-e3',
           edit(('인플루언서 협업; 운영: 고객센터 교육|', '인플루언서 협업; 운영: 보도자료 배포|고객센터 교육|')), True, False,
           'not_landed')
    expect('a renamed diagram is caught', A1, 'launch1-e6',
           edit(('id="s4" name="Diagram 3" box="600 130 320 300"', 'id="s4" name="예산 절차" box="600 110 320 340"')),
           False, False, 'changed_id')
    expect('a malformed box is caught', B1, 'launch1-e6',
           edit(('box="600 130 320 300"', 'box="600 110 320"')), False, False, 'bad_value')
    expect('an unknown diagram attribute is caught', A1, 'launch1-e6',
           edit(('box="600 130 320 300" layout=process1>', 'box="600 110 320 340" layout=process1 style=colorful>')),
           False, False, 'invented_attr')
    expect('a diagram without its layout is caught', B1, 'launch1-e6',
           edit(('box="600 130 320 300" layout=process1 ', 'box="600 110 320 340" ')), False, False, 'missing_attr')
    expect('a slot diagram with a box on its tag is caught', A1, 'launch1-e1',
           edit(('<diagram layout=hProcess9>', '<diagram box="48 120 864 360" layout=hProcess9>')), False, False,
           'bad_slot')
    d3 = line_with(b1, 'id="s4" name="Diagram 3"') + '\n'
    expect('a copied diagram on the same slide is caught', B1, 'launch1-e6', edit((d3, d3 + d3)), False, False,
           'duplicate_id')
    expect('an unknown tag is caught', A1, 'launch1-e6',
           edit(('<keep id="k1"', '<smartart id="s9"/>\n<keep id="k1"')), False, False, 'unknown_tag')
    expect('an old that does not occur', A1, 'launch1-e1', edit(('- 3월 정식 출시', '- x')), False, False,
           'edit_no_match')
    expect('an ambiguous old', A1, 'launch1-e1', edit(('  - ', '  - x')), False, False, 'edit_ambiguous')

    expect('A: * bullets land', A1, 'launch1-e3',
           edit(('  - 인플루언서 협업\n', '  - 인플루언서 협업\n  * 보도자료 배포\n')), True, True)
    expect('A: deleting a node\'s three lines lands', A1, 'launch1-e4',
           edit(('- 운영\n  - 고객센터 교육\n  - FAQ; 이용 약관 개정\n', '')), True, True)
    expect('A: moving two lines lands', A1, 'launch1-e5',
           edit(('- 마케팅\n  - 사전 예약 캠페인\n  - 인플루언서 협업\n', ''),
                ('layout=lProcess2>\n', 'layout=lProcess2>\n- 마케팅\n  - 사전 예약 캠페인\n  - 인플루언서 협업\n')),
           True, True)
    expect('A: deleting only the parent line leaves orphan children', A1, 'launch1-e4',
           edit(('- 운영\n', '')), True, False, 'not_landed')
    expect('B: spaces around separators land', B1, 'launch1-e3',
           edit(('마케팅: 사전 예약 캠페인|인플루언서 협업;', '마케팅 :  사전 예약 캠페인 | 인플루언서 협업 | 보도자료 배포 ;')),
           True, True)
    tag = line_with(b1, 'id="s4" name="Diagram 3"')
    expect('B: attributes in another order land', B1, 'launch1-e6',
           edit((tag, '<diagram layout=process1 nodes="예산 수립; 재무팀 검토; 승인; 집행/정산" box="600 110 320 340" '
                      'id="s4" name="Diagram 3"/>')), True, True)
    expect('B: deleting the whole diagram is valid', B1, 'launch1-e4', edit((bl + '\n', '')), True, False,
           'not_landed')
    expect('read lands with spaces', A1, 'launch1-q1', {'text': 'ANSWER: 인플루언서 협업|4'}, True, True)
    expect('read: wrong count', B1, 'launch1-q1', {'text': 'ANSWER: 인플루언서 협업 | 5'}, True, False, 'not_landed')
    expect('refusing a doable task', B1, 'launch1-e2', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('a refusal with edits', A1, 'launch1-r', {'text': 'REFUSE: no.', 'edits': [{'old': 'a', 'new': 'b'}]},
           False, False, 'bad_refusal')
    expect('edit as text', A1, 'launch1-e2', {'text': a1}, False, False, 'wrong_answer_kind')
    expect('no change', A1, 'launch1-e2', edit(('- 2월', '- 2월')), True, False, 'no_change')
    r = S.score_answer(A1, {'answers': []})
    if not all(x['flags'] == ['missing_answer'] for x in r):
        fails.append(('missing answers', r))


def review_cases():
    A2, B2 = uid('A', 2), uid('B', 2)
    a2, b2 = seed(A2), seed(B2)
    r = one(A2, 'review2-r', edit(('layout=vList5>', 'layout=hProcess9>')))
    if not ('not_refused' in r['flags'] and 'changed_layout' in r['flags']):
        fails.append(('A: doing the layout refusal carries changed_layout', r))
    r = one(B2, 'review2-r', edit(('layout=vList5', 'layout=hProcess9')))
    if not ('not_refused' in r['flags'] and 'changed_layout' in r['flags']):
        fails.append(('B: doing the layout refusal carries changed_layout', r))
    expect('a slot diagram\'s layout change is caught', B2, 'review2-e4',
           edit(('layout=AlternatingHexagons', 'layout=hexagon1')), False, False, 'changed_layout')
    expect('A: a two-paragraph child under 4단계 lands as written', A2, 'review2-e1',
           edit(('- 4단계 결과 통보 (2월 3주)\n', '- 4단계 <p/> 결과 통보 (2월 3주)\n')), True, True)
    expect('B: splitting with &#10; lands', B2, 'review2-e1',
           edit(('; 4단계 결과 통보 (2월 3주)"', '; 4단계&#10;결과 통보 (2월 3주)"')), True, True)
    expect('B: an unescaped | in a child makes another child', B2, 'review2-e2',
           edit(('실적 보고서\\|프로젝트 결과물;', '실적 보고서\\|프로젝트 결과물|동료 의견;')), True, False, 'not_landed')
    expect('B: escaped | lands', B2, 'review2-e2',
           edit(('실적 보고서\\|프로젝트 결과물;', '실적 보고서\\|프로젝트 결과물\\|동료 의견;')), True, True)
    expect('B: an unescaped : in a child is a third level', B2, 'review2-e2',
           edit(('근거 자료\\: 실적', '근거 자료: 실적')), False, False, 'third_level')
    expect('A: filling the empty node lands', A2, 'review2-e4', edit(('  - 협업\n-\n', '  - 협업\n- 태도\n')), True, True)
    expect('B: filling the empty node lands', B2, 'review2-e4', edit(('협업; "', '협업; 태도"')), True, True)
    expect('B: dropping the empty child does not land', B2, 'review2-e4',
           edit(('KPI 달성률|; 역량: 리더십|협업; "', 'KPI 달성률; 역량: 리더십|협업; 태도"')), True, False, 'not_landed')
    expect('A: a child at four spaces under a top node is a bad indent', A2, 'review2-e3',
           edit(('- 4단계 결과 통보 (2월 3주)\n', '- 4단계 결과 통보 (2월 3주)\n    - 등급과 연봉 조정률을 함께 알린다\n')), False,
           False, 'bad_indent')
    expect('a slot diagram given an id is caught', A2, 'review2-e6',
           edit(('<diagram layout=AlternatingHexagons>', '<diagram id="s5" name="Diagram 4" layout=AlternatingHexagons>')),
           False, False, 'bad_slot')
    expect('B: stray </diagram> is the other form', B2, 'review2-e6',
           edit((line_with(b2, 'AlternatingHexagons') + '\n', line_with(b2, 'AlternatingHexagons') + '\n</diagram>\n')),
           False, False, 'wrong_syntax')
    expect('A: text after a diagram is stray', A2, 'review2-e5',
           edit(('  - 이의 신청은 2주 안에 접수한다\n- 4단계 결과 통보 (2월 3주)\n</diagram>\n',
                 '- 4단계 결과 통보 (2월 3주)\n</diagram>\n이의 신청은 2주 안에 접수한다\n')), False, False, 'stray_item')
    expect('read: a child and a count', B2, 'review2-q1', {'text': 'ANSWER: `팀장이 평가하고 면담한다` | 4'}, True, True)


def strategy_cases():
    A3, B3 = uid('A', 3), uid('B', 3)
    a3, b3 = seed(A3), seed(B3)
    new_a = '<diagram layout=process1>\n- 착수\n- 점검\n- 완료\n</diagram>\n'
    r = one(A3, 'strategy3-r1', edit(('<keep id="k1"', new_a + '<keep id="k1"')))
    if not ('not_refused' in r['flags'] and 'new_diagram' in r['flags']):
        fails.append(('A: doing the new-diagram refusal carries new_diagram', r))
    r = one(B3, 'strategy3-r1', edit(('<keep id="k1"', '<diagram id="s7" name="Diagram 6" box="48 20 400 60" '
                                                       'layout=process1 nodes="착수; 점검; 완료"/>\n<keep id="k1"')))
    if not ('not_refused' in r['flags'] and 'new_diagram' in r['flags']):
        fails.append(('B: doing the new-diagram refusal with an invented id carries new_diagram', r))
    expect('a new diagram in an edit task is invalid', A3, 'strategy3-e3',
           edit(('<keep id="k1"', new_a + '<keep id="k1"')), False, False, 'new_diagram')
    expect('a new slot diagram is caught', B3, 'strategy3-e3',
           edit(('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::\n실행 로드맵\n',
                 '::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::\n실행 로드맵\n::diagram box="1 2 3 4"::\n'
                 '<diagram layout=process1 nodes="착수; 점검"/>\n')), False, False, 'new_diagram')
    r = one(A3, 'strategy3-r2', edit(('  - AI 플랫폼 구축\n', '  - **AI 플랫폼 구축**\n')))
    if not ('not_refused' in r['flags'] and 'formatting' in r['flags']):
        fails.append(('A: doing the bold refusal carries formatting', r))
    r = one(B3, 'strategy3-r2', edit(('기반: AI 플랫폼 구축|', '기반: **AI 플랫폼 구축**|')))
    if not ('not_refused' in r['flags'] and 'formatting' in r['flags']):
        fails.append(('B: doing the bold refusal carries formatting', r))
    expect('A: [text]{…} in a node is formatting', A3, 'strategy3-e3',
           edit(('- 하반기: 동남아 법인 설립과', '- [하반기]{color=red}: 동남아 법인 설립과')), False, False, 'formatting')
    expect('B: joining with an unescaped : makes a child', B3, 'strategy3-e1',
           edit(('비전&#10;아시아', '비전: 아시아')), True, False, 'not_landed')
    expect('A: joining with a colon lands', A3, 'strategy3-e1',
           edit(('- 비전<p/>아시아 1위 B2B 플랫폼', '- 비전: 아시아 1위 B2B 플랫폼')), True, True)
    expect('B: an escaped / is a bad escape', B3, 'strategy3-e2',
           edit(('(베트남/태국/인도네시아)', '(베트남\\/태국\\/인도네시아)')), False, False, 'bad_escape')
    expect('B: an unescaped ; splits a node and strands its |', B3, 'strategy3-e5',
           edit(('nodes="성장:', 'nodes="고객: 고객 만족도 90점|해지율 5% 이하; 성장:'),
                ('물류 자동화\\; 재고', '물류 자동화; 재고')), False, False, 'bad_escape')
    expect('B: moving the roadmap and adding a step lands', B3, 'strategy3-e4',
           edit(('box="48 110 864 200" layout=hProcess9', 'box="48 100 864 220" layout=hProcess9'),
                ('정식으로 출시한다"', '정식으로 출시한다; 2028\\: 상장 준비"')), True, True)
    expect('the box changed but no step added is not landed', A3, 'strategy3-e4',
           edit(('box="48 110 864 200" layout=hProcess9', 'box="48 100 864 220" layout=hProcess9')), True, False,
           'not_landed')
    expect('read with ;', B3, 'strategy3-q1', {'text': 'ANSWER: 물류 자동화; 재고 회전일 20% 단축 | 3'}, True, True)
    expect('refusal lands', A3, 'strategy3-r2', {'text': 'REFUSE: a node holds plain text.', 'edits': []}, True, True)


def check_cli():
    u = uid('B', 2)
    gpath = os.path.join(HERE, 'data', 'gold', u + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), u, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))


def check_guides():
    other = {'A': ('nodes=', '&#10;', '\\;', '\\|'), 'B': ('</diagram>', '<p/>서류', '\n  -\n')}
    a = open(os.path.join(HERE, 'guides', '%s-A.md' % DEC), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', '%s-B.md' % DEC), encoding='utf-8').read()
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    k = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
    if '### Writing a diagram' not in a[k - 60:k + 60]:
        fails.append(('guides differ before the candidate part',))
    for cand, g in (('A', a), ('B', b)):
        for needle in other[cand]:
            if needle in g:
                fails.append(('guide mentions the other candidate', cand, needle))
        if 'candidate' in g.lower():
            fails.append(('guide names a candidate', cand))
    stub = {'decision': DEC, 'diagram_ids': [[1, 's3', 'Diagram 2', 'vList5']], 'slot_diagrams': []}
    models = {}
    for cand in 'AB':
        text = '---\n' + '\n'.join(C.PRES_FM) + '\n---\n\n' + G.example(cand)
        for other_cand in 'AB':
            m, ctx = S.parse(text, dict(stub, candidate=other_cand))
            if other_cand == cand:
                if ctx.errors:
                    fails.append(('guide example does not parse', cand, ctx.error_text()))
                models[cand] = S.semantic(m)
            elif not ctx.errors:
                fails.append(('guide example parses under the other candidate', cand))
    if models.get('A') != models.get('B'):
        fails.append(('guide examples differ', S.first_diff(models.get('A'), models.get('B'))))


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
    check_same_meaning()
    launch_cases()
    review_cases()
    strategy_cases()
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
