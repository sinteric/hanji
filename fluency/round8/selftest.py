#!/usr/bin/env python3
"""Round 8 self-test: gold answers land, broken answers are caught, alternative correct answers pass.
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


def edit(old, new):
    return {'edits': [{'old': old, 'new': new}]}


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

    A1, B1 = 'r8-pictures-A-1', 'r8-pictures-B-1'
    A2, B2 = 'r8-pictures-A-2', 'r8-pictures-B-2'
    A3, B3 = 'r8-pictures-A-3', 'r8-pictures-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    # ---- the other candidate's form, and forms neither has
    ln = line_with(a1, 'image3.png')
    expect('A rejects a Markdown image', A1, 'report1-e3',
           edit(ln, '![C:\\Users\\영업기획\\Pictures\\지역별매출.png](media/image3.png){width=240pt height=144pt}'),
           False, False, 'wrong_syntax')
    ln = line_with(b1, 'image3.png')
    expect('B rejects a picture tag', B1, 'report1-e3',
           edit(ln, '<picture src="media/image3.png" width="240pt" height="144pt"/>'), False, False, 'unknown_tag')
    expect('B rejects a space before the braces', B1, 'report1-e3',
           edit(ln, ln.replace('){width=300pt height=180pt}', ') {width=240pt height=144pt}')),
           False, False, 'invented_attr')
    expect('B rejects size=', B1, 'report1-e3',
           edit(ln, ln.replace('{width=300pt height=180pt}', '{size="240 144"}')), False, False, 'invented_attr')
    expect('B rejects a title', B1, 'report1-e3',
           edit(ln, ln.replace('(media/image3.png)', '(media/image3.png "지역별 매출")')), False, False, 'bad_image')
    ln = line_with(a1, 'image3.png')
    expect('A rejects width alone', A1, 'report1-e3',
           edit(ln, ln.replace(' height="180pt"', '').replace('300pt', '240pt')), False, False, 'missing_attr')
    expect('A rejects a bare number', A1, 'report1-e3',
           edit(ln, ln.replace('"300pt"', '"240"').replace('"180pt"', '"144"')), False, False, 'bad_size')
    expect('A rejects an invented attribute', A1, 'report1-e3',
           edit(ln, ln.replace('width="300pt"', 'width="240pt" crop="0 0 50 0"').replace('180pt', '144pt')),
           False, False, 'invented_attr')
    expect('A rejects <img>', A1, 'report1-e3',
           edit(ln, '<img src="media/image3.png" width="240pt" height="144pt"/>'), False, False, 'unknown_tag')

    # ---- valid but wrong
    ln = line_with(a1, '지방은')
    expect('alt on the wrong icon', A1, 'report1-e4',
           edit(ln, ln.replace('height="9pt"/>', 'height="9pt" alt="증가"/>')), True, False, 'not_landed')
    expect('ambiguous old', A1, 'report1-e4',
           edit('<picture src="media/image2.png" width="9pt" height="9pt"/>',
                '<picture src="media/image2.png" width="9pt" height="9pt" alt="증가"/>'), False, False, 'edit_ambiguous')
    ln = line_with(b1, 'image3.png')
    expect('proportions not kept', B1, 'report1-e3',
           edit(ln, ln.replace('height=180pt', 'height=180pt').replace('width=300pt', 'width=240pt')),
           True, False, 'not_landed')
    expect('wrong refusal', A1, 'report1-e1',
           {'text': 'REFUSE: a new picture cannot be added.', 'edits': []}, True, False, 'wrong_refusal')
    ln = line_with(a1, 'image1.png')
    expect('not refused', A1, 'report1-r',
           edit(ln, ln.replace('/>', ' rotate="90"/>')), False, False)
    ln = line_with(b3, '경쟁사 A')
    expect('deleted the wrong check icon', B3, 'launch3-e5',
           edit(ln, '| 경쟁사 A | ![](media/image4.png){width=9pt height=9pt} |  |  |'), True, False, 'not_landed')
    ln = line_with(b2, '현장사진.png')
    expect('resize to 227', B2, 'press2-e3',
           edit(ln, ln.replace('width=255pt height=170pt', 'width=340pt height=227pt')), True, False, 'not_landed')

    # ---- alternatives that still land
    expect('resize to 226.67', B2, 'press2-e3',
           edit(ln, ln.replace('width=255pt height=170pt', 'width=340pt height=226.67pt')), True, True)
    ln = line_with(a2, '어업인 지원은 소득')
    expect('add with a space before the picture', A2, 'press2-e1',
           edit(ln, ln + ' <picture src="체크.png" width="12pt" height="12pt"/>'), True, True)
    ln = line_with(b2, '어업인 지원은 소득')
    expect('B add at line end', B2, 'press2-e1',
           edit(ln, ln + '![](체크.png){width=12pt height=12pt}'), True, True)
    expect('B add with quoted values', B2, 'press2-e1',
           edit(ln, ln + '![](체크.png){width="12pt" height="12pt"}'), True, True)
    ln = line_with(a1, '지방은')
    expect('delete leaving two spaces', A1, 'report1-e5',
           edit(ln, ln.replace('<picture src="media/image2.png" width="9pt" height="9pt"/>', '')), True, True)
    ln = line_with(b2, 'image2.bmp')
    expect('move, leaving its line empty', B2, 'press2-e2',
           {'edits': [{'old': '\n' + ln + '\n', 'new': '\n'},
                      {'old': '해양수산부(장관 황종우)는', 'new': ln + ' 해양수산부(장관 황종우)는'}]}, True, True)
    ln = line_with(a3, '모바일 편집 화면')
    expect('swap with two spaces', A3, 'launch3-e2',
           edit(ln, '<picture src="media/image3.png" width="150pt" height="300pt" alt="모바일 교정 화면"/>  '
                    '<picture src="media/image2.png" width="150pt" height="300pt" alt="모바일 편집 화면"/> {align=center}'),
           True, True)
    expect('read with units', A1, 'report1-q1', {'text': 'ANSWER: 300pt x 180pt | 지역별매출.png'}, True, True)
    expect('read wrong', A1, 'report1-q1', {'text': 'ANSWER: 240 x 144 | 지역별매출.png'}, True, False, 'not_landed')
    w = gold(B2)['answers'][1]['text']
    expect('write, alt line break as &#10;', B2, 'press2-w', {'text': w}, True, True)
    expect('write, alt line break lost', B2, 'press2-w', {'text': w.replace('&#10;', ' ')}, True, False,
           'brief_unmet')
    w = gold(A1)['answers'][1]['text']
    expect('write, own size given a size', A1, 'report1-w',
           {'text': w.replace('<picture src="별.png"/>', '<picture src="별.png" width="12pt" height="12pt"/>')},
           True, False, 'brief_unmet')

    # ---- CLI
    gpath = os.path.join(HERE, 'data', 'gold', A1 + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), A1, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))

    # ---- guides: same length, neither shows the other's form
    a = open(os.path.join(HERE, 'guides', 'pictures-A.md'), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', 'pictures-B.md'), encoding='utf-8').read()
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    if '![' in a or '<picture' in b:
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
