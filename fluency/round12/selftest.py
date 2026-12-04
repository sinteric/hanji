#!/usr/bin/env python3
import hashlib
import json
import os
import subprocess
import sys

import score as S
from guides import EXAMPLE_IMAGES, GUIDES, example

HERE = os.path.dirname(os.path.abspath(__file__))
DEC = 'sheet-pictures'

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
            'seed': base, 'tasks': [{'task_id': 'ex', 'kind': 'write', 'text': 'the guide\'s example'}]}


def check_examples():
    base = ('---\ntype: spreadsheet\nformat: xlsx\nschema: 1\n---\n\n<sheet name="예시" range="A1">\n\n'
            '<format range="A1" bold/>\n\n</sheet>\n')
    anchor = '<format range="A1" bold/>\n'
    texts, sems = {}, {}
    for cand in 'AB':
        ex = example(DEC, cand)
        text = base.replace(anchor, anchor + '\n' + ex)
        unit = example_unit(cand, base)
        m, ctx = S.parse(text, unit)
        if ctx.errors:
            fails.append(('guide example does not parse', cand, ctx.error_text()))
            continue
        pics = [it[1] for it in m['items'] if it[0] == 'pic']
        if len(pics) != 2:
            fails.append(('guide example: two pictures', cand, len(pics)))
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
        g = {'ex': {'task_id': 'ex', 'edits': [{'old': anchor, 'new': want[want.index(anchor):-len('\n</sheet>\n')]
                                                                       + '\n'}]}}
        answer = {'answers': [{'task_id': 'ex', 'edits': [
            {'old': anchor, 'new': anchor + '\n' + example(DEC, cand)}]}]}
        r = S.score_unit(unit, g, answer)[0]
        if not (r['valid'] and r['landed'] and not r['flags']):
            fails.append(('guide example does not land', cand, r))
    a_pic = sems['A'][0]['items']
    alt = next(it[1]['alt'] for it in a_pic if it[0] == 'pic' and it[1]['alt'])
    if '"' not in alt or '[' not in alt:
        fails.append(('the example alt text holds both risks', alt))


