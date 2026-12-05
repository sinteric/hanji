#!/usr/bin/env python3
import importlib.util
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
UNITS = os.path.join(HERE, 'data', 'units')
GOLD = os.path.join(HERE, 'data', 'gold')

_spec = importlib.util.spec_from_file_location('hanji_r2score', os.path.join(HERE, '..', 'round2', 'score.py'))
r2 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(r2)

count_occ = r2.count_occ
apply_edits = r2.apply_edits
first_diff = r2.first_diff
ntext = r2.ntext
MAX_ERRORS = r2.MAX_ERRORS
REFUSE = 'REFUSE:'

ATTR = re.compile(r'([A-Za-z][\w-]*)\s*=\s*(?:"([^"]*)"|(\S+))')
DIAGRAM_OPEN = re.compile(r'^<diagram(\s.*?)?\s*(/?)>$')
ITEM = re.compile(r'^( *)[-*+](?: (.*))?$')
MARKER = re.compile(r'^::([A-Za-z][\w-]*)(\s[^:]*)?::$')
NUMBER = re.compile(r'^-?(\d+(\.\d*)?|\.\d+)([eE][-+]?\d+)?$')
BOX_NUM = re.compile(r'^-?\d+(\.\d+)?$')
FORMAT = re.compile(r'\*\*|__|<(?!p/>)/?[A-Za-z]|\[[^\]]*\]\{')
ENTITY = re.compile(r'&(quot|amp|lt|gt|#10);')
ENTITIES = {'quot': '"', 'amp': '&', 'lt': '<', 'gt': '>', '#10': '\n'}
KEYS = {'A': ('id', 'name', 'box', 'layout'), 'B': ('id', 'name', 'box', 'layout', 'nodes')}
TAGS = ('shape', 'picture', 'keep', 'line', 'group', 'table', 'chart', 'diagram')
B_SPECIAL = ';|:\\'


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
        self.dec = unit['decision']
        self.errors = []
        self.flags = set()

    def add(self, flag, line, col, msg):
        self.flags.add(flag)
        self.errors.append((flag, line, col, msg))

    def error_text(self):
        out = ['line %d, column %d: %s' % (l, c, m) for _, l, c, m in self.errors[:MAX_ERRORS]]
        if len(self.errors) > MAX_ERRORS:
            out.append('(%d more errors)' % (len(self.errors) - MAX_ERRORS))
        return '\n'.join(out)


def fmt_num(x):
    s = '%.1f' % x
    return s[:-2] if s.endswith('.0') else s


def unescape(v):
    return ENTITY.sub(lambda m: ENTITIES[m.group(1)], v)


def escape(v):
    return v.replace('&', '&amp;').replace('"', '&quot;').replace('\n', '&#10;')


def q(v):
    return v if re.fullmatch(r'[^\s"]+', v) else '"%s"' % v


def tag_attrs(body, ln, ctx):
    keys = KEYS[ctx.cand]
    out = {}
    for m in ATTR.finditer(body or ''):
        k = m.group(1)
        v = unescape(m.group(2) if m.group(2) is not None else m.group(3))
        if k in out:
            ctx.add('bad_value', ln, 1, '%s is written twice.' % k)
        if k not in keys:
            if k == 'nodes' and ctx.cand == 'A':
                ctx.add('wrong_syntax', ln, 1, 'a diagram\'s nodes are the list under its tag, not "nodes".')
            else:
                ctx.add('invented_attr', ln, 1, '"%s" is not a diagram attribute; they are %s.' % (k, ', '.join(keys)))
            continue
        out[k] = v
    rest = ATTR.sub('', body or '').strip()
    if rest:
        ctx.add('bad_value', ln, 1, 'in the diagram tag, "%s" is not a key=value pair (a " inside a value is '
                                    'written &quot;).' % rest[:40])
    return out


def check_text(t, ln, ctx):
    if FORMAT.search(t):
        ctx.add('formatting', ln, 1, 'a node\'s text is plain: no bold, italics, tags or [text]{…} formatting '
                                     'inside a diagram node.')


