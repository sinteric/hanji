#!/usr/bin/env python3
import json
import os
from collections import Counter, defaultdict

import score as S
from run import MODELS

HERE = os.path.dirname(os.path.abspath(__file__))
DEC = 'sheet-pictures'
CANDS = ('A', 'B')
NAMES = {'sonnet55': 'Sonnet 5.5', 'haiku55': 'Haiku 5.5', 'sonnet46': 'Sonnet 4.6'}


def load(unit, label, kind):
    f = os.path.join(HERE, 'runs', unit, '%s-%s.json' % (label, kind))
    if not os.path.exists(f):
        return None
    with open(f, encoding='utf-8') as fh:
        return json.load(fh)


def usage(unit, label):
    tot = {'in': 0, 'out': 0}
    for kind in ('first', 'fix'):
        u = load(unit, label, kind + '.usage')
        if u is not None:
            tot['in'] += u.get('input_tokens', 0)
            tot['out'] += u.get('output_tokens', 0)
    return tot


def results(unit, label):
    first = load(unit, label, 'first')
    if first is None:
        return None, None
    r1 = S.score_answer(unit, first)
    fix = load(unit, label, 'fix')
    r2 = None
    if fix is not None:
        merged = {a['task_id']: a for a in first.get('answers', []) if isinstance(a, dict)}
        merged.update({a['task_id']: a for a in fix.get('answers', []) if isinstance(a, dict)})
        r2 = S.score_answer(unit, {'answers': list(merged.values())})
    return r1, r2


def flag_cell(c):
    return ', '.join('`%s` %d' % (k, c[k]) for k in sorted(c)) or 'none'


def main():
    with open(os.path.join(HERE, 'data', 'index.json'), encoding='utf-8') as f:
        idx = json.load(f)
    labels = list(MODELS)
    rows = []
    for label in labels:
        for u in idx:
            r1, r2 = results(u['unit_id'], label)
            if r1 is not None:
                rows.append((label, u, r1, r2 or r1, r2 is not None))
    print('# Fluency test results, round 12\n')
    print('**Subjects:** %s. Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the '
          'prompt read from its own file). Re-score with `python3 score.py <unit> <file>`; `python3 summarize.py` '
          'reproduces every table here.\n' % ', '.join(
              'Claude %s (`%s`, files `%s-*.json`)' % (NAMES.get(l, l), MODELS[l], l) for l in labels))
    if not rows:
        print('No `runs/<unit>/<label>-first.json` files yet: run `run.py` first.\n')
        return
    n_ans = sum(len(r1) for _, _, r1, _, _ in rows)
    n_inv = sum(not x['valid'] for _, _, r1, _, _ in rows for x in r1)
    n_fix = sum(1 for row in rows if row[4])
    print('%d units, %d tasks × %d models = %d answers; %d invalid on the first try; %d answer file%s went to the '
          'fix round.\n' % (len(idx), sum(u['n_tasks'] for u in idx), len(labels), n_ans, n_inv, n_fix,
                             '' if n_fix == 1 else 's'))

    tot = {c: Counter() for c in CANDS}
    flags = {c: Counter() for c in CANDS}
    for label, u, r1, r2, _ in rows:
        c = u['candidate']
        for x, y in zip(r1, r2):
            tot[c]['n'] += 1
            tot[c]['l1'] += x['landed']
            tot[c]['l2'] += y['landed']
            tot[c]['inv'] += not x['valid']
            tot[c]['ch'] += x['chars']
            for fl in x['flags']:
                if fl in S.SYNTAX_FLAGS:
                    flags[c][fl] += 1
    print('### Results\n')
    print('| cand | landed, first try | after one fix round | invalid, first try | answer chars | syntax flags, '
          'first try |')
    print('|---|---|---|---|---|---|')
    for c in CANDS:
        t = tot[c]
        print('| %s | %d / %d | %d / %d | %d | %s | %s |' % (c, t['l1'], t['n'], t['l2'], t['n'], t['inv'],
                                                         format(t['ch'], ','), flag_cell(flags[c])))
    if tot['A']['ch'] and tot['B']['ch']:
        a, b = tot['A']['ch'], tot['B']['ch']
        short, long_ = ('A', 'B') if a < b else ('B', 'A')
        print('\n%s\'s answers are %.1f%% shorter than %s\'s (%s against %s chars).\n' % (
            short, 100.0 * abs(a - b) / max(a, b), long_, format(min(a, b), ','), format(max(a, b), ',')))

    print('### Per model\n')
    print('| model | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | '
          'answer chars | tokens in | tokens out |')
    print('|---|---|---|---|---|---|---|---|---|')
    per_task = defaultdict(lambda: defaultdict(list))
    for label in labels:
        for c in CANDS:
            n = l1 = l2 = inv = wrong = ch = tin = tout = 0
            for lab, u, r1, r2, _ in rows:
                if lab != label or u['candidate'] != c:
                    continue
                us = usage(u['unit_id'], label)
                tin += us['in']
                tout += us['out']
                for x, y in zip(r1, r2):
                    n += 1
                    l1 += x['landed']
                    l2 += y['landed']
                    inv += not x['valid']
                    wrong += 'wrong_refusal' in x['flags']
                    ch += x['chars']
                    per_task[x['task_id']][(label, c)].append(x)
            if n:
                print('| %s | %s | %d / %d | %d / %d | %d | %d | %s | %s | %s |' % (
                    label, c, l1, n, l2, n, inv, wrong, format(ch, ','), format(tin, ','), format(tout, ',')))

    print('\n### Per task (first try; L landed, x missed, i invalid, r wrong refusal)\n')
    print('| task | ' + ' | '.join('%s %s' % (m, c) for m in labels for c in CANDS) + ' |')
    print('|---|' + '---|' * (len(labels) * 2))
    for u in idx:
        if u['candidate'] != 'A':
            continue
        for tid in u['tasks']:
            cells = []
            for m in labels:
                for c in CANDS:
                    xs = per_task[tid][(m, c)]
                    cells.append(''.join(
                        'L' if x['landed'] else 'r' if 'wrong_refusal' in x['flags'] else 'x' if x['valid'] else 'i'
                        for x in xs) or '—')
            print('| %s | %s |' % (tid, ' | '.join(cells)))

    print('\n### Every miss (first try)\n')
    misses = [(label, u, x, y, fixed) for label, u, r1, r2, fixed in rows for x, y in zip(r1, r2) if not x['landed']]
    if not misses:
        print('None.')
    for label, u, x, y, fixed in misses:
        after = ''
        if fixed:
            after = '; after the fix round: %s' % ('landed' if y['landed'] else 'valid, not landed' if y['valid']
                                                   else 'still invalid')
        why = (x['error'].replace('\n', ' / ') if x['error'] else x['detail']).rstrip('.')
        print('- %s, `%s`, `%s`: %s. %s%s' % (label, u['unit_id'], x['task_id'], ', '.join(x['flags']), why, after))


if __name__ == '__main__':
    main()