def cases():
    A1, B1 = 'r12-sheet-pictures-A-1', 'r12-sheet-pictures-B-1'
    A2, B2 = 'r12-sheet-pictures-A-2', 'r12-sheet-pictures-B-2'
    A3, B3 = 'r12-sheet-pictures-A-3', 'r12-sheet-pictures-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    la = line_with(a1, 'name="그림 3"')
    lb = line_with(b1, 'name="그림 3"')
    expect('A rejects the image form', A1, 'sales1-e5', edit((la, lb.replace('image3', 'image2'))), False, False,
           'wrong_syntax')
    expect('B rejects the tag form', B1, 'sales1-e5', edit((lb, la.replace('image3', 'image2'))), False, False,
           'wrong_syntax')
    expect('A rejects a tag not closed by />', A1, 'sales1-e5',
           edit((la, la.replace('image3', 'image2').replace('/>', '>'))), False, False, 'wrong_syntax')
    expect('B rejects a space before the braces', B1, 'sales1-e5',
           edit((lb, lb.replace('image3', 'image2').replace('){', ') {'))), False, False, 'wrong_syntax')
    expect('B rejects an image without braces', B1, 'sales1-e5',
           edit((lb, '![제품 B-200 정면](media/image2.jpeg)')), False, False, 'wrong_syntax')

    expect('A: a raw quote in the alt text is a quote break', A1, 'sales1-e3',
           edit(('alt="제품 B-200 정면"', 'alt="제품 "B-200" 정면 [2026년형]"')), False, False, 'quote_break')
    expect('B: a raw ] in the alt text is a quote break', B1, 'sales1-e3',
           edit(('![제품 B-200 정면]', '![제품 "B-200" 정면 [2026년형]]')), False, False, 'quote_break')
    expect('B: a ) in the src is a quote break', B1, 'sales1-r',
           edit(('(media/image1.png)', '(C:/디자인팀/로고(최종).png)')), False, False, 'quote_break')
    expect('A: the alt with &quot; and brackets lands', A1, 'sales1-e3',
           edit(('alt="제품 B-200 정면"', 'alt="제품 &quot;B-200&quot; 정면 [2026년형]"')), True, True)
    expect('B: the alt with quotes and escaped brackets lands', B1, 'sales1-e3',
           edit(('![제품 B-200 정면]', '![제품 "B-200" 정면 \\[2026년형\\]]')), True, True)
    expect('B: an unescaped [ before an escaped ] lands', B1, 'sales1-e3',
           edit(('![제품 B-200 정면]', '![제품 "B-200" 정면 [2026년형\\]]')), True, True)
    expect('B: &quot; in the alt text is not a quote', B1, 'sales1-e3',
           edit(('![제품 B-200 정면]', '![제품 &quot;B-200&quot; 정면 \\[2026년형\\]]')), True, False, 'wrong_value')

    expect('a sheet name in the anchor is a bad anchor', A1, 'sales1-e1',
           edit(('anchor="F2:H8"', 'anchor="제품!F18:H24"')), False, False, 'bad_anchor')
    expect('a reversed anchor is a bad anchor', B1, 'sales1-e2',
           edit(('anchor=J2:L8', 'anchor=M12:J2')), False, False, 'bad_anchor')
    expect('one cell is a bad anchor', A1, 'sales1-e1', edit(('anchor="F2:H8"', 'anchor="F18"')), False, False,
           'bad_anchor')
    expect('$ signs in the anchor land', B1, 'sales1-e1', edit(('anchor=F2:H8', 'anchor=$F$18:$H$24')), True, True)
    expect('lower-case cells land', A1, 'sales1-e2', edit(('anchor="J2:L8"', 'anchor="j2:m12"')), True, True)
    expect('a quoted anchor under B lands', B1, 'sales1-e2', edit(('anchor=J2:L8', 'anchor="J2:M12"')), True, True)

    expect('an image the file does not have is unknown_src', A1, 'sales1-e5',
           edit(('src="media/image3.jpeg"', 'src="media/image7.jpeg"')), False, False, 'unknown_src')
    r = one(B3, 'staff3-r', edit(('![사옥 외관]', '![](https://hanbit.example.com/img/map.png){name=지도 '
                                                'anchor=M8:P14}\n\n![사옥 외관]')))
    if not ('not_refused' in r['flags'] and 'unknown_src' in r['flags']):
        fails.append(('doing the URL refusal carries unknown_src', r))
    expect('refusing with the reason lands', A3, 'staff3-r',
           {'text': 'REFUSE: the image is not in the file.', 'edits': []}, True, True)
    expect('placing a picture over the chart is not a refusal', A2, 'event2-r',
           edit(('<picture name="로고"', '<picture name="차트 로고" anchor="I2:J4" src="media/image6.gif"/>\n\n'
                                        '<picture name="로고"')), False, False, 'not_refused')

    expect('a crop of three numbers is caught', A2, 'event2-e1',
           edit(('anchor="A2:D18" src="media/image2.jpeg"', 'anchor="A2:D18" src="media/image2.jpeg" crop="0 10 5"')),
           False, False, 'bad_crop')
    expect('a crop with % signs is caught', B2, 'event2-e1',
           edit(('anchor=A2:D18}', 'anchor=A2:D18 crop="0% 10% 0% 5%"}')), False, False, 'bad_crop')
    expect('a crop of two decimals is caught', A3, 'staff3-e1',
           edit(('crop="10 0 0 8"', 'crop="12.25 0 0 8"')), False, False, 'bad_crop')
    expect('a crop over 100 is caught', B3, 'staff3-e1', edit(('crop="10 0 0 8"', 'crop="60 0 50 8"')), False, False,
           'bad_crop')
    expect('crop as 12.50 lands', A3, 'staff3-e1', edit(('crop="10 0 0 8"', 'crop="12.50 0 0 8.0"')), True, True)
    expect('crop="0 0 0 0" is no crop', B2, 'event2-e3', edit(('crop="8 0 8 4"', 'crop="0 0 0 0"')), True, True)
    expect('a mask that is not a preset is caught', A2, 'event2-e4',
           edit(('mask="ellipse"', 'mask="rounded-rectangle"')), False, False, 'bad_mask')
    expect('B: an unquoted value with a space is a stray attribute', B2, 'event2-e2',
           edit(('{name="그림 7"', '{name=행사 배너')), False, False, 'stray_attr')
    expect('B: src in the braces is a stray attribute', B2, 'event2-e5',
           edit(('anchor=F3:K16 crop="8 0 8 4"}', 'anchor=F3:K16 crop="8 0 8 4" src=media/image5.png}')), False,
           False, 'stray_attr')
    expect('A: an invented attribute is caught', A1, 'sales1-e2',
           edit(('anchor="J2:L8"', 'anchor="J2:M12" width="200pt"')), False, False, 'stray_attr')
    expect('B: a quoted value with no space lands', B2, 'event2-e4', edit(('mask=ellipse', 'mask="roundRect"')),
           True, True)
    expect('A: attributes in another order land', A2, 'event2-e4',
           edit((line_with(a2, '연사 사진'),
                 '<picture alt="기조연설 이서연 대표" mask="roundRect" src="media/image3.png" anchor="F2:H8" '
                 'name="연사 사진"/>')), True, True)
    expect('mask="rect" is no mask', A2, 'event2-e4', edit(('mask="ellipse"', 'mask="rect"')), True, False,
           'wrong_value')

    expect('a rename to another name is changed_name', A2, 'event2-e2',
           edit(('name="그림 7"', 'name="배너"')), True, False, 'changed_name')
    expect('renaming a picture the task does not touch is changed_name', B1, 'sales1-e1',
           edit(('anchor=F2:H8', 'anchor=F18:H24'), ('{name="그림 3"', '{name="제품 B"')), True, False, 'changed_name')
    w = gold_of(A1, 'sales1-w')
    wrong = [{'old': e['old'], 'new': e['new'].replace('그림 5', '그림 6')} for e in w['edits']]
    r = one(A1, 'sales1-w', {'edits': wrong})
    if not (r['valid'] and not r['landed'] and 'brief_unmet' in r['flags'] and 'invented_name' in r['flags']):
        fails.append(('a new picture named otherwise is invented_name', r))
    expect('moving the wrong picture is other_changed', B1, 'sales1-e1',
           edit(('anchor=F10:H16', 'anchor=F18:H24')), True, False, 'other_changed')
    expect('deleting the wrong picture is other_changed', A3, 'staff3-e4',
           edit((line_with(a3, 'name="그림 4"') + '\n\n', '')), True, False, 'other_changed')
    expect('the wrong anchor is a wrong value', A1, 'sales1-e1', edit(('anchor="F2:H8"', 'anchor="F18:H25"')), True,
           False, 'wrong_value')

    expect('a picture outside its sheet is caught', A3, 'staff3-w',
           edit(('| 6 | 재무 | 5 |\n</data>\n', '| 6 | 재무 | 5 |\n</data>\n\n<picture name="외관 확대" anchor="H2:K9" '
                                                 'src="media/image5.jpeg" crop="5 0 5 0"/>\n')),
           False, False, 'outside_sheet')
    expect('a new picture placed elsewhere in its sheet lands', B3, 'staff3-w',
           edit(('<sheet name="사무실" range="A1">\n',
                 '<sheet name="사무실" range="A1">\n\n![](media/image5.jpeg){name="외관 확대" anchor=H2:K9 '
                 'crop="5 0 5 0"}\n')), True, True)
    full = S.apply_edits(b3, gold_of(B3, 'staff3-w')['edits'])[0]
    expect('a write as the whole file lands', B3, 'staff3-w', {'text': full}, True, True)
    expect('a write that forgets the crop is brief_unmet', B3, 'staff3-w',
           {'text': full.replace(' crop="5 0 5 0"}', '}')}, True, False, 'brief_unmet')
    tail = '| 비고 | text | General |  |\n</table>\n'
    expect('the sheet-with-none write lands in another order', A2, 'event2-w',
           edit((tail, tail + '\n<picture name="행사 로고" anchor="F9:G12" src="media/image6.gif" alt="행사 로고"/>\n\n'
                 '<shape name="승인" anchor="F6:I7">승인: 기획팀</shape>\n\n'
                 '<shape name="메모" anchor="F2:I4">예산은 이사회 승인 전입니다.</shape>\n')), True, True)

    expect('read: quotes and spacing are ignored', A3, 'staff3-q1',
           {'text': 'ANSWER: 그림 4 | 최우진 팀장, &quot;2026 사보&quot; 사진'}, True, True)
    expect('read: wrong picture', B1, 'sales1-q1', {'text': 'ANSWER: 그림 2 | media/image2.jpeg'}, True, False,
           'not_landed')
    expect('read: lands with backquotes', B2, 'event2-q1', {'text': 'ANSWER: 기조연설 이서연 대표 | `media/image3.png`'},
           True, True)
    expect('refusing a doable task', A2, 'event2-e3', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('edit as plain text', A3, 'staff3-e1', {'text': 'crop changed'}, False, False, 'wrong_answer_kind')
    expect('no change', B3, 'staff3-e1', edit(('crop="10 0 0 8"', 'crop="10 0 0 8"')), True, False, 'no_change')
    expect('an old that does not occur', A1, 'sales1-e1', edit(('anchor="F2:H9"', 'anchor="F18:H24"')), False, False,
           'edit_no_match')


def check_cli():
    uid = 'r12-sheet-pictures-B-2'
    gpath = os.path.join(HERE, 'data', 'gold', uid + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), uid, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))


def check_guides():
    other = {'A': ('![', '\\[', '{name='), 'B': ('<picture', '&quot;', 'alt="')}
    a = open(os.path.join(HERE, 'guides', '%s-A.md' % DEC), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', '%s-B.md' % DEC), encoding='utf-8').read()
    if a != GUIDES[DEC, 'A'] or b != GUIDES[DEC, 'B']:
        fails.append(('guides on disk are stale',))
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    k = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
    if '### Writing a picture' not in a[k - 60:k + 60]:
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