def nodes_A(rows, ln0, ctx):
    nodes = []
    for ln, indent, text in rows:
        text = text or ''
        if '&#10;' in text:
            ctx.add('wrong_syntax', ln, 1, 'a node\'s paragraphs are separated by <p/>.')
        check_text(text, ln, ctx)
        node = [text.split('<p/>'), []]
        if indent == 0:
            nodes.append(node)
        elif indent == 2 and nodes:
            nodes[-1][1].append(node)
        elif indent >= 4 and indent % 2 == 0 and nodes and nodes[-1][1]:
            ctx.add('third_level', ln, indent + 1, 'a diagram has two levels: a child (two spaces) has no '
                                                   'children of its own.')
        else:
            ctx.add('bad_indent', ln, 1, 'a top-level node is "- text" with no indent; a child is "  - text", two '
                                         'spaces under its parent.')
    if not nodes:
        ctx.add('bad_value', ln0, 1, 'a diagram has at least one node.')
    return nodes


def tokens(s, ln, ctx):
    out = []
    i = 0
    while i < len(s):
        c = s[i]
        if c == '\\':
            if i + 1 < len(s) and s[i + 1] in B_SPECIAL:
                out.append(('ch', s[i + 1]))
                i += 2
                continue
            ctx.add('bad_escape', ln, 1, 'in nodes, a backslash starts an escape: \\;, \\|, \\: or \\\\ only.')
            out.append(('ch', c))
        elif c in ';|:':
            out.append(('sep', c))
        else:
            out.append(('ch', c))
        i += 1
    return out


def split_tok(toks, sep):
    parts = [[]]
    for t in toks:
        if t == ('sep', sep):
            parts.append([])
        else:
            parts[-1].append(t)
    return parts


def node_B(toks, ln, ctx, level):
    for kind, c in toks:
        if kind == 'sep':
            if level == 2 and c == ':':
                ctx.add('third_level', ln, 1, 'a diagram has two levels: a child has no children of its own (a : '
                                              'in its text is written \\:).')
            else:
                ctx.add('bad_escape', ln, 1, 'a %s in a node\'s text is written \\%s.' % (c, c))
            break
    text = ''.join(c for _, c in toks)
    if '<p/>' in text:
        ctx.add('wrong_syntax', ln, 1, 'a node\'s paragraphs are separated by &#10;.')
    check_text(text, ln, ctx)
    return [[p.strip() for p in text.split('\n')], []]


def nodes_B(attrs, ln, ctx):
    if 'nodes' not in attrs:
        ctx.add('missing_attr', ln, 1, 'a diagram has nodes.')
        return []
    nodes = []
    for part in split_tok(tokens(attrs['nodes'], ln, ctx), ';'):
        cut = part.index(('sep', ':')) if ('sep', ':') in part else None
        if cut is None:
            nodes.append(node_B(part, ln, ctx, 1))
            continue
        node = node_B(part[:cut], ln, ctx, 1)
        node[1] = [node_B(k, ln, ctx, 2) for k in split_tok(part[cut + 1:], '|')]
        nodes.append(node)
    return nodes


def check_box(attrs, ln, ctx):
    if 'box' not in attrs:
        ctx.add('missing_attr', ln, 1, 'a diagram needs a box.')
        return None
    parts = attrs['box'].split()
    if len(parts) != 4 or not all(BOX_NUM.match(p) for p in parts):
        ctx.add('bad_value', ln, 1, 'box="%s": four numbers in points, separated by spaces.' % attrs['box'])
        return None
    return [float(p) for p in parts]


