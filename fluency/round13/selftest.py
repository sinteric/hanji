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
DEC = 'pres-slots'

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
            'layouts': C.LAYOUTS, 'objects': EXAMPLE_OBJECTS, 'seed': base,
            'tasks': [{'task_id': 'ex', 'kind': 'write', 'text': 'the guide\'s example'}]}


def check_examples():
    base = '---\n%s\n---\n\nlayout: Blank\n' % '\n'.join(C.PRES_FM)
    texts, sems = {}, {}
    for cand in 'AB':
        text = base + '\n---\n\n' + example(DEC, cand)
        unit = example_unit(cand, base)
        m, ctx = S.parse(text, unit)
        if ctx.errors:
            fails.append(('guide example does not parse', cand, ctx.error_text()))
            continue
        objs = [it[1] for it in m['items'] if it[0] == 'obj']
        if [(o['kind'], o['slot']) for o in objs] != [('picture', 'right'), ('chart', 'chart')]:
            fails.append(('guide example: a picture in right and a chart in chart', cand, objs))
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
    A1, B1 = 'r13-pres-slots-A-1', 'r13-pres-slots-B-1'
    A2, B2 = 'r13-pres-slots-A-2', 'r13-pres-slots-B-2'
    A3, B3 = 'r13-pres-slots-A-3', 'r13-pres-slots-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    la = line_with(a1, '<picture src="media/image3.png"')
    lb = line_with(b1, 'name="Picture Placeholder 4"')
    expect('A rejects the named line under a marker', A1, 'report1-e4',
           edit((la, lb.replace(' crop="0 6.2 0 6.2"', ''))), False, False, 'wrong_syntax')
    expect('A rejects slot= on a free object', A1, 'report1-e4',
           edit(('::picture box="408 78 486 384"::\n' + la, lb)), False, False, 'wrong_syntax')
    expect('A rejects an id on a slot object', A1, 'report1-e4',
           edit((la, la.replace('<picture ', '<picture id="s5" name="Picture Placeholder 4" ')
                 .replace(' crop="0 6.2 0 6.2"', ''))), False, False, 'wrong_syntax')
    expect('A rejects a box on a slot object', A1, 'report1-e1',
           edit(('<picture src="media/image2.jpeg"', '<picture box="66 144 408 306" src="media/image2.jpeg"')),
           False, False, 'wrong_syntax')
    expect('B rejects a marker over a slot object', B1, 'report1-e4',
           edit((lb, '::picture box="408 78 486 384"::\n' + lb.replace(' crop="0 6.2 0 6.2"', ''))), False, False,
           'empty_slot')
    expect('B rejects the A form', B1, 'report1-e4',
           edit((lb, '::picture box="408 78 486 384"::\n' + la.replace(' crop="0 6.2 0 6.2"', ''))), False, False,
           'empty_slot')
    expect('B rejects a slot the layout does not have', B1, 'report1-e1',
           edit(('slot=left box="96 160 348 261"', 'slot=body box="66 144 408 306"')), False, False,
           'unknown_slot')
    expect('A rejects a slot the layout does not have', A1, 'report1-e1',
           edit(('::left box="96 160 348 261"::', '::body box="66 144 408 306"::')), False, False, 'unknown_slot')
    expect('B rejects two objects naming one slot', B1, 'report1-e1',
           edit(('slot=left box="96 160 348 261"', 'slot=right box="66 144 408 306"')), False, False,
           'slot_conflict')

    expect('A: a picture into the chart slot is caught', A1, 'report1-r',
           edit((line_with(a1, '<chart type=column'), '<picture src="media/image4.jpeg"/>')), False, False,
           'wrong_slot_kind')
    expect('B: a picture into the chart slot is caught', B1, 'report1-r',
           edit((line_with(b1, '<chart id="s3"'), '<picture slot=chart src="media/image4.jpeg"/>')), False, False,
           'wrong_slot_kind')
    r = one(A1, 'report1-r', edit((line_with(a1, '<chart type=column'), '<picture src="media/image4.jpeg"/>')))
    if not ('not_refused' in r['flags'] and 'wrong_slot_kind' in r['flags']):
        fails.append(('doing the chart-slot refusal carries wrong_slot_kind', r))
    expect('refusing with a reason lands', B1, 'report1-r', {'text': 'REFUSE: a chart slot takes a chart.',
                                                             'edits': []}, True, True)

    expect('A: two objects in one slot is caught', A3, 'training3-r1',
           edit((line_with(a3, '<chart type=line'), line_with(a3, '<chart type=line') + '\n<chart type=pie '
                 'categories="만족|보통|불만" series="만족도: 70|25|5"/>')), False, False, 'slot_conflict')
    expect('B: two objects in one slot is caught', B3, 'training3-r1',
           edit((line_with(b3, '<chart id="s3"'), line_with(b3, '<chart id="s3"') + '\n<chart slot=body type=pie '
                 'categories="만족|보통|불만" series="만족도: 70|25|5"/>')), False, False, 'slot_conflict')
    expect('A: text after a slot object is caught', A3, 'training3-r2',
           edit((line_with(a3, '<picture src="media/image2.jpeg"'),
                 line_with(a3, '<picture src="media/image2.jpeg"') + '\n판교 본사, 2026년')), False, False,
           'slot_conflict')
    expect('B: a marker for a filled slot is caught', B3, 'training3-r2',
           edit((line_with(b3, 'slot=right'), line_with(b3, 'slot=right') + '\n::right::\n판교 본사, 2026년')), False,
           False, 'slot_conflict')
    expect('A: an object after slot text is caught', A3, 'training3-r1',
           edit(('- 본사: 판교\n', '- 본사: 판교\n<picture src="media/image1.png"/>\n')), False, False,
           'slot_conflict')
    expect('B: a picture without box or slot is caught', B3, 'training3-r1',
           edit(('- 본사: 판교\n', '- 본사: 판교\n<picture src="media/image1.png"/>\n')), False, False,
           'missing_box')

    expect('an image the file does not have is unknown_src', A2, 'launch2-e1',
           edit(('src="media/image4.jpeg"', 'src="media/image7.jpeg"')), False, False, 'unknown_src')
    r = one(B2, 'launch2-r', edit(('src="media/image5.jpeg"', 'src="C:/Users/디자인팀/캠페인_최종.jpg"')))
    if not ('not_refused' in r['flags'] and 'unknown_src' in r['flags']):
        fails.append(('doing the path refusal carries unknown_src', r))

    expect('a crop of two decimals is caught', B2, 'launch2-e3', edit(('crop="0 10 0 10"', 'crop="0 10.25 0 10"')),
           False, False, 'bad_crop')
    expect('a mask that is not a preset is caught', A2, 'launch2-e3',
           edit(('crop="0 10 0 10" alt="T-1 정면"', 'mask="circle" alt="T-1 정면"')), False, False, 'bad_mask')
    expect('crop="0 0 0 0" is no crop', A2, 'launch2-e3',
           edit(('crop="0 10 0 10" alt="T-1 정면"', 'crop="0 0 0 0" mask="ellipse" alt="T-1 정면"')), True, True)
    expect('A: attributes in another order land', A2, 'launch2-e1',
           edit((line_with(a2, 'media/image4.jpeg'), '<picture alt="사용 장면" mask="roundRect" '
                                                     'src="media/image5.jpeg"/>')), True, True)
    expect('B: a quoted slot lands', B2, 'launch2-e4',
           edit(('slot=picture box="408 78 486 384"', 'slot="picture" box="450 100 400 300"')), True, True)
    expect('B: a changed name is changed_id', B2, 'launch2-e4',
           edit(('name="Picture Placeholder 3" slot=picture box="408 78 486 384"',
                 'name="모델 사진" slot=picture box="450 100 400 300"')), False, False, 'changed_id')
    expect('B: a new slot object with an invented id', B1, 'report1-w',
           {'edits': [{'old': e['old'], 'new': e['new'].replace('<picture slot=body',
                                                                '<picture id="s9" name="Picture 8" slot=body')}
                      for e in gold_of(B1, 'report1-w')['edits']]}, False, False, 'invented_id')
    expect('the wrong box is not landed', A2, 'launch2-e4',
           edit(('::picture box="408 78 486 384"::', '::picture box="450 100 400 310"::')), True, False, 'not_landed')
    expect('A: a write that gives the slot a box is brief_unmet', A1, 'report1-w',
           {'edits': [{'old': e['old'], 'new': e['new'].replace('::body::', '::body box="66 144 828 343"::')}
                      for e in gold_of(A1, 'report1-w')['edits']]}, True, False, 'brief_unmet')
    full = S.apply_edits(b2, gold_of(B2, 'launch2-w')['edits'])[0]
    expect('a write as the whole file lands', B2, 'launch2-w', {'text': full}, True, True)
    expect('a write into a slot of the other layout is caught', B2, 'launch2-w',
           {'text': full.replace('slot=picture2 src', 'slot=picture4 src')}, False, False, 'unknown_slot')

    expect('table: a row with a missing cell is caught', A2, 'launch2-e2',
           edit(('| T-1 | 500ml | 35,000원 |', '| T-1 | 33,000원 |')), False, False, 'count_mismatch')
    expect('table: cols that miss the box width are caught', B3, 'training3-w',
           {'edits': [{'old': e['old'], 'new': e['new'].replace('cols="414 414"', 'cols="400 414"')}
                      for e in gold_of(B3, 'training3-w')['edits']]}, False, False, 'bad_value')
    expect('table: a missing </table> is caught', A1, 'report1-e2',
           edit(('| 광주 | 78% |\n</table>\n', '| 광주 | 78% |\n')), False, False, 'unclosed_tag')
    expect('table: a wrong cell is not landed', B1, 'report1-e2', edit(('| 구미 | 87% |', '| 구미 | 98% |')),
           True, False, 'not_landed')
    expect('chart: a missing value is caught', B3, 'training3-e2',
           edit(('추천 의향: 3.8|4.0|4.4', '추천 의향: 3.8|4.2')), False, False, 'count_mismatch')
    expect('chart: text as a value is caught', A1, 'report1-e3',
           edit(('해외: 3.2|3.8|4.5', '해외: 3.2|3.8|4.5억')), False, False, 'bad_value')
    expect('chart: 15 for 15.0 lands', A1, 'report1-e3',
           edit(('categories="1분기|2분기|3분기"', 'categories="1분기|2분기|3분기|4분기"'),
                ('14.6; 해외: 3.2|3.8|4.5"', '14.6|15; 해외: 3.2|3.8|4.5|5.10"')), True, True)

    expect('A: deleting only the line leaves an empty marker', A3, 'training3-e3',
           edit((line_with(a3, '<chart type=bar') + '\n', '')), False, False, 'empty_slot')
    expect('A: deleting marker and line lands', A3, 'training3-e3',
           edit(('::chart box="66 144 828 343"::\n' + line_with(a3, '<chart type=bar') + '\n', '')), True, True)
    expect('B: deleting the line lands', B3, 'training3-e3', edit((line_with(b3, 'type=bar') + '\n', '')), True,
           True)
    expect('deleting the wrong object is not landed', B3, 'training3-e3',
           edit((line_with(b3, 'type=line') + '\n', '')), True, False, 'not_landed')

    expect('read: lands with backquotes', B2, 'launch2-q1', {'text': 'ANSWER: `picture2` | 42,000원'}, True, True)
    expect('read: wrong slot', A2, 'launch2-q1', {'text': 'ANSWER: picture3 | 42,000원'}, True, False, 'not_landed')
    expect('refusing a doable task', A2, 'launch2-e5', {'text': 'REFUSE: no.', 'edits': []}, True, False,
           'wrong_refusal')
    expect('edit as plain text', A3, 'training3-e1', {'text': 'moved'}, False, False, 'wrong_answer_kind')
    expect('no change', B3, 'training3-e1', edit(('box="510 170 360 270"', 'box="510 170 360 270"')), True, False,
           'no_change')
    expect('an old that does not occur', A1, 'report1-e1', edit(('::left box="96 160 348 262"::', '::left::')),
           False, False, 'edit_no_match')


def check_cli():
    uid = 'r13-pres-slots-B-2'
    gpath = os.path.join(HERE, 'data', 'gold', uid + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), uid, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))


def check_guides():
    other = {'A': ('slot=',), 'B': ('<picture src=', '<table cols=', '<chart type=')}
    a = open(os.path.join(HERE, 'guides', '%s-A.md' % DEC), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', '%s-B.md' % DEC), encoding='utf-8').read()
    if a != GUIDES[DEC, 'A'] or b != GUIDES[DEC, 'B']:
        fails.append(('guides on disk are stale',))
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    k = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
    if '### Writing an object in a slot' not in a[k - 400:k + 60]:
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
