#!/usr/bin/env python3
import json
import os
from collections import defaultdict

from prompts import HERE, TASKS
from score import LABELS, OK

NAMES = {'sonnet55': 'Sonnet 5.5', 'haiku55': 'Haiku 5.5', 'sonnet46': 'Sonnet 4.6'}

CONSTRUCT = {
    'T1': '<textbox> body edits', 'T2': '<textbox> body edits', 'T3': '<textbox> body edits',
    'T4': '<textbox> body edits', 'T8': '<textbox> body edits',
    'T5': '<textbox> move / delete', 'T6': '<textbox> move / delete',
    'T9': 'anchor text beside <textbox>',
    'T10': 'contrast (one-paragraph box, WordArt)', 'T11': 'contrast (one-paragraph box, WordArt)',
    'L1': '<line/> move / delete', 'L2': '<line/> move / delete', 'L5': '<line/> move / delete',
    'L4': 'cell text beside <line/>',
    'T7': 'refusals', 'L3': 'refusals',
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
            agg[CONSTRUCT[tid]][l][0] += res in OK
        print('| %s | %s | %s |' % (tid, what.replace('<', '`<').replace('>', '>`'), ' | '.join(cells)))
    print()
    print('| construct | ' + ' | '.join(NAMES[l] for l in LABELS) + ' |')
    print('|---|' + '---|' * len(LABELS))
    seen = []
    for tid in CONSTRUCT:
        c = CONSTRUCT[tid]
        if c in seen:
            continue
        seen.append(c)
        print('| %s | %s |' % (c.replace('<', '`<').replace('>', '>`'),
                               ' | '.join('%d/%d' % tuple(agg[c][l]) for l in LABELS)))
    tot = ['%d/%d' % (sum(agg[c][l][0] for c in agg), sum(agg[c][l][1] for c in agg)) for l in LABELS]
    print('| **all** | %s |' % ' | '.join(tot))
    print()
    for unit, labels in scores.items():
        for l, rows in labels.items():
            for r in rows:
                if r['result'] not in OK or r.get('putget') is False:
                    print('- %s %s %s: %s' % (r['task_id'], NAMES[l], r['result'],
                                              json.dumps({k: r[k] for k in r if k not in ('task_id', 'what', 'result')},
                                                         ensure_ascii=False)[:1200]))


if __name__ == '__main__':
    main()