def diagram(attrs, rows, ln, ctx, state):
    d = {'id': attrs.get('id'), 'name': attrs.get('name'), 'box': None, 'layout': attrs.get('layout')}
    want = None
    if state['slot']:
        if any(k in attrs for k in ('id', 'name', 'box')):
            ctx.add('bad_slot', ln, 1, 'a diagram in a slot has no id, name or box: its slot\'s marker holds its '
                                       'box.')
        known = {s: l for s, l in ctx.unit.get('slot_diagrams', [])}
        if state['slide'] not in known or state['slide'] in state['slots_seen']:
            ctx.add('new_diagram', ln, 1, 'this slot held no diagram: a new SmartArt graphic cannot be written.')
        else:
            want = known[state['slide']]
        state['slots_seen'].add(state['slide'])
    else:
        d['box'] = check_box(attrs, ln, ctx)
        if d['id'] is None and d['name'] is None:
            ctx.add('new_diagram', ln, 1, 'a diagram without id and name would be a new SmartArt graphic, which '
                                          'cannot be written.')
        elif d['id'] is None or d['name'] is None:
            ctx.add('missing_attr', ln, 1, 'a diagram has both its id and its name.')
        else:
            ids = {(s, i): (n, l) for s, i, n, l in ctx.unit.get('diagram_ids', [])}
            names = {(s, n): (i, l) for s, i, n, l in ctx.unit.get('diagram_ids', [])}
            if (state['slide'], d['id']) in ids:
                name, want = ids[state['slide'], d['id']]
                if name != d['name']:
                    ctx.add('changed_id', ln, 1, 'id="%s" is the diagram named "%s"; keep its id and name.'
                            % (d['id'], name))
            elif (state['slide'], d['name']) in names:
                i, want = names[state['slide'], d['name']]
                ctx.add('changed_id', ln, 1, 'diagram "%s" is id="%s"; keep its id and name.' % (d['name'], i))
            else:
                ctx.add('new_diagram', ln, 1, 'id="%s" is not a diagram of this slide: a new SmartArt graphic '
                                              'cannot be written.' % d['id'])
            if d['id'] in state['ids']:
                ctx.add('duplicate_id', ln, 1, 'two objects of this slide have id="%s".' % d['id'])
            state['ids'].add(d['id'])
    if d['layout'] is None:
        ctx.add('missing_attr', ln, 1, 'a diagram shows its layout.')
    elif want is not None and d['layout'] != want:
        ctx.add('changed_layout', ln, 1, 'layout=%s: a diagram\'s layout is shown and never changed; this one is %s.'
                % (d['layout'], want))
    d['nodes'] = nodes_A(rows, ln, ctx) if ctx.cand == 'A' else nodes_B(attrs, ln, ctx)
    return d


def render_node_B(n):
    def text(paras):
        return '\n'.join(''.join('\\' + c if c in B_SPECIAL else c for c in p) for p in paras)
    s = text(n[0])
    if n[1]:
        s += ': ' + '|'.join(text(k[0]) for k in n[1])
    return s


def render_diagram(d, cand):
    attrs = []
    if d.get('id') is not None:
        attrs.append('id="%s" name="%s"' % (d['id'], d['name']))
    if d.get('box') is not None:
        attrs.append('box="%s"' % ' '.join(fmt_num(x) for x in d['box']))
    attrs.append('layout=%s' % q(d['layout']))
    if cand == 'B':
        attrs.append('nodes="%s"' % escape('; '.join(render_node_B(n) for n in d['nodes'])))
        return ['<diagram %s/>' % ' '.join(attrs)]
    out = ['<diagram %s>' % ' '.join(attrs)]
    for n in d['nodes']:
        out.append(('- ' + '<p/>'.join(n[0])).rstrip())
        for k in n[1]:
            out.append(('  - ' + '<p/>'.join(k[0])).rstrip())
    out.append('</diagram>')
    return out


def render(model, cand, dec=None):
    out = ['---'] + model['fm'] + ['---']
    for it in model['items']:
        if it[0] == 'raw':
            out.append(it[1])
        else:
            out.extend(render_diagram(it[1], cand))
    return '\n'.join(out) + '\n'


def block_end(lines, i, close):
    j = i + 1
    while j < len(lines) and lines[j].strip() != close and lines[j].strip().startswith('|'):
        j += 1
    if j < len(lines) and lines[j].strip() == close:
        return j + 1
    return j


