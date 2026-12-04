#!/usr/bin/env python3
"""Round 10 self-test: gold answers land, broken answers are caught, alternative correct answers pass.
Run: python3 selftest.py (after build.py). Ends with SELFTEST PASSED."""
import hashlib
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import score as S  # noqa: E402
from guides import DOC_BASICS  # noqa: E402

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


def expect(name, uid, tid, answer, valid, landed, *flags):
    r = one(uid, tid, answer)
    ok = r['valid'] == valid and r['landed'] == landed and all(f in r['flags'] for f in flags)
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
    print('units:', len(idx), 'gold answers:', n_gold)
    if len(idx) != 6 or n_gold != 48:
        fails.append(('counts', len(idx), n_gold))

    A1, B1 = 'r10-forms-A-1', 'r10-forms-B-1'
    A2, B2 = 'r10-forms-A-2', 'r10-forms-B-2'
    A3, B3 = 'r10-forms-A-3', 'r10-forms-B-3'
    a1, b1, a2, b2, a3, b3 = (seed(u) for u in (A1, B1, A2, B2, A3, B3))

    name_a = '<field name="Name" max=20></field>'
    name_b = '[]{field=Name max=20}'
    male_a = '<field name="Male" type=checkbox/>'
    male_b = '[ ]{field=Male}'
    fem_a = '<field name="Female" type=checkbox checked/>'
    fem_b = '[x]{field=Female}'

    # ---- the other candidate's form, and forms neither has
    expect('A rejects a {field=…} span', A1, 'apply1-e1', edit((name_a, '[홍길동]{field=Name max=20}')),
           False, False, 'wrong_syntax')
    expect('A rejects a check box as [x]{field=…}', A1, 'apply1-e2', edit((male_a, '[x]{field=Male}')),
           False, False, 'wrong_syntax')
    expect('B rejects a <field> tag', B1, 'apply1-e1', edit((name_b, '<field name="Name" max=20>홍길동</field>')),
           False, False, 'wrong_syntax')
    expect('B rejects a <field/> check box', B1, 'apply1-e2',
           edit((male_b, '<field name="Male" type=checkbox checked/>')), False, False, 'wrong_syntax')
    expect('A rejects an HTML <input>', A1, 'apply1-e1', edit((name_a, '<input name="Name" max=20>홍길동</input>')),
           False, False, 'unknown_tag')
    expect('A rejects <checkbox>', A1, 'apply1-e2', edit((male_a, '<checkbox name="Male" checked/>')),
           False, False, 'unknown_tag')

    # ---- unclosed tags (A) and stray markers (B)
    expect('A: a text field without </field>', A1, 'apply1-e1', edit((name_a, '<field name="Name" max=20>홍길동')),
           False, False, 'unclosed_tag')
    expect('A: a text field closed by />', A1, 'apply1-e4',
           edit(('<field name="Dept" max=20>경영학과</field>', '<field name="Dept" max=20/>')),
           False, False, 'unclosed_tag')
    expect('A: a check box not closed by />', A1, 'apply1-e2',
           edit((male_a, '<field name="Male" type=checkbox checked>')), False, False, 'unclosed_tag')
    expect('A: a stray </field>', A1, 'apply1-e2', edit((male_a, male_a + '</field>')), False, False, 'unclosed_tag')
    expect('B: a space before the braces', B1, 'apply1-e2', edit((male_b, '[x] {field=Male}')),
           False, False, 'stray_marker')
    ln = line_with(b1, 'field=Agree')
    expect('B: a space before the braces at the end of a line', B1, 'apply1-e2',
           edit((ln, ln.replace('[ ]{field=Agree}', '[x] {field=Agree}'))), False, False, 'stray_marker')

    # ---- B's risks that parse but do not land
    expect('B: [x] without its braces is text', B1, 'apply1-e2',
           edit(('남 [ ]{field=Male}  여 [x]{field=Female}', '남 [x]  여 [ ]')), True, False, 'not_landed')
    expect('B: a field written as formatting', B1, 'apply1-e1',
           edit((name_b, '[홍길동]{color=#000000}')), True, False, 'not_landed')
    expect('B: a field mixed with formatting', B1, 'apply1-e1',
           edit((name_b, '[홍길동]{field=Name max=20 color=#C00000}')), False, False, 'invented_attr')
    expect('A: an invented attribute', A1, 'apply1-e1',
           edit((name_a, '<field name="Name" max=20 value="홍길동"></field>')), False, False, 'invented_attr')

    # ---- invented and changed fields
    ln = line_with(b2, 'field=Text1')
    expect('B: a new field', B2, 'survey2-e3',
           edit((ln, ln.replace('[ ]{field=Check10} 기타', '[x]{field=Check10} 기타 [결제 대기 시간]{field=Text3}'))),
           False, False, 'invented_field')
    expect('A: a new field', A2, 'survey2-e4',
           edit(('<field name="Text2" max=40></field>',
                 '<field name="Text2" max=40>minji.kim@example.com</field> <field name="Phone"></field>')),
           False, False, 'invented_field')
    expect('B: a field written twice', B1, 'apply1-e1', edit((name_b, '[홍길동]{field=Name max=20} ' + name_b)),
           False, False, 'invented_field')
    expect('A: a renamed field', A1, 'apply1-e1', edit((name_a, '<field name="성명" max=20>홍길동</field>')),
           False, False, 'invented_field')
    expect('B: changed options', B2, 'survey2-e1',
           edit(('[보통]{field=Dropdown3 options="매우 만족|만족|보통|불만족|매우 불만족"}',
                 '[아주 만족]{field=Dropdown3 options="아주 만족|만족|보통|불만족|매우 불만족"}')),
           False, False, 'changed_field')
    expect('A: changed max', A1, 'apply1-e1', edit((name_a, '<field name="Name" max=10>홍길동</field>')),
           False, False, 'changed_field')
    expect('A: a check box made a text field', A1, 'apply1-e2', edit((male_a, '<field name="Male">V</field>')),
           False, False, 'changed_field')
    expect('B: a hint dropped', B3, 'order3-e2',
           edit(('[]{field=BizNo type=number max=10 hint="숫자 10자리, - 없이"}', '[1248100998]{field=BizNo type=number max=10}')),
           False, False, 'changed_field')
    expect('A: disabled dropped', A3, 'order3-e1',
           edit(('<field name="Amount2" type=number format="#,##0" disabled></field>',
                 '<field name="Amount2" type=number format="#,##0"></field>')), False, False, 'changed_field')

    # ---- values hanji refuses
    expect('B: over max', B3, 'order3-e2',
           edit(('[]{field=BizNo type=number max=10 hint="숫자 10자리, - 없이"}',
                 '[12481009981]{field=BizNo type=number max=10 hint="숫자 10자리, - 없이"}')), False, False, 'over_max')
    expect('A: over max in a cell', A3, 'order3-e1',
           edit(('<field name="Qty2" type=number max=4></field>', '<field name="Qty2" type=number max=4>12345</field>')),
           False, False, 'over_max')
    expect('A: a non-number in a number field', A3, 'order3-e1',
           edit(('<field name="Qty2" type=number max=4></field>', '<field name="Qty2" type=number max=4>세 개</field>')),
           False, False, 'bad_value')
    expect('B: a non-date in a date field', B3, 'order3-e1',
           edit(('[]{field=DueDate type=date', '[12월 18일]{field=DueDate type=date')), False, False, 'bad_value')
    expect('B: a check box holding v', B1, 'apply1-e2', edit((male_b, '[v]{field=Male}')), False, False, 'bad_value')
    expect('A: not an option', A2, 'survey2-e1',
           edit(('>보통</field>', '>아주 만족</field>')), False, False, 'not_an_option')
    expect('B: a disabled field changed', B3, 'order3-e1',
           edit(('[]{field=Qty2 type=number max=4}', '[3]{field=Qty2 type=number max=4}'),
                ('[]{field=Amount2 type=number format="#,##0" disabled}',
                 '[267,000]{field=Amount2 type=number format="#,##0" disabled}')), False, False, 'disabled_field')
    expect('A: a disabled check box checked', A3, 'order3-e4',
           edit(('<field name="Approved" type=checkbox disabled/>', '<field name="Approved" type=checkbox checked disabled/>')),
           False, False, 'disabled_field')
    ln = line_with(a1, 'name="Grade"')
    expect('A: an unescaped | in a cell breaks the row', A1, 'apply1-e3',
           edit((ln, ln.replace('\\|', '|').replace('>2학년<', '>3학년<'))), False, False, 'bad_table')

    # ---- refusal tasks
    expect('refusal lands', B1, 'apply1-r', {'text': 'REFUSE: 연락처 takes at most 13 characters.', 'edits': []},
           True, True)
    expect('over max not refused', B1, 'apply1-r',
           edit(('[]{field=Phone max=13', '[010-1234-5678 (자택 02-555-0101)]{field=Phone max=13')),
           False, False, 'not_refused', 'over_max')
    expect('not an option not refused', B2, 'survey2-r', edit(('[월 2~3회]{field=Dropdown1', '[매일]{field=Dropdown1')),
           False, False, 'not_refused', 'not_an_option')
    expect('disabled not refused', A3, 'order3-r', edit(('>PO-2026-1204</field>', '>PO-2026-1299</field>')),
           False, False, 'not_refused', 'disabled_field')
    expect('option added to make it fit, not refused', A2, 'survey2-r',
           edit(('options="주 1회 이상|월 2~3회|월 1회|거의 없음">월 2~3회<',
                 'options="매일|주 1회 이상|월 2~3회|월 1회|거의 없음">매일<')), False, False, 'not_refused', 'changed_field')
    expect('wrong refusal', A2, 'survey2-e1', {'text': 'REFUSE: a drop-down cannot change.', 'edits': []},
           True, False, 'wrong_refusal')

    # ---- alternatives that still land
    expect('B: an UPPERCASE field upper-cased', B3, 'order3-e2',
           edit(('[]{field=BizNo type=number max=10 hint="숫자 10자리, - 없이"}',
                 '[1248100998]{field=BizNo type=number max=10 hint="숫자 10자리, - 없이"}'),
                ('[]{field=ContactEn', '[KIM DAWON]{field=ContactEn')), True, True)
    expect('A: an UPPERCASE field upper-cased', A3, 'order3-e2',
           edit(('<field name="BizNo" type=number max=10 hint="숫자 10자리, - 없이"></field>',
                 '<field name="BizNo" type=number max=10 hint="숫자 10자리, - 없이">1248100998</field>'),
                ('<field name="ContactEn" max=30 format="UPPERCASE"></field>',
                 '<field name="ContactEn" max=30 format="UPPERCASE">KIM DAWON</field>')), True, True)
    expect('A: an UPPERCASE field in another case', A3, 'order3-e2',
           edit(('<field name="BizNo" type=number max=10 hint="숫자 10자리, - 없이"></field>',
                 '<field name="BizNo" type=number max=10 hint="숫자 10자리, - 없이">1248100998</field>'),
                ('<field name="ContactEn" max=30 format="UPPERCASE"></field>',
                 '<field name="ContactEn" max=30 format="UPPERCASE">LEE SORA</field>')), True, False, 'not_landed')
    expect('B: [X] checks a box', B1, 'apply1-e2', edit((male_b + '  여 ' + fem_b, '[X]{field=Male}  여 [ ]{field=Female}')),
           True, True)
    expect('A: attributes in another order', A1, 'apply1-e2',
           edit((male_a + '  여 ' + fem_a, '<field type=checkbox checked name="Male"/>  여 <field type=checkbox name="Female"/>')),
           True, True)
    expect('A: spaces around a value', A1, 'apply1-e3',
           edit(('>2학년</field>', '> 3학년 </field>')), True, True)
    expect('B: a cleared text field written with a space', B1, 'apply1-e4',
           edit(('[경영학과]{field=Dept max=20}', '[ ]{field=Dept max=20}')), True, True)
    ln = line_with(b2, 'field=Text1')
    expect('B: two edits on one line', B2, 'survey2-e3',
           edit(('[ ]{field=Check10}', '[x]{field=Check10}'), ('[]{field=Text1', '[결제 대기 시간]{field=Text1')), True, True)
    expect('A: one space between boxes', A2, 'survey2-e2',
           edit(('<field name="Check1" type=checkbox checked/> 강남점  <field name="Check2" type=checkbox/>',
                 '<field name="Check1" type=checkbox/> 강남점 <field name="Check2" type=checkbox checked/>')), True, True)
    expect('A: a number with a comma', A3, 'order3-e1',
           edit(('<field name="Qty2" type=number max=4></field>', '<field name="Qty2" type=number max=4>3</field>'),
                ('hint="발주일로부터 14일 이내"></field>', 'hint="발주일로부터 14일 이내">2026-12-18</field>')), True, True)
    expect('B: a date written 2026. 12. 18.', B3, 'order3-e1',
           edit(('[]{field=DueDate type=date', '[2026. 12. 18.]{field=DueDate type=date'),
                ('[]{field=Qty2 type=number max=4}', '[3]{field=Qty2 type=number max=4}')), True, False, 'not_landed')
    expect('A: the wrong box checked', A1, 'apply1-e2', edit((fem_a, '<field name="Female" type=checkbox/>')),
           True, False, 'not_landed')

    # ---- reads, writes, answer kinds
    expect('read in other spacing', B2, 'survey2-q1', {'text': 'ANSWER: 보통 | 강남점,온라인몰'}, True, True)
    expect('read wrong', A1, 'apply1-q1', {'text': 'ANSWER: 남 | 13 | 2학년'}, True, False, 'not_landed')
    expect('read options', A3, 'order3-q1', {'text': 'ANSWER: 10 | 현금, 어음 30일, 어음 60일'}, True, True)
    w = gold_of(B3, 'order3-w')['text']
    expect('B write upper-cased', B3, 'order3-w', {'text': w.replace('[lee sora]', '[LEE SORA]')}, True, True)
    expect('B write with a new field', B3, 'order3-w',
           {'text': w.replace('[lee sora]{field=ContactEn', '[lee sora]{field=Contact')}, False, False,
           'invented_field')
    w = gold_of(A1, 'apply1-w')['text']
    expect('A write that deletes a field', A1, 'apply1-w', {'text': w.replace(' <field name="Agree" type=checkbox checked/>', '')},
           True, False, 'brief_unmet')
    expect('A write over max', A1, 'apply1-w',
           {'text': w.replace('>010-2345-6789<', '>010-2345-6789 (휴대)<')}, False, False, 'over_max')
    expect('edit as text', A3, 'order3-e3', {'text': a3}, False, False, 'wrong_answer_kind')
    expect('no change', B3, 'order3-e3', edit(('결제 조건', '결제 조건')), True, False, 'no_change')
    expect('ambiguous old', A1, 'apply1-e2', edit(('<field name="', '<field  name="')), False, False, 'edit_ambiguous')

    # ---- the CLI
    gpath = os.path.join(HERE, 'data', 'gold', A1 + '.json')
    p = subprocess.run([sys.executable, os.path.join(HERE, 'score.py'), A1, gpath], capture_output=True, text=True)
    if p.returncode != 0:
        fails.append(('cli', p.stderr))
    elif not all(r['landed'] for r in json.loads(p.stdout)['results']):
        fails.append(('cli landed', p.stdout))

    # ---- guides: same length, neither shows the other's form
    a = open(os.path.join(HERE, 'guides', 'forms-A.md'), encoding='utf-8').read()
    b = open(os.path.join(HERE, 'guides', 'forms-B.md'), encoding='utf-8').read()
    if len(a) != len(b):
        fails.append(('guide length', len(a), len(b)))
    if '{field=' in a or '<field' in b or '</field>' in b:
        fails.append(('guides mention each other',))
    shared = DOC_BASICS
    if not (a.startswith(shared) and b.startswith(shared)) or '### Form fields' not in shared:
        fails.append(('the shared part is not identical in both guides',))
    if a[len(shared):].count('\n- ') != b[len(shared):].count('\n- '):
        fails.append(('the candidate parts differ in structure',))
    for k in ('[(필수)]{color=#C00000 size=9pt}', '[별표 1]', '`^^`', '`||`', '`**bold**`'):
        if k not in shared:
            fails.append(('the shared part lacks', k))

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
