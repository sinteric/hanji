#!/usr/bin/env python3
import json
import os
from collections import defaultdict

from prompts import HERE, TASKS
from score import LABELS

NAMES = {'sonnet55': 'Sonnet 5.5', 'haiku55': 'Haiku 5.5', 'sonnet46': 'Sonnet 4.6'}

CONSTRUCT = {
    'A1': 'docx form fields / content controls', 'A2': 'docx form fields / content controls',
    'B1': 'charts (docx, pptx, xlsx)', 'F1': 'charts (docx, pptx, xlsx)', 'G1': 'charts (docx, pptx, xlsx)',
    'B2': 'docx math', 'B3': 'docx math',
    'C1': 'docx embedded-object previews', 'C2': 'docx embedded-object previews',
    'D1': 'hwpx form fields', 'D2': 'hwpx form fields',
    'E1': 'hwpx table holding a table',
    'F2': 'pptx slot objects',
    'F3': 'pptx fields', 'F4': 'pptx fields',
    'G2': 'xlsx pictures', 'G3': 'xlsx pictures',
    'B4': 'controls', 'A3': 'refusals', 'C3': 'refusals', 'E2': 'refusals',
}


def main():
    scores = json.load(open(os.path.join(HERE, 'scores.json'), encoding='utf-8'))
    order = []
    for unit, tasks in TASKS.items():
        for t in tasks:
            order.append((unit, t[0], t[2]))
    print('| task | what | ' + ' | '.join(NAMES[l] for l in LABELS) + ' |')
    print('|---|---|' + '---|' * len(LABELS))
    agg = defaultdict(lambda: defaultdict(lambda: [0, 0]))
    for unit, tid, what in order:
        cells = []
        for l in LABELS:
            rows = {r['task_id']: r for r in scores.get(unit, {}).get(l, [])}
            r = rows.get(tid)
            res = r['result'] if r else 'missing'
            if r and r.get('putget') is False and res != 'invalid':
                res += ' (PutGet ✗)'
            cells.append(res)
            agg[CONSTRUCT[tid]][l][1] += 1
            agg[CONSTRUCT[tid]][l][0] += res == 'landed'
        print('| %s | %s | %s |' % (tid, what, ' | '.join(cells)))
    print()
    print('| construct | ' + ' | '.join(NAMES[l] for l in LABELS) + ' |')
    print('|---|' + '---|' * len(LABELS))
    seen = []
    for tid in CONSTRUCT:
        c = CONSTRUCT[tid]
        if c in seen:
            continue
        seen.append(c)
        print('| %s | %s |' % (c, ' | '.join('%d/%d' % tuple(agg[c][l]) for l in LABELS)))
    tot = ['%d/%d' % (sum(agg[c][l][0] for c in agg), sum(agg[c][l][1] for c in agg)) for l in LABELS]
    print('| **all** | %s |' % ' | '.join(tot))
    print()
    for unit, labels in scores.items():
        for l, rows in labels.items():
            for r in rows:
                if r['result'] != 'landed' or r.get('putget') is False:
                    print('- %s %s %s: %s' % (r['task_id'], NAMES[l], r['result'],
                                              json.dumps({k: r[k] for k in r if k not in ('task_id', 'what', 'result')},
                                                         ensure_ascii=False)[:900]))


if __name__ == '__main__':
    main()
