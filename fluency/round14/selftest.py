#!/usr/bin/env python3
import hashlib
import json
import os
import subprocess
import sys

import content as C
import score as S
from guides import EXAMPLE_IMAGES, EXAMPLE_OBJECTS, GUIDES, example

HERE = os.path.dirname(os.path.abspath(__file__))
DEC = 'pres-fields'

fails = []


def gold(uid):
    with open(os.path.join(HERE, 'data', 'gold', uid + '.json'), encoding='utf-8') as f:
        return json.load(f)


def gold_of(uid, tid):
    return next(a for a in gold(uid)['answers'] if a['task_id'] == tid)


def seed(uid):
    with open(os.path.join(HERE, 'seeds', uid + '.txt'), encoding='utf-8') as f:
        return f.read()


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


def gold_replaced(uid, tid, old, new):
    return {'edits': [{'old': e['old'], 'new': e['new'].replace(old, new)} for e in gold_of(uid, tid)['edits']]}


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
    return {'unit_id': 'example-%s' % cand, 'decision': DEC, 'candidate': cand, 'images': EXAMPLE_IMAGES,
            'layouts': C.LAYOUTS, 'objects': EXAMPLE_OBJECTS, 'seed': base,
            'tasks': [{'task_id': 'ex', 'kind': 'write', 'text': 'the guide\'s example'}]}


def check_examples():
    base = '---\n%s\n---\n\nlayout: Blank\n::footer::\n사내 한정\n' % '\n'.join(C.PRES_FM)
    texts, sems = {}, {}
    for cand in 'AB':
        text = base + '\n---\n\n' + example(DEC, cand)
        unit = example_unit(cand, base)
        m, ctx = S.parse(text, unit)
        if ctx.errors:
            fails.append(('guide example does not parse', cand, ctx.error_text()))
            continue
        tokens = [t for l in m['items'] for t in C.TOKEN.findall(l)]
        if tokens != ['datetime4', 'datetime1', 'slidenum', 'slidenum']:
            fails.append(('guide example: a date mid-sentence, a date, a number and a page box', cand, tokens))
        if S.render(m, cand) != text:
            fails.append(('guide example is not in canonical form', cand))
        texts[cand] = text
        sems[cand] = (m, S.semantic(m))
    if len(sems) != 2:
        return
    if sems['A'][1] != sems['B'][1]:
        fails.append(('the two guide examples differ', S.first_diff(sems['A'][1], sems['B'][1])))
    for cand, other in (('A', 'B'), ('B', 'A')):
        unit = example_unit(cand, base)
        want = S.render(sems[other][0], cand)
        g = {'ex': {'task_id': 'ex', 'edits': [{'old': base, 'new': want}]}}
        answer = {'answers': [{'task_id': 'ex', 'edits': [{'old': base, 'new': texts[cand]}]}]}
        r = S.score_unit(unit, g, answer)[0]
        if not (r['valid'] and r['landed'] and not r['flags']):
            fails.append(('guide example does not land', cand, r))


