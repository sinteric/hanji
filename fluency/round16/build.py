#!/usr/bin/env python3
import json
import os
from difflib import SequenceMatcher

import content as C
import score as S
from guides import GUIDES

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = {k: os.path.join(HERE, *p) for k, p in {
    'units': ('data', 'units'), 'gold': ('data', 'gold'), 'seeds': ('seeds',), 'prompts': ('prompts',),
    'guides': ('guides',)}.items()}

OTHER_FORM = {
    ('pres-diagrams', 'A'): ('nodes=', '&#10;', '\\;', '\\|'),
    ('pres-diagrams', 'B'): ('</diagram>', '<p/>서류', '\n  -\n'),
}

HEADER = """You work with office files stored as plain text. Below are the syntax documentation, the file itself, and {n} tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

{guide}
## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
{file}=== FILE END ===

## Tasks

{tasks}

## Rules

- Read tasks: answer in the form the task asks for, starting with `ANSWER:`.
- Edit tasks: answer with exact text edits. Each edit is `{{"old": "...", "new": "..."}}`: `old` is copied exactly from the file (same spaces and characters) and occurs exactly once in it, and `new` replaces it. Edits apply in order. Change only what the task asks for; every other line must stay exactly as it is.
- If a task cannot be done in this file format, do not edit: answer `REFUSE: <one sentence why>` and `"edits": []`. Refuse only when the task cannot be done as asked.

## Answer format

Reply with one JSON object and nothing else:

```
{{"answers": [
  {{"task_id": "…", "text": "ANSWER: …"}},
  {{"task_id": "…", "edits": [{{"old": "…", "new": "…"}}]}},
  {{"task_id": "…", "text": "REFUSE: …", "edits": []}}
]}}
```

One entry per task, in the order of the tasks.
"""


def make_edits(a_text, b_text):
    a = a_text.splitlines(keepends=True)
    b = b_text.splitlines(keepends=True)
    ops = []
    for op in SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if op[0] == 'equal':
            continue
        if ops and op[1] - ops[-1][2] <= 2:
            ops[-1] = ('replace', ops[-1][1], op[2], ops[-1][3], op[4])
        else:
            ops.append(op)
    cur = a[:]
    off = 0
    edits = []
    for idx, (tag, i1, i2, j1, j2) in enumerate(ops):
        s, e = i1 + off, i2 + off
        limit = (ops[idx + 1][1] + off) if idx + 1 < len(ops) else len(cur)
        ss, ee = s, e
        back = True
        while True:
            old = ''.join(cur[ss:ee])
            if old.strip() and S.count_occ(''.join(cur), old) == 1:
                break
            if back and ss > 0:
                ss -= 1
            elif ee < limit:
                ee += 1
            elif ss > 0:
                ss -= 1
            else:
                raise RuntimeError('cannot make a unique edit')
            back = not back
        new_lines = cur[ss:s] + b[j1:j2] + cur[e:ee]
        edits.append({'old': ''.join(cur[ss:ee]), 'new': ''.join(new_lines)})
        cur[ss:ee] = new_lines
        off += (j2 - j1) - (i2 - i1)
    assert ''.join(cur) == b_text
    return edits


def task_list(spec):
    out = []
    rid, rtext = spec['read']
    out.append({'task_id': rid, 'kind': 'read', 'text': rtext, 'expect': spec['read_expect']})
    for tid, instruction, _fn in spec['edits']:
        out.append({'task_id': tid, 'kind': 'edit', 'text': instruction})
    for rid2, rtext2, _reason in spec['refuse']:
        out.append({'task_id': rid2, 'kind': 'refuse', 'text': rtext2})
    return out


def fmt_tasks(tasks):
    labels = {'read': 'read', 'edit': 'edit', 'refuse': 'edit'}
    return '\n'.join('%d. `%s` (%s): %s' % (k + 1, t['task_id'], labels[t['kind']], t['text'])
                     for k, t in enumerate(tasks))


def model(spec, items):
    return {'fm': list(spec['fm']), 'items': items}


def write_guides():
    for (dec, cand), g in GUIDES.items():
        open(os.path.join(OUT['guides'], '%s-%s.md' % (dec, cand)), 'w', encoding='utf-8').write(g)
        for needle in OTHER_FORM[dec, cand]:
            assert needle not in g, (dec, cand, 'the guide shows the other candidate\'s form', needle)
    for dec in C.DECISIONS:
        la, lb = len(GUIDES[dec, 'A']), len(GUIDES[dec, 'B'])
        assert la == lb, '%s guides differ: A=%d B=%d' % (dec, la, lb)
        print('guide %-13s A=B=%d chars' % (dec, la))


