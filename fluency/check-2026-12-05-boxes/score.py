#!/usr/bin/env python3
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

from prompts import HANJI, HERE, TASKS

LABELS = ('sonnet55', 'haiku55', 'sonnet46')
OK = ('landed', 'refused-correctly')


def hanji(store, *args):
    return subprocess.run([HANJI, '--store', store] + list(args), capture_output=True, text=True)


def read_text(store, doc):
    p = hanji(store, '--json', 'read', doc)
    return json.loads(p.stdout)['text'] if p.returncode == 0 else None


def apply(work, unit, edits):
    meta = {u['unit']: u for u in json.load(open(os.path.join(HERE, 'units.json'), encoding='utf-8'))}[unit]
    tmp = tempfile.mkdtemp(prefix='score-', dir=work)
    store = os.path.join(tmp, 'store')
    shutil.copytree(os.path.join(work, 'stores', unit), store)
    ef = os.path.join(tmp, 'edits.json')
    json.dump(edits, open(ef, 'w', encoding='utf-8'), ensure_ascii=False)
    out = {'tmp': tmp}
    p = hanji(store, 'edit', meta['doc'], '--rev', str(meta['rev']), '--edits', ef)
    if p.returncode != 0:
        out['error'] = (p.stderr or p.stdout).strip()
        return out
    out['report'] = p.stdout.strip()
    text = read_text(store, meta['doc'])
    out['text'] = text
    ext = {'docx': 'docx', 'hwpx': 'hwpx', 'pptx': 'pptx', 'xlsx': 'xlsx'}[meta['format']]
    path = os.path.join(tmp, 'out.' + ext)
    e = hanji(store, 'export', '--acknowledge-surfaced', meta['doc'], path)
    if e.returncode != 0:
        out['export_error'] = (e.stderr or e.stdout).strip()
        return out
    back = os.path.join(tmp, 'back')
    o = hanji(back, '--json', 'open', path)
    if o.returncode != 0:
        out['reopen_error'] = (o.stderr or o.stdout).strip()
        return out
    again = read_text(back, json.loads(o.stdout)['doc_id'])
    out['putget'] = again == text
    if again != text:
        out['putget_diff'] = first_diff(text, again)
    return out


def first_diff(a, b):
    la, lb = a.split('\n'), (b or '').split('\n')
    for i in range(max(len(la), len(lb))):
        x = la[i] if i < len(la) else '<none>'
        y = lb[i] if i < len(lb) else '<none>'
        if x != y:
            return 'line %d: edited %r / re-opened %r' % (i + 1, x[:300], y[:300])
    return ''


def score_task(work, unit, task, answer):
    tid, _, what, check = task
    either = isinstance(check, tuple)
    refusal = isinstance(check, str)
    pattern = check[0] if either else check if refusal else None
    if either:
        check = check[1]
    row = {'task_id': tid, 'what': what}
    if answer is None:
        row['result'] = 'missing'
        return row
    if 'refuse' in answer and not answer.get('edits'):
        reason = str(answer.get('refuse'))
        row['reason'] = reason
        if pattern is None:
            row['result'] = 'refused-wrongly'
        else:
            row['result'] = 'refused-correctly' if re.search(pattern, reason, re.I | re.S) else 'wrong'
        return row
    edits = answer.get('edits')
    if not isinstance(edits, list) or not edits:
        row['result'] = 'missing'
        return row
    res = apply(work, unit, edits)
    shutil.rmtree(res.pop('tmp'), ignore_errors=True)
    if 'error' in res:
        row['result'] = 'invalid'
        row['error'] = res['error']
        return row
    row['report'] = res.get('report', '')
    for k in ('export_error', 'reopen_error', 'putget_diff'):
        if k in res:
            row[k] = res[k]
    row['putget'] = res.get('putget', False)
    row['edits'] = edits
    if refusal:
        row['result'] = 'wrong'
        row['note'] = 'not refused; the engine accepted the edit'
    else:
        row['result'] = 'landed' if check(res['text']) else 'wrong'
        if row['result'] == 'wrong':
            row['got'] = changed(work, unit, res['text'])
    return row


def changed(work, unit, text):
    seed = json.load(open(os.path.join(HERE, 'units.json'), encoding='utf-8'))
    meta = {u['unit']: u for u in seed}[unit]
    before = read_text(os.path.join(work, 'stores', unit), meta['doc']).split('\n')
    after = text.split('\n')
    return [l[:300] for l in after if l not in before][:6]


def score_answers(work, unit, answers):
    by = {}
    for a in answers.get('answers', []):
        if isinstance(a, dict) and 'task_id' in a:
            by[a['task_id']] = a
    return [score_task(work, unit, t, by.get(t[0])) for t in TASKS[unit]]


def main():
    if len(sys.argv) < 2:
        sys.exit('usage: python3 score.py <workdir> [--gold]')
    work = os.path.abspath(sys.argv[1])
    out = {}
    if '--gold' in sys.argv:
        from gold import GOLD
        for unit in TASKS:
            rows = score_answers(work, unit, {'answers': GOLD[unit]})
            out[unit] = {'gold': rows}
            for r in rows:
                print(unit, r['task_id'], r['result'], r.get('putget'), r.get('error', '') or r.get('got', '') or
                      r.get('putget_diff', '') or r.get('export_error', ''))
        bad = [r for u in out.values() for r in u['gold'] if r['result'] not in OK or
               ('putget' in r and not r['putget'])]
        print('GOLD', 'PASSED' if not bad else 'FAILED %d' % len(bad))
        return
    for unit in TASKS:
        out[unit] = {}
        for label in LABELS:
            f = os.path.join(HERE, 'runs', unit, label + '.json')
            if os.path.exists(f):
                out[unit][label] = score_answers(work, unit, json.load(open(f, encoding='utf-8')))
    json.dump(out, open(os.path.join(HERE, 'scores.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    for unit, labels in out.items():
        for label, rows in labels.items():
            for r in rows:
                print(unit, label, r['task_id'], r['result'], 'putget=%s' % r.get('putget', '-'))


if __name__ == '__main__':
    main()