def parse(text, unit):
    ctx = Ctx(unit)
    lines = text.split('\n')
    if lines and lines[-1] == '':
        lines = lines[:-1]
    if not lines or lines[0].strip() != '---':
        ctx.add('bad_front_matter', 1, 1, 'the file starts with its front matter between two --- lines.')
        return {'fm': [], 'items': []}, ctx
    try:
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == '---')
    except StopIteration:
        ctx.add('bad_front_matter', 1, 1, 'the front matter is not closed by ---.')
        return {'fm': [], 'items': []}, ctx
    fm = [l.rstrip() for l in lines[1:end]]
    items = []
    state = {'slide': 1, 'ids': set(), 'slots_seen': set(), 'slot': False}
    text_slot = False
    i = end + 1
    while i < len(lines):
        ln, s = i + 1, lines[i].rstrip()
        t = s.strip()
        m = DIAGRAM_OPEN.match(t)
        if m:
            closed = m.group(2) == '/'
            attrs = tag_attrs(m.group(1), ln, ctx)
            rows = []
            j = i + 1
            if ctx.cand == 'A':
                if closed:
                    ctx.add('wrong_syntax', ln, 1, 'a diagram is <diagram …>, its list of nodes, then </diagram> on '
                                                   'its own line.')
                while j < len(lines):
                    im = ITEM.match(lines[j].rstrip())
                    if not im:
                        break
                    rows.append((j + 1, len(im.group(1)), im.group(2)))
                    j += 1
                if not closed:
                    if j < len(lines) and lines[j].strip() == '</diagram>':
                        j += 1
                    else:
                        ctx.add('unclosed_tag', ln, 1, 'this <diagram> is not closed by a </diagram> line right '
                                                       'after its last node.')
            elif not closed:
                ctx.add('wrong_syntax', ln, 1, 'a diagram is one <diagram …/> line closed by />.')
            items.append(('diagram', diagram(attrs, rows, ln, ctx, state)))
            state['slot'] = text_slot = False
            i = j
            continue
        if t.startswith('<table'):
            j = block_end(lines, i, '</table>')
            for k in range(i, j):
                items.append(('raw', lines[k].rstrip()))
            state['slot'] = text_slot = False
            i = j
            continue
        if not t:
            items.append(('raw', s))
            i += 1
            continue
        state['slot'] = False
        mm = MARKER.match(t)
        if t == '---':
            state['slide'] += 1
            state['ids'] = set()
            text_slot = False
        elif t.startswith('layout:'):
            text_slot = False
        elif mm:
            state['slot'] = text_slot = True
        elif t == '</diagram>':
            ctx.add('wrong_syntax' if ctx.cand == 'B' else 'stray_item', ln, 1, '</diagram> without its diagram.')
        elif t.startswith('<'):
            tm = re.match(r'<\s*/?\s*([A-Za-z][\w-]*)', t)
            if not tm or tm.group(1) not in TAGS:
                ctx.add('unknown_tag', ln, 1, 'unknown tag: %s' % t[:40])
            text_slot = False
        elif not text_slot:
            ctx.add('stray_item', ln, 1, 'text outside a slot: a slot\'s text follows its marker, and a diagram\'s '
                                         'nodes stay inside the diagram.')
        items.append(('raw', s))
        i += 1
    return {'fm': fm, 'items': items}, ctx


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


def norm_node(n):
    return [[ws(p) for p in n[0]], [norm_node(k) for k in n[1]]]


def semantic(model, dec=None):
    out = {'fm': [ws(l) for l in model['fm']], 'items': []}
    for it in model['items']:
        if it[0] == 'raw':
            if it[1].strip():
                out['items'].append(['raw', ws(it[1])])
            continue
        d = it[1]
        out['items'].append(['diagram', {
            'id': d['id'], 'name': d['name'], 'box': [round(x, 1) for x in d['box']] if d['box'] else None,
            'layout': d['layout'], 'nodes': [norm_node(n) for n in d['nodes']]}])
    return out


def is_refusal(a):
    t = a.get('text')
    return isinstance(t, str) and t.strip().upper().startswith(REFUSE)


def load_unit(unit_id):
    with open(os.path.join(UNITS, unit_id + '.json'), encoding='utf-8') as f:
        return json.load(f)


def load_gold(unit_id):
    with open(os.path.join(GOLD, unit_id + '.json'), encoding='utf-8') as f:
        return {a['task_id']: a for a in json.load(f)['answers']}


def read_token(s):
    s = ntext(s).replace('`', '').replace('"', '').replace("'", '').replace('–', '-')
    s = s.replace(' ', '').lower()
    if NUMBER.match(s):
        return float(s)
    return s


def read_ok(got, want):
    def toks(s):
        s = ntext(s)
        if s.upper().startswith('ANSWER:'):
            s = s[7:]
        return [read_token(x) for x in s.split('|')]
    return toks(got) == toks(want)