def gold_texts(spec, cand):
    out = []
    for ed in spec['edits']:
        items = C.cp(spec['doc'])
        ed[2](items)
        out.append(S.render(model(spec, items), cand))
    return out


def build_unit(dec, rep, spec, cand, texts, stub0, index):
    uid = 'r16-%s-%s-%d' % (dec, cand, rep)
    stub = dict(stub0, unit_id=uid, decision=dec, candidate=cand, replicate=rep)
    tasks = task_list(spec)
    gold = [{'task_id': tasks[0]['task_id'], 'text': tasks[0]['expect']}]
    for tdef, ttext in zip(tasks[1:1 + len(spec['edits'])], gold_texts(spec, cand)):
        _, tctx = S.parse(ttext, stub)
        assert not tctx.errors, (uid, tdef['task_id'], tctx.error_text())
        assert ttext != texts[cand], (uid, tdef['task_id'], 'the edit changes nothing')
        edits = make_edits(texts[cand], ttext)
        applied, flag, msg = S.apply_edits(texts[cand], edits)
        assert flag is None and applied == ttext, (uid, tdef['task_id'], msg)
        gold.append({'task_id': tdef['task_id'], 'edits': edits})
    for rid, _text, reason in spec['refuse']:
        gold.append({'task_id': rid, 'text': 'REFUSE: %s.' % reason, 'edits': []})
    unit = dict(stub, fm=list(spec['fm']), seed=texts[cand], tasks=tasks)
    json.dump(unit, open(os.path.join(OUT['units'], uid + '.json'), 'w', encoding='utf-8'),
              ensure_ascii=False, indent=1)
    json.dump({'answers': gold}, open(os.path.join(OUT['gold'], uid + '.json'), 'w', encoding='utf-8'),
              ensure_ascii=False, indent=1)
    open(os.path.join(OUT['seeds'], uid + '.txt'), 'w', encoding='utf-8').write(texts[cand])
    prompt = HEADER.format(n=len(tasks), guide=GUIDES[dec, cand], file=texts[cand], tasks=fmt_tasks(tasks))
    open(os.path.join(OUT['prompts'], uid + '.md'), 'w', encoding='utf-8').write(prompt)
    for r in S.score_answer(uid, {'answers': gold}):
        assert r['valid'] and r['landed'] and not r['flags'], (
            'gold does not land: %s %s: %s %s %s' % (uid, r['task_id'], r['flags'], r['error'], r['detail']))
    index.append({'unit_id': uid, 'decision': dec, 'candidate': cand, 'replicate': rep,
                  'prompt_file': 'prompts/%s.md' % uid, 'prompt_chars': len(prompt),
                  'seed_chars': len(texts[cand]), 'n_tasks': len(tasks),
                  'tasks': [t['task_id'] for t in tasks]})
    print('%-26s seed %5d  prompt %6d' % (uid, len(texts[cand]), len(prompt)))


def main():
    for d in OUT.values():
        os.makedirs(d, exist_ok=True)
    write_guides()
    index = []
    for dec in C.DECISIONS:
        for rep in (1, 2, 3):
            spec = C.spec(dec, rep)
            ids, slots = C.diagram_ids(spec['doc'])
            stub0 = {'diagram_ids': ids, 'slot_diagrams': slots}
            seed_m = model(spec, C.cp(spec['doc']))
            texts, parsed = {}, {}
            for cand in 'AB':
                stub = dict(stub0, decision=dec, candidate=cand)
                t = S.render(seed_m, cand)
                m, ctx = S.parse(t, stub)
                assert not ctx.errors, (dec, cand, rep, ctx.error_text())
                assert S.render(m, cand) == t, (dec, cand, rep, 'GetPut on the text failed')
                texts[cand] = t
                parsed[cand] = S.semantic(m)
            assert parsed['A'] == parsed['B'], (dec, rep, S.first_diff(parsed['A'], parsed['B']))
            for cand in 'AB':
                build_unit(dec, rep, spec, cand, texts, stub0, index)
    json.dump(index, open(os.path.join(HERE, 'data', 'index.json'), 'w', encoding='utf-8'),
              ensure_ascii=False, indent=1)
    print('built %d units, %d tasks' % (len(index), sum(u['n_tasks'] for u in index)))


if __name__ == '__main__':
    main()
