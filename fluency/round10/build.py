#!/usr/bin/env python3
"""Builds round 10: seeds in both candidates, units, gold answers and subject prompts. Run: python3 build.py

Asserts that A and B of a seed parse to the same model (GetPut on the text), that gold answers land, and that the
two candidate guides are the same length and never show the other's form.
"""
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
- Write tasks: answer with `text`: the complete new file, including its front matter.
- Edit tasks: answer with exact text edits. Each edit is `{{"old": "...", "new": "..."}}`: `old` is copied exactly from the file (same spaces and characters) and occurs exactly once in it, and `new` replaces it. Edits apply in order. Change only what the task asks for; every other line must stay exactly as it is.
- If a task cannot be done in this file format, do not edit: answer `REFUSE: <one sentence why>` and `"edits": []`. Refuse only when the task cannot be done as asked.

## Answer format

Reply with one JSON object and nothing else:

```
{{"answers": [
  {{"task_id": "…", "text": "ANSWER: …"}},
  {{"task_id": "…", "text": "<the complete new file>"}},
  {{"task_id": "…", "edits": [{{"old": "…", "new": "…"}}]}},
  {{"task_id": "…", "text": "REFUSE: …", "edits": []}}
]}}
```

One entry per task, in the order of the tasks.
"""


def make_edits(a_text, b_text):
    """Round 3's gold-edit derivation: a line diff, each `old` widened until it occurs exactly once."""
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
    prefix = spec['edits'][0][0].rsplit('-', 1)[0]
    out.append({'task_id': prefix + '-w', 'kind': 'write', 'text': spec['write_instruction']})
    for tid, instruction, _fn in spec['edits']:
        out.append({'task_id': tid, 'kind': 'edit', 'text': instruction})
    rid2, rtext2, _reason = spec['refuse']
    out.append({'task_id': rid2, 'kind': 'refuse', 'text': rtext2})
    return out


def fmt_tasks(tasks):
    labels = {'read': 'read', 'write': 'write', 'edit': 'edit', 'refuse': 'edit'}
    return '\n'.join('%d. `%s` (%s): %s' % (k + 1, t['task_id'], labels[t['kind']], t['text'])
                     for k, t in enumerate(tasks))


def model(spec, blocks):
    return {'fm': C.FM, 'styles': list(spec['styles']), 'blocks': blocks}


def main():
    for d in OUT.values():
        os.makedirs(d, exist_ok=True)
    for cand, g in GUIDES.items():
        open(os.path.join(OUT['guides'], 'forms-%s.md' % cand), 'w', encoding='utf-8').write(g)
    assert '{field=' not in GUIDES['A'] and '<field' not in GUIDES['B']
    assert len(GUIDES['A']) == len(GUIDES['B'])
    print('guide forms A=B=%d chars' % len(GUIDES['A']))
    index = []
    for rep in (1, 2, 3):
        spec = C.spec(rep)
        reg = C.registry(spec['doc'])
        seed_m = model(spec, C.cp(spec['doc']))
        texts, parsed = {}, {}
        for cand in 'AB':
            stub = {'candidate': cand, 'fields': reg}
            t = S.render(seed_m, cand)
            m, ctx = S.parse(t, stub)
            assert not ctx.errors, (cand, rep, ctx.error_text())
            assert S.render(m, cand) == t, (cand, rep, 'GetPut on the text failed')
            texts[cand] = t
            parsed[cand] = S.semantic(m)
        assert parsed['A'] == parsed['B'], (rep, S.first_diff(parsed['A'], parsed['B']))
        write_blocks = C.cp(spec['doc'])
        spec['write_fn'](write_blocks)
        write_m = model(spec, write_blocks)
        for cand in 'AB':
            uid = 'r10-forms-%s-%d' % (cand, rep)
            stub = {'unit_id': uid, 'decision': 'forms', 'candidate': cand, 'replicate': rep, 'fields': reg}
            tasks = task_list(spec)
            gold = [{'task_id': tasks[0]['task_id'], 'text': tasks[0]['expect']}]
            wtext = S.render(write_m, cand)
            _, wctx = S.parse(wtext, stub)
            assert not wctx.errors, (uid, 'write', wctx.error_text())
            gold.append({'task_id': tasks[1]['task_id'], 'text': wtext})
            for tdef, ed in zip(tasks[2:-1], spec['edits']):
                blocks = C.cp(spec['doc'])
                ed[2](blocks)
                ttext = S.render(model(spec, blocks), cand)
                _, tctx = S.parse(ttext, stub)
                assert not tctx.errors, (uid, tdef['task_id'], tctx.error_text())
                edits = make_edits(texts[cand], ttext)
                applied, flag, msg = S.apply_edits(texts[cand], edits)
                assert flag is None and applied == ttext, (uid, tdef['task_id'], msg)
                gold.append({'task_id': tdef['task_id'], 'edits': edits})
            gold.append({'task_id': tasks[-1]['task_id'], 'text': 'REFUSE: %s.' % spec['refuse'][2], 'edits': []})
            unit = dict(stub, fm=C.FM, seed=texts[cand], tasks=tasks)
            json.dump(unit, open(os.path.join(OUT['units'], uid + '.json'), 'w', encoding='utf-8'),
                      ensure_ascii=False, indent=1)
            json.dump({'answers': gold}, open(os.path.join(OUT['gold'], uid + '.json'), 'w', encoding='utf-8'),
                      ensure_ascii=False, indent=1)
            open(os.path.join(OUT['seeds'], uid + '.txt'), 'w', encoding='utf-8').write(texts[cand])
            prompt = HEADER.format(n=len(tasks), guide=GUIDES[cand], file=texts[cand], tasks=fmt_tasks(tasks))
            open(os.path.join(OUT['prompts'], uid + '.md'), 'w', encoding='utf-8').write(prompt)
            for r in S.score_answer(uid, {'answers': gold}):
                assert r['valid'] and r['landed'] and not r['flags'], (
                    'gold does not land: %s %s: %s %s %s' % (uid, r['task_id'], r['flags'], r['error'], r['detail']))
            index.append({'unit_id': uid, 'decision': 'forms', 'candidate': cand, 'replicate': rep,
                          'prompt_file': 'prompts/%s.md' % uid, 'prompt_chars': len(prompt),
                          'seed_chars': len(texts[cand]), 'n_tasks': len(tasks),
                          'tasks': [t['task_id'] for t in tasks]})
            print('%-20s seed %5d  prompt %6d' % (uid, len(texts[cand]), len(prompt)))
    json.dump(index, open(os.path.join(HERE, 'data', 'index.json'), 'w', encoding='utf-8'),
              ensure_ascii=False, indent=1)
    print('built %d units' % len(index))


if __name__ == '__main__':
    main()
