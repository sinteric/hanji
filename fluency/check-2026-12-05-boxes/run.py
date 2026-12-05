#!/usr/bin/env python3
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))

MODELS = {
    'sonnet55': 'claude-sonnet-5-5',
    'haiku55': 'claude-haiku-5-5',
    'sonnet46': 'claude-sonnet-4-6',
}

MESSAGE = ('Read the file prompt.md in the current directory and do what it says. Read only that file. It may be '
           'long: read it in parts if you need to, until you have read all of it. Reply with the JSON object only.')


def strip_fence(t):
    t = t.strip()
    m = re.search(r'```(?:json)?\s*\n(.*?)\n```', t, re.S)
    if m:
        return m.group(1)
    i = t.find('{')
    j = t.rfind('}')
    return t[i:j + 1] if i >= 0 and j > i else t


def run_one(workdir, unit, label):
    model = MODELS[label]
    d = os.path.join(workdir, '%s-%s' % (unit, label))
    os.makedirs(d, exist_ok=True)
    prompt = open(os.path.join(HERE, 'prompts', unit + '.md'), encoding='utf-8').read()
    open(os.path.join(d, 'prompt.md'), 'w', encoding='utf-8').write(prompt)
    env = dict(os.environ, CLAUDE_CODE_MAX_OUTPUT_TOKENS='64000')
    p = subprocess.run(['claude', '-p', MESSAGE, '--model', model, '--tools', 'Read', '--output-format', 'json'],
                       cwd=d, capture_output=True, text=True, env=env, timeout=3600)
    rd = os.path.join(HERE, 'runs', unit)
    os.makedirs(rd, exist_ok=True)
    try:
        out = json.loads(p.stdout)
    except ValueError:
        print('FAILED', unit, label, (p.stdout or p.stderr)[-500:])
        return
    usage = out.get('usage', {})
    meta = {'input_tokens': usage.get('input_tokens', 0) + usage.get('cache_read_input_tokens', 0) +
            usage.get('cache_creation_input_tokens', 0), 'output_tokens': usage.get('output_tokens', 0),
            'num_turns': out.get('num_turns'), 'is_error': out.get('is_error'), 'model': model}
    json.dump(meta, open(os.path.join(rd, label + '.usage.json'), 'w'), indent=1)
    res = out.get('result', '')
    try:
        ans = json.loads(strip_fence(res))
    except ValueError:
        ans = {'answers': [], 'unparsed': res}
    json.dump(ans, open(os.path.join(rd, label + '.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print('done', unit, label, meta['output_tokens'], 'tokens out')


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    if not args:
        sys.exit('usage: python3 run.py <workdir> [unit …] [--models=sonnet55,haiku55,sonnet46]')
    labels = list(MODELS)
    for a in sys.argv[1:]:
        if a.startswith('--models='):
            labels = [x for x in a.split('=', 1)[1].split(',') if x]
    units = args[1:] or [u['unit'] for u in json.load(open(os.path.join(HERE, 'units.json'), encoding='utf-8'))]
    jobs = [(u, l) for u in units for l in labels]
    with ThreadPoolExecutor(int(os.environ.get('JOBS', '7'))) as ex:
        list(ex.map(lambda j: run_one(args[0], *j), jobs))


if __name__ == '__main__':
    main()