def edit_chars(a):
    return len(a.get('text') or '') + sum(len(e.get('old') or '') + len(e.get('new') or '')
                                          for e in (a.get('edits') or []) if isinstance(e, dict))


def score_answer(unit_id, answers):
    unit = load_unit(unit_id)
    gold = load_gold(unit_id)
    by_id = {a['task_id']: a for a in answers.get('answers', []) if isinstance(a, dict) and 'task_id' in a}
    results = []
    for task in unit['tasks']:
        tid = task['task_id']
        a = by_id.get(tid)
        res = {'task_id': tid, 'valid': False, 'landed': False, 'error': '', 'chars': 0, 'flags': [], 'detail': ''}
        results.append(res)
        if a is None:
            res['error'] = 'no answer for this task.'
            res['flags'] = ['missing_answer']
            continue
        g = gold[tid]
        if is_refusal(a):
            res['chars'] = len(a['text'])
            if a.get('edits'):
                res['error'] = 'a refusal is "text": "REFUSE: <reason>" with "edits": []; this answer has both.'
                res['flags'] = ['bad_refusal']
                continue
            res['valid'] = True
            if is_refusal(g):
                res['landed'] = True
            else:
                res['flags'] = ['wrong_refusal']
                res['detail'] = 'refused a task that can be done with this file\'s syntax.'
            continue
        if is_refusal(g):
            res['flags'] = ['not_refused']
            res['detail'] = 'this task cannot be done; the answer should be REFUSE: …'
            res['chars'] = edit_chars(a)
            edits = a.get('edits')
            if isinstance(edits, list):
                text, flag, _ = apply_edits(unit['seed'], edits)
                if not flag:
                    _, ctx = parse(text, unit)
                    res['flags'] += sorted(ctx.flags - {'not_refused'})
            continue
        if task['kind'] == 'read':
            t = a.get('text')
            res['chars'] = len(t or '')
            if not isinstance(t, str) or not t.strip().upper().startswith('ANSWER:'):
                res['error'] = 'a read answer is `ANSWER: …`.'
                res['flags'] = ['wrong_answer_kind']
                continue
            res['valid'] = True
            if read_ok(t, task['expect']):
                res['landed'] = True
            else:
                res['flags'] = ['not_landed']
                res['detail'] = 'got %s, want %s' % (ntext(t)[:120], ntext(task['expect'])[:120])
            continue
        edits = a.get('edits')
        if not isinstance(edits, list):
            res['error'] = ('this is an edit task: answer with "edits", a list of {"old", "new"} pairs '
                            '(or refuse it with "text": "REFUSE: <reason>" and "edits": []).')
            res['flags'] = ['wrong_answer_kind']
            res['chars'] = len(a.get('text') or '')
            continue
        res['chars'] = edit_chars(a)
        text, flag, msg = apply_edits(unit['seed'], edits)
        if flag:
            res['error'] = msg
            res['flags'] = [flag]
            continue
        model, ctx = parse(text, unit)
        if ctx.errors:
            res['error'] = ctx.error_text()
            res['flags'] = sorted(ctx.flags)
            continue
        res['valid'] = True
        if text == unit['seed']:
            res['flags'] = ['no_change']
            res['detail'] = 'the edits left the file unchanged.'
            continue
        gtext, gflag, _ = apply_edits(unit['seed'], g['edits'])
        want, wctx = parse(gtext, unit)
        if gflag or wctx.errors:
            raise RuntimeError('gold answer for %s is broken: %s' % (tid, wctx.error_text() if wctx.errors else gflag))
        if semantic(model) == semantic(want):
            res['landed'] = True
        else:
            res['flags'] = ['not_landed']
            res['detail'] = first_diff(semantic(model), semantic(want))
    return results


def main():
    if len(sys.argv) != 3:
        print('usage: python3 score.py <unit_id> <answers.json>', file=sys.stderr)
        sys.exit(2)
    answers = json.load(open(sys.argv[2], encoding='utf-8'))
    print(json.dumps({'results': score_answer(sys.argv[1], answers)}, ensure_ascii=False, indent=1))


if __name__ == '__main__':
    main()