def cases():
    A1, B1 = 'r14-pres-fields-A-1', 'r14-pres-fields-B-1'
    A2, B2 = 'r14-pres-fields-A-2', 'r14-pres-fields-B-2'
    A3, B3 = 'r14-pres-fields-A-3', 'r14-pres-fields-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    expect('A rejects the B slide number', A1, 'report1-e1', edit(('color=tx1::\n4\n', 'color=tx1::\n<slidenum/>\n')),
           False, False, 'wrong_syntax')
    expect('A rejects the B date', A1, 'report1-e3',
           edit(('<field type=datetime4/>', '<date type=datetime5/>')), False, False, 'wrong_syntax')
    expect('B rejects the A field', B1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<field type=slidenum/>\n')), False, False, 'wrong_syntax')
    expect('A: the A field lands', A1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<field type=slidenum/>\n')), True, True)
    expect('A: a quoted type with a space lands', A1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<field type="slidenum" />\n')), True, True)
    expect('B: the B field lands', B1, 'report1-e1', edit(('color=tx1::\n4\n', 'color=tx1::\n<slidenum/>\n')),
           True, True)
    expect('B: <slidenum> with a type is a stray attribute', B1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<slidenum type=slidenum/>\n')), False, False, 'stray_attr')
    expect('B: a date typed slidenum is bad_type', B1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<date type=slidenum/>\n')), False, False, 'bad_type')
    expect('A: a field with no type is missing_attr', A1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<field/>\n')), False, False, 'missing_attr')
    expect('B: a date with no type is missing_attr', B1, 'report1-e3',
           edit(('<date type=datetime4/>', '<date/>')), False, False, 'missing_attr')
    expect('A: an unclosed field is caught', A1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<field type=slidenum>\n')), False, False, 'unclosed_tag')
    expect('B: a paired slidenum is caught', B1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<slidenum></slidenum>\n')), False, False, 'unclosed_tag')
    expect('A: datetime14 is bad_type', A1, 'report1-e3',
           edit(('<field type=datetime4/>', '<field type=datetime14/>')), False, False, 'bad_type')
    expect('A: an unknown tag is caught', A1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n<page/>\n')), False, False, 'unknown_tag')
    expect('typed text where a field is asked is not landed', A1, 'report1-e1',
           edit(('color=tx1::\n4\n', 'color=tx1::\n5\n')), True, False, 'not_landed')
    expect('A: datetime1 where datetime5 is asked is not landed', A1, 'report1-e3',
           edit(('<field type=datetime4/>', '<field type=datetime1/>')), True, False, 'not_landed')
    expect('a field where a typed date is asked is not landed', B1, 'report1-e2',
           edit(('2026. 10. 15.', '<date type=datetime1/>')), True, False, 'not_landed')
    expect('the typed date edit lands', A1, 'report1-e2', edit(('2026. 10. 15.', '2026. 10. 20.')), True, True)

    expect('A: deleting only the tag leaves an empty marker', A1, 'report1-e4',
           edit(('- 해외 420억 원\n::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::\n사내 한정\n'
                 '::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::\n<field type=slidenum/>\n',
                 '- 해외 420억 원\n::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::\n사내 한정\n'
                 '::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::\n')), False, False, 'empty_slot')
    expect('B: deleting the marker and the tag lands', B1, 'report1-e4',
           edit(('- 해외 420억 원\n::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::\n사내 한정\n'
                 '::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::\n<slidenum/>\n',
                 '- 해외 420억 원\n::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::\n사내 한정\n')),
           True, True)
    expect('deleting the wrong slide number is not landed', A1, 'report1-e4',
           edit(('- 영업이익 162억 원\n::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::\n사내 한정\n'
                 '::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::\n<field type=slidenum/>\n',
                 '- 영업이익 162억 원\n::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::\n'
                 '사내 한정\n')), True, False, 'not_landed')

    expect('A: the mid-sentence field lands', A1, 'report1-e5',
           edit(('재무팀 · 내선 3120</shape>', '재무팀 · 내선 3120 · 페이지 <field type=slidenum/></shape>')), True, True)
    expect('B: the field without its space is not landed', B1, 'report1-e5',
           edit(('재무팀 · 내선 3120</shape>', '재무팀 · 내선 3120 · 페이지<slidenum/></shape>')), True, False,
           'not_landed')
    expect('B: the A form inside a text box is caught', B1, 'report1-e5',
           edit(('재무팀 · 내선 3120</shape>', '재무팀 · 내선 3120 · 페이지 <field type=slidenum/></shape>')), False,
           False, 'wrong_syntax')

    r = one(A1, 'report1-r', edit(('- 영업이익 162억 원\n', '- 영업이익 162억 원 <field type=slidecount/>\n')))
    if not ('not_refused' in r['flags'] and 'bad_type' in r['flags'] and r['error']):
        fails.append(('doing the slide-count refusal under A carries bad_type', r))
    r = one(B1, 'report1-r', edit(('- 영업이익 162억 원\n', '- 영업이익 162억 원 <slidecount/>\n')))
    if not ('not_refused' in r['flags'] and 'unknown_tag' in r['flags'] and r['error']):
        fails.append(('doing the slide-count refusal under B carries unknown_tag', r))
    expect('refusing with a reason lands', B1, 'report1-r', {'text': 'REFUSE: no such field.', 'edits': []}, True,
           True)
    r = one(A2, 'launch2-r', edit(('최종 승인: 12월 10일', '최종 승인: 12월 10일 <field type=datetime6/>')))
    if not (r['flags'] == ['not_refused'] and not r['error']):
        fails.append(('the year-only refusal done with datetime6 is a valid not_refused', r))
    r = one(B3, 'training3-r1', edit(('alt="회사 로고"', 'alt="회사 로고 <slidenum/>"')))
    if not ('not_refused' in r['flags'] and 'field_in_attr' in r['flags']):
        fails.append(('a field in alt text carries field_in_attr', r))
    r = one(A3, 'training3-r1', edit(('alt="회사 로고"', 'alt="회사 로고 <field type=slidenum/>"')))
    if not ('not_refused' in r['flags'] and 'field_in_attr' in r['flags']):
        fails.append(('a field in alt text carries field_in_attr (A)', r))
    r = one(A3, 'training3-r2', edit(('내선 2041</shape>', '내선 2041 <field type=filename/></shape>')))
    if not ('not_refused' in r['flags'] and 'bad_type' in r['flags']):
        fails.append(('doing the file-name refusal carries bad_type', r))

    expect('read lands', A1, 'report1-q1', {'text': 'ANSWER: `number` | datetime4'}, True, True)
    expect('read: the wrong type is not landed', B1, 'report1-q1', {'text': 'ANSWER: number | datetime1'}, True,
           False, 'not_landed')
    expect('read: a typed page number counted as a field is not landed', A2, 'launch2-q1',
           {'text': 'ANSWER: 출시 일정, 가격 정책, 경쟁사 비교'}, True, False, 'not_landed')
    expect('read: the list lands without spaces', B2, 'launch2-q1', {'text': 'ANSWER: 출시 일정,경쟁사 비교'}, True,
           True)

    full = S.apply_edits(b2, gold_of(B2, 'launch2-w')['edits'])[0]
    expect('a write as the whole file lands', B2, 'launch2-w', {'text': full}, True, True)
    expect('a new shape with an invented id is caught', B2, 'launch2-w',
           {'text': full.replace('<shape box="780 500 150 29">', '<shape id="s9" name="TextBox 8" '
                                                                  'box="780 500 150 29">')}, False, False,
           'invented_id')
    expect('a new shape without a box is caught', A2, 'launch2-w',
           gold_replaced(A2, 'launch2-w', '<shape box="780 500 150 29">', '<shape>'), False, False, 'missing_box')
    expect('a write with the field as text is brief_unmet', A2, 'launch2-w',
           gold_replaced(A2, 'launch2-w', '<field type=slidenum/>', '6'), True, False, 'brief_unmet')
    expect('a write with boxes on markers is brief_unmet', A1, 'report1-w',
           gold_replaced(A1, 'report1-w', '::date::', '::date box="66 500 216 29"::'), True, False, 'brief_unmet')
    expect('a write with an unknown slot is caught', B3, 'training3-w',
           gold_replaced(B3, 'training3-w', '::number::', '::slidenumber::'), False, False, 'unknown_slot')
    expect('a write with the number slot twice is caught', A3, 'training3-w',
           gold_replaced(A3, 'training3-w', '::footer::\n인재개발팀', '::number::\n인재개발팀'), False, False,
           'duplicate_slot')
    expect('text outside a slot is caught', B2, 'launch2-e1',
           edit(('최종 승인: 12월 10일</shape>', '최종 승인: 12월 10일</shape>\n페이지 <slidenum/> / 12')), False, False,
           'stray_text')
    expect('a field after an object, outside a slot, is stray_text', A2, 'launch2-e3',
           edit(('정식 출시: 2027년 1월 5일</shape>\n', '정식 출시: 2027년 1월 5일</shape>\n<field type=datetime4/>\n')),
           False, False, 'stray_text')
    expect('B: the date slot lands', B2, 'launch2-e3',
           edit(('출시 일정\n<shape', '출시 일정\n::date::\n<date type=datetime4/>\n<shape')), True, True)
    expect('a changed shape name is changed_id', A2, 'launch2-e4',
           edit(('name="TextBox 3" box="780 500 150 29" font="맑은 고딕" size=12pt color=tx1>페이지 <field',
                 'name="페이지" box="66 500 150 29" font="맑은 고딕" size=12pt color=tx1>페이지 <field')), False, False,
           'changed_id')
    expect('the notes field lands', B2, 'launch2-e5',
           edit(('자료 기준일: 2026. 11. 30.', '자료 기준일: 2026. 11. 30.\n작성일: <date type=datetime1/>')), True, True)
    expect('the notes field with the wrong type is not landed', A2, 'launch2-e5',
           edit(('자료 기준일: 2026. 11. 30.', '자료 기준일: 2026. 11. 30.\n작성일: <field type=datetime/>')), True,
           False, 'not_landed')

    expect('A: moving the date within the item lands', A3, 'training3-e2',
           edit(('- 이 자료는 <field type=datetime4/> 기준입니다.', '- <field type=datetime4/> 기준 자료입니다.')), True,
           True)
    expect('B: moving with another type is not landed', B3, 'training3-e2',
           edit(('- 이 자료는 <date type=datetime4/> 기준입니다.', '- <date type=datetime1/> 기준 자료입니다.')), True,
           False, 'not_landed')
    expect('deleting the date slot lands', B3, 'training3-e3',
           edit(('인재개발팀\n::date box="66 500 216 29" font="맑은 고딕" size=12pt color=tx1::\n<date type=datetime4/>\n',
                 '인재개발팀\n')), True, True)
    expect('refusing a doable task', A3, 'training3-e4', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('edit as plain text', A3, 'training3-e1', {'text': 'changed'}, False, False, 'wrong_answer_kind')
    expect('no change', B3, 'training3-e1', edit(('<date type=datetime4/> 기준', '<date type=datetime4/> 기준')), True,
           False, 'no_change')
    expect('an old that does not occur', A3, 'training3-e1', edit(('<field type=datetime4/>  기준', 'x')), False,
           False, 'edit_no_match')
    expect('an old that occurs twice', A3, 'training3-e1', edit(('<field type=datetime4/>', 'x')), False, False,
           'edit_ambiguous')


def check_cli():
    uid = 'r14-pres-fields-B-2'
    gpath = os.path.join(HERE, 'data', 'gold', uid + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), uid, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))


def check_guides():
    other = {'A': ('<slidenum', '<date '), 'B': ('<field',)}
    a = open(os.path.join(HERE, 'guides', '%s-A.md' % DEC), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', '%s-B.md' % DEC), encoding='utf-8').read()
    if a != GUIDES[DEC, 'A'] or b != GUIDES[DEC, 'B']:
        fails.append(('guides on disk are stale',))
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    k = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
    if '### Writing a field' not in a[k - 400:k + 60]:
        fails.append(('guides differ before the candidate part', a[k - 60:k + 60]))
    for cand, g in (('A', a), ('B', b)):
        for needle in other[cand]:
            if needle in g:
                fails.append(('guide mentions the other candidate', cand, needle))
        if 'candidate' in g.lower():
            fails.append(('guide names a candidate', cand))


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
