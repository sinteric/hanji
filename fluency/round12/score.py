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

PRESETS = frozenset((
    "line", "lineInv", "triangle", "rtTriangle", "rect", "diamond", "parallelogram", "trapezoid",
    "nonIsoscelesTrapezoid", "pentagon", "hexagon", "heptagon", "octagon", "decagon", "dodecagon", "star4", "star5",
    "star6", "star7", "star8", "star10", "star12", "star16", "star24", "star32", "roundRect", "round1Rect",
    "round2SameRect", "round2DiagRect", "snipRoundRect", "snip1Rect", "snip2SameRect", "snip2DiagRect", "plaque",
    "ellipse", "teardrop", "homePlate", "chevron", "pieWedge", "pie", "blockArc", "donut", "noSmoking", "rightArrow",
    "leftArrow", "upArrow", "downArrow", "stripedRightArrow", "notchedRightArrow", "bentUpArrow", "leftRightArrow",
    "upDownArrow", "leftUpArrow", "leftRightUpArrow", "quadArrow", "leftArrowCallout", "rightArrowCallout",
    "upArrowCallout", "downArrowCallout", "leftRightArrowCallout", "upDownArrowCallout", "quadArrowCallout",
    "bentArrow", "uturnArrow", "circularArrow", "leftCircularArrow", "leftRightCircularArrow", "curvedRightArrow",
    "curvedLeftArrow", "curvedUpArrow", "curvedDownArrow", "swooshArrow", "cube", "can", "lightningBolt", "heart",
    "sun", "moon", "smileyFace", "irregularSeal1", "irregularSeal2", "foldedCorner", "bevel", "frame", "halfFrame",
    "corner", "diagStripe", "chord", "arc", "leftBracket", "rightBracket", "leftBrace", "rightBrace", "bracketPair",
    "bracePair", "straightConnector1", "bentConnector2", "bentConnector3", "bentConnector4", "bentConnector5",
    "curvedConnector2", "curvedConnector3", "curvedConnector4", "curvedConnector5", "callout1", "callout2",
    "callout3", "accentCallout1", "accentCallout2", "accentCallout3", "borderCallout1", "borderCallout2",
    "borderCallout3", "accentBorderCallout1", "accentBorderCallout2", "accentBorderCallout3", "wedgeRectCallout",
    "wedgeRoundRectCallout", "wedgeEllipseCallout", "cloudCallout", "cloud", "ribbon", "ribbon2", "ellipseRibbon",
    "ellipseRibbon2", "leftRightRibbon", "verticalScroll", "horizontalScroll", "wave", "doubleWave", "plus",
    "flowChartProcess", "flowChartDecision", "flowChartInputOutput", "flowChartPredefinedProcess",
    "flowChartInternalStorage", "flowChartDocument", "flowChartMultidocument", "flowChartTerminator",
    "flowChartPreparation", "flowChartManualInput", "flowChartManualOperation", "flowChartConnector",
    "flowChartPunchedCard", "flowChartPunchedTape", "flowChartSummingJunction", "flowChartOr", "flowChartCollate",
    "flowChartSort", "flowChartExtract", "flowChartMerge", "flowChartOfflineStorage", "flowChartOnlineStorage",
    "flowChartMagneticTape", "flowChartMagneticDisk", "flowChartMagneticDrum", "flowChartDisplay", "flowChartDelay",
    "flowChartAlternateProcess", "flowChartOffpageConnector", "actionButtonBlank", "actionButtonHome",
    "actionButtonHelp", "actionButtonInformation", "actionButtonForwardNext", "actionButtonBackPrevious",
    "actionButtonEnd", "actionButtonBeginning", "actionButtonReturn", "actionButtonDocument", "actionButtonSound",
    "actionButtonMovie", "gear6", "gear9", "funnel", "mathPlus", "mathMinus", "mathMultiply", "mathDivide",
    "mathEqual", "mathNotEqual", "cornerTabs", "squareTabs", "plaqueTabs", "chartX", "chartStar", "chartPlus",
))

KEYS = {'A': ('name', 'anchor', 'src', 'crop', 'mask', 'alt'), 'B': ('name', 'anchor', 'crop', 'mask')}
FORM = {'A': '<picture name="…" anchor="E9:G14" src="media/image1.png" crop="l t r b" mask="…" alt="…"/>',
        'B': '![alt](media/image1.png){name=… anchor=E9:G14 crop="l t r b" mask=…}'}
ATTR_AT = re.compile(r'\s*([A-Za-z][\w-]*)\s*=\s*(?:"([^"]*)"|([^\s"]+))')
PIC_A = re.compile(r'^<\s*picture\b(.*?)(/?)\s*>$')
ANCHOR = re.compile(r'^\$?([A-Za-z]{1,3})\$?(\d+):\$?([A-Za-z]{1,3})\$?(\d+)$')
CROP_NUM = re.compile(r'^-?\d+(\.\d0*)?$')
SHEET_TAGS = ('sheet', 'format', 'table', 'merge', 'note', 'hyperlink', 'validation', 'conditional-format',
              'shape', 'group', 'keep', 'data', 'chart')
DRAWING = ('<shape', '<chart', '<keep', '<group', '</group')
SYNTAX_FLAGS = ('wrong_syntax', 'bad_anchor', 'unknown_src', 'bad_crop', 'bad_mask', 'changed_name',
                'invented_name', 'stray_attr', 'quote_break', 'missing_attr', 'outside_sheet', 'unknown_tag',
                'stray_row')


class Ctx:
    def __init__(self, unit):
        self.unit = unit
        self.cand = unit['candidate']
        self.images = list(unit['images'])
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


def enc_a(v):
    return v.replace('&', '&amp;').replace('"', '&quot;')


def dec_a(v):
    return v.replace('&quot;', '"').replace('&#10;', '\n').replace('&amp;', '&')


def enc_alt_b(v):
    return v.replace('[', '\\[').replace(']', '\\]')


def dec_alt_b(v):
    return v.replace('\\[', '[').replace('\\]', ']')


def q_b(v):
    return '"%s"' % v if (v == '' or re.search(r'[\s"{}]', v)) else v


def scan_attrs(body):
    out = []
    pos = 0
    while True:
        m = ATTR_AT.match(body, pos)
        if not m:
            break
        out.append((m.group(1), m.group(2) if m.group(2) is not None else m.group(3)))
        pos = m.end()
    return out, body[pos:].strip()


def take_attrs(pairs, ln, ctx):
    keys = KEYS[ctx.cand]
    out = {}
    for k, v in pairs:
        if k in out:
            ctx.add('stray_attr', ln, 1, '%s is written twice. A picture is %s.' % (k, FORM[ctx.cand]))
            continue
        if k not in keys:
            if ctx.cand == 'B' and k in ('src', 'alt'):
                msg = '%s is not written in the braces: the alt text goes in [ ] and the image in ( ).' % k
            else:
                msg = '"%s" is not a picture attribute; they are %s.' % (k, ', '.join(keys))
            ctx.add('stray_attr', ln, 1, msg)
            continue
        out[k] = v
    return out


def pic_a(st, ln, ctx):
    m = PIC_A.match(st)
    if not m:
        ctx.add('wrong_syntax', ln, 1, 'a picture is one tag on its own line: %s' % FORM['A'])
        return None
    if m.group(2) != '/':
        ctx.add('wrong_syntax', ln, 1, 'a picture is one tag closed by />: %s' % FORM['A'])
    body = m.group(1)
    pairs, rest = scan_attrs(body)
    if rest:
        qm = re.search(r'\balt\s*=\s*"(.*)"\s*$', body)
        if qm and '"' in qm.group(1):
            ctx.add('quote_break', ln, 1, 'the alt text holds a " that ends the value early: inside a value, " is '
                                          'written &quot;.')
        else:
            ctx.add('stray_attr', ln, 1, '"%s" is not a key="value" pair. A picture is %s.' % (rest[:40], FORM['A']))
        return None
    attrs = take_attrs(pairs, ln, ctx)
    p = {k: attrs.get(k) for k in KEYS['A']}
    for k in ('name', 'alt'):
        if p[k] is not None:
            p[k] = dec_a(p[k])
    return p


def pic_b(st, ln, ctx):
    n = len(st)
    i = 2
    while i < n:
        if st[i] == '\\' and i + 1 < n:
            i += 2
            continue
        if st[i] == ']':
            break
        i += 1
    if i >= n:
        ctx.add('wrong_syntax', ln, 1, 'the alt text is not closed by ]. A picture is %s.' % FORM['B'])
        return None
    alt_raw = st[2:i]
    i += 1
    if i >= n or st[i] != '(':
        if '](' in st[i:]:
            ctx.add('quote_break', ln, 1, 'the alt text holds a ] that ends it early: in the alt text, [ and ] are '
                                          'written \\[ and \\].')
        else:
            ctx.add('wrong_syntax', ln, 1, 'the image follows the alt text in ( ). A picture is %s.' % FORM['B'])
        return None
    j = st.find(')', i + 1)
    if j < 0:
        ctx.add('wrong_syntax', ln, 1, 'the image is not closed by ). A picture is %s.' % FORM['B'])
        return None
    src = st[i + 1:j]
    k = j + 1
    if k >= n or st[k] != '{':
        if '){' in st[k:] or ')' in st[k:].split('{')[0]:
            ctx.add('quote_break', ln, 1, 'the image holds a ) that ends it early.')
        elif st[k:].lstrip().startswith('{'):
            ctx.add('wrong_syntax', ln, 1, 'the braces follow the image with no space. A picture is %s.' % FORM['B'])
        else:
            ctx.add('wrong_syntax', ln, 1, 'a picture has its name and anchor in braces right after the image. A '
                                           'picture is %s.' % FORM['B'])
        return None
    if not st.endswith('}'):
        ctx.add('wrong_syntax', ln, 1, 'nothing follows the braces on a picture\'s line. A picture is %s.' % FORM['B'])
        return None
    inner = st[k + 1:-1]
    if '{' in inner or '}' in inner:
        ctx.add('wrong_syntax', ln, 1, 'a picture has one pair of braces. A picture is %s.' % FORM['B'])
        return None
    pairs, rest = scan_attrs(inner)
    if rest:
        ctx.add('stray_attr', ln, 1, '"%s" is not a key=value pair (a value with a space is quoted). A picture is '
                                     '%s.' % (rest[:40], FORM['B']))
        return None
    attrs = take_attrs(pairs, ln, ctx)
    p = {k: attrs.get(k) for k in KEYS['A']}
    p['src'] = src.strip()
    p['alt'] = dec_alt_b(alt_raw)
    if p['alt'] == '':
        p['alt'] = None
    return p


def check_pic(p, ln, ctx, sheet):
    if sheet is None:
        ctx.add('outside_sheet', ln, 1, 'a picture is written inside the <sheet> block it is drawn on.')
    for k in ('name', 'anchor', 'src'):
        if not (p.get(k) or '').strip():
            ctx.add('missing_attr', ln, 1, 'a picture has a %s. A picture is %s.' % (k, FORM[ctx.cand]))
    a = (p.get('anchor') or '').strip()
    if a:
        m = ANCHOR.match(a)
        bad = not m
        if m:
            c1, r1, c2, r2_ = col_num(m.group(1)), int(m.group(2)), col_num(m.group(3)), int(m.group(4))
            bad = r1 < 1 or r2_ < 1 or c1 > c2 or r1 > r2_
        if bad:
            ctx.add('bad_anchor', ln, 1, 'anchor="%s": the top-left cell, a colon and the bottom-right cell, such as '
                                         'E9:G14, with no sheet name.' % a)
    s = (p.get('src') or '').strip()
    if s and s not in ctx.images:
        ctx.add('unknown_src', ln, 1, 'src="%s" is not one of the file\'s images; they are %s.'
                % (s, ', '.join(ctx.images)))
    c = p.get('crop')
    if c is not None:
        parts = c.split()
        ok = len(parts) == 4 and all(CROP_NUM.match(x) for x in parts)
        if ok:
            l, t, r, b = (float(x) for x in parts)
            ok = l + r < 100 and t + b < 100
        if not ok:
            ctx.add('bad_crop', ln, 1, 'crop="%s": four numbers, the percent cut off the left, top, right and '
                                       'bottom, at most one decimal each, left and right (and top and bottom) together '
                                       'under 100.' % c)
    mk = p.get('mask')
    if mk is not None and mk not in PRESETS:
        ctx.add('bad_mask', ln, 1, 'mask=%s is not a DrawingML preset shape name (ellipse, roundRect, hexagon, …).' % mk)


def col_num(c):
    n = 0
    for ch in c.upper():
        n = n * 26 + ord(ch) - 64
    return n


def render_pic(p, cand):
    if cand == 'A':
        out = '<picture name="%s" anchor="%s" src="%s"' % (enc_a(p['name']), p['anchor'], p['src'])
        if p.get('crop') is not None:
            out += ' crop="%s"' % p['crop']
        if p.get('mask') is not None:
            out += ' mask="%s"' % p['mask']
        if p.get('alt') is not None:
            out += ' alt="%s"' % enc_a(p['alt'])
        return out + '/>'
    attrs = ['name=%s' % q_b(p['name']), 'anchor=%s' % q_b(p['anchor'])]
    if p.get('crop') is not None:
        attrs.append('crop=%s' % q_b(p['crop']))
    if p.get('mask') is not None:
        attrs.append('mask=%s' % q_b(p['mask']))
    return '![%s](%s){%s}' % (enc_alt_b(p.get('alt') or ''), p['src'], ' '.join(attrs))


def render(model, cand):
    out = ['---'] + model['fm'] + ['---']
    for it in model['items']:
        out.append(it[1] if it[0] == 'raw' else render_pic(it[1], cand))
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
    sheet = None
    i = end + 1
    while i < len(lines):
        ln, s = i + 1, lines[i].rstrip()
        st = s.strip()
        if st.startswith('<table') or st.startswith('<data'):
            close = '</table>' if st.startswith('<table') else '</data>'
            j = block_end(lines, i, close)
            for k in range(i, j):
                items.append(('raw', lines[k].rstrip()))
            i = j
            continue
        is_a = re.match(r'<\s*picture\b', st) is not None
        is_b = st.startswith('![')
        if is_a or is_b:
            if (is_a and ctx.cand == 'B') or (is_b and ctx.cand == 'A'):
                ctx.add('wrong_syntax', ln, 1, 'a picture is written %s.' % FORM[ctx.cand])
                items.append(('raw', s))
                i += 1
                continue
            p = pic_a(st, ln, ctx) if is_a else pic_b(st, ln, ctx)
            if p is None:
                items.append(('raw', s))
            else:
                check_pic(p, ln, ctx, sheet)
                items.append(('pic', p))
            i += 1
            continue
        if st.startswith('|'):
            ctx.add('stray_row', ln, 1, 'a table row outside a table.')
        elif st.startswith('<sheet'):
            m = re.match(r'^<sheet\s+name="([^"]*)"', st)
            sheet = m.group(1) if m else ''
        elif st == '</sheet>':
            sheet = None
        elif st.startswith('<'):
            tm = re.match(r'<\s*/?\s*([A-Za-z][\w-]*)', st)
            if not tm or tm.group(1) not in SHEET_TAGS:
                ctx.add('unknown_tag', ln, 1, 'unknown tag: %s' % st[:40])
        elif '![' in st and ctx.cand == 'A':
            ctx.add('wrong_syntax', ln, 1, 'a picture is written %s.' % FORM['A'])
        items.append(('raw', s))
        i += 1
    return {'fm': fm, 'items': items}, ctx


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


def norm_crop(c):
    if c is None:
        return None
    try:
        v = [round(float(x), 1) for x in c.split()]
    except ValueError:
        return ws(c)
    return None if all(x == 0 for x in v) else v


def sem_pic(p, sheet):
    mask = p.get('mask')
    return {'sheet': sheet, 'name': ws(p.get('name')), 'anchor': (p.get('anchor') or '').replace('$', '').upper(),
            'src': ws(p.get('src')), 'crop': norm_crop(p.get('crop')), 'mask': None if mask in (None, 'rect') else mask,
            'alt': ws(p.get('alt')) or None}


def semantic(model):
    sections = []
    cur = {'sheet': None, 'lines': [], 'drawings': []}
    sheet = None

    def close():
        if cur['lines'] or cur['drawings']:
            cur['drawings'].sort(key=lambda d: json.dumps(d, ensure_ascii=False, sort_keys=True))
            sections.append(dict(cur))

    for it in model['items']:
        if it[0] == 'pic':
            cur['drawings'].append(['pic', sem_pic(it[1], sheet)])
            continue
        st = it[1].strip()
        if not st:
            continue
        if st.startswith('<sheet'):
            close()
            m = re.match(r'^<sheet\s+name="([^"]*)"', st)
            sheet = m.group(1) if m else ''
            cur = {'sheet': sheet, 'lines': [], 'drawings': []}
        if st.startswith(DRAWING):
            cur['drawings'].append(['raw', ws(st)])
        else:
            cur['lines'].append(ws(st))
        if st == '</sheet>':
            close()
            sheet = None
            cur = {'sheet': None, 'lines': [], 'drawings': []}
    close()
    return {'fm': [ws(l) for l in model['fm']], 'sections': sections}


def pics_of(sem):
    return [d[1] for s in sem['sections'] for d in s['drawings'] if d[0] == 'pic']


def others_of(sem):
    return [[s['sheet'], s['lines'], [d for d in s['drawings'] if d[0] != 'pic']] for s in sem['sections']]


def pair(xs, ys):
    free_x = list(range(len(xs)))
    free_y = list(range(len(ys)))
    pairs = []
    keys = (lambda p: (p['sheet'], p['name']), lambda p: (p['sheet'], p['src'], p['anchor']),
            lambda p: (p['sheet'], p['src']))
    for key in keys:
        for xi in list(free_x):
            for yi in free_y:
                if key(xs[xi]) == key(ys[yi]):
                    pairs.append((xi, yi))
                    free_x.remove(xi)
                    free_y.remove(yi)
                    break
    return pairs, free_x, free_y


def content_flags(ans, gold, seed):
    flags = set()
    a_p, g_p, s_p = pics_of(ans), pics_of(gold), pics_of(seed)
    gs, _, _ = pair(g_p, s_p)
    existing = {gi for gi, _ in gs}
    target = {gi for gi in range(len(g_p)) if gi not in existing}
    target |= {gi for gi, si in gs if g_p[gi] != s_p[si]}
    seed_names = {p['name'] for p in s_p}
    gold_names = {p['name'] for p in g_p}
    ag, extra, missing = pair(a_p, g_p)
    for ai, gi in ag:
        a, g = a_p[ai], g_p[gi]
        if a['name'] != g['name']:
            flags.add('changed_name' if gi in existing else 'invented_name')
        if {k: v for k, v in a.items() if k != 'name'} != {k: v for k, v in g.items() if k != 'name'}:
            flags.add('wrong_value' if gi in target else 'other_changed')
    for ai in extra:
        name = a_p[ai]['name']
        flags.add('invented_name' if name not in seed_names and name not in gold_names else 'other_changed')
    for gi in missing:
        flags.add('wrong_value' if gi in target else 'other_changed')
    if others_of(ans) != others_of(gold) or ans['fm'] != gold['fm']:
        flags.add('other_changed')
    return sorted(flags)


def pic_detail(ans, gold):
    a_p, g_p = pics_of(ans), pics_of(gold)
    ag, extra, missing = pair(a_p, g_p)
    out = []
    for ai, gi in ag:
        a, g = a_p[ai], g_p[gi]
        for k in ('name', 'anchor', 'src', 'crop', 'mask', 'alt'):
            if a[k] != g[k]:
                out.append('%s %s: got %s, want %s' % (g['name'], k, json.dumps(a[k], ensure_ascii=False),
                                                     json.dumps(g[k], ensure_ascii=False)))
    out += ['extra picture %s' % a_p[ai]['name'] for ai in extra]
    out += ['missing picture %s' % g_p[gi]['name'] for gi in missing]
    if not out:
        out.append(first_diff(ans, gold))
    return '; '.join(out)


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
    s = ntext(s).replace('&quot;', '').replace('\\[', '[').replace('\\]', ']')
    for ch in '`"\'$':
        s = s.replace(ch, '')
    return s.replace(' ', '').lower()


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


def answer_text(a, seed):
    edits = a.get('edits')
    if isinstance(edits, list) and edits:
        return apply_edits(seed, edits)
    t = a.get('text')
    if isinstance(t, str) and t.lstrip().startswith('---'):
        return t, None, ''
    if isinstance(edits, list):
        return apply_edits(seed, edits)
    return None, 'wrong_answer_kind', ('this task is answered with "edits", a list of {"old", "new"} pairs (or '
                                       'refused with "text": "REFUSE: <reason>" and "edits": []).')


def score_task(unit, task, g, a):
    tid = task['task_id']
    res = {'task_id': tid, 'valid': False, 'landed': False, 'error': '', 'chars': 0, 'flags': [], 'detail': ''}
    if a is None:
        res['error'] = 'no answer for this task.'
        res['flags'] = ['missing_answer']
        return res
    if is_refusal(a):
        res['chars'] = len(a['text'])
        if a.get('edits'):
            res['error'] = 'a refusal is "text": "REFUSE: <reason>" with "edits": []; this answer has both.'
            res['flags'] = ['bad_refusal']
            return res
        res['valid'] = True
        if is_refusal(g):
            res['landed'] = True
        else:
            res['flags'] = ['wrong_refusal']
            res['detail'] = 'refused a task that can be done with this file\'s syntax.'
        return res
    if is_refusal(g):
        res['flags'] = ['not_refused']
        res['detail'] = 'this task cannot be done; the answer should be REFUSE: …'
        res['chars'] = edit_chars(a)
        text, flag, _ = answer_text(a, unit['seed'])
        if not flag and text is not None:
            _, ctx = parse(text, unit)
            res['flags'] += sorted(ctx.flags)
        return res
    if task['kind'] == 'read':
        t = a.get('text')
        res['chars'] = len(t or '')
        if not isinstance(t, str) or not t.strip().upper().startswith('ANSWER:'):
            res['error'] = 'a read answer is `ANSWER: …`.'
            res['flags'] = ['wrong_answer_kind']
            return res
        res['valid'] = True
        if read_ok(t, task['expect']):
            res['landed'] = True
        else:
            res['flags'] = ['not_landed']
            res['detail'] = 'got %s, want %s' % (ntext(t)[:120], ntext(task['expect'])[:120])
        return res
    res['chars'] = edit_chars(a)
    text, flag, msg = answer_text(a, unit['seed'])
    if flag:
        res['error'] = msg
        res['flags'] = [flag]
        return res
    model, ctx = parse(text, unit)
    if ctx.errors:
        res['error'] = ctx.error_text()
        res['flags'] = sorted(ctx.flags)
        return res
    res['valid'] = True
    if text == unit['seed']:
        res['flags'] = ['no_change']
        res['detail'] = 'the edits left the file unchanged.'
        return res
    gtext, gflag, _ = apply_edits(unit['seed'], g['edits'])
    want, wctx = parse(gtext, unit)
    if gflag or wctx.errors:
        raise RuntimeError('gold answer for %s is broken: %s' % (tid, wctx.error_text() if wctx.errors else gflag))
    got_s, want_s = semantic(model), semantic(want)
    if got_s == want_s:
        res['landed'] = True
        return res
    seed_s = semantic(parse(unit['seed'], unit)[0])
    res['flags'] = ['brief_unmet' if task['kind'] == 'write' else 'not_landed'] + content_flags(got_s, want_s, seed_s)
    res['detail'] = pic_detail(got_s, want_s)
    return res


def score_unit(unit, gold, answers):
    by_id = {a['task_id']: a for a in answers.get('answers', []) if isinstance(a, dict) and 'task_id' in a}
    return [score_task(unit, t, gold[t['task_id']], by_id.get(t['task_id'])) for t in unit['tasks']]


def score_answer(unit_id, answers):
    return score_unit(load_unit(unit_id), load_gold(unit_id), answers)


def main():
    if len(sys.argv) != 3:
        print('usage: python3 score.py <unit_id> <answers.json>', file=sys.stderr)
        sys.exit(2)
    with open(sys.argv[2], encoding='utf-8') as f:
        answers = json.load(f)
    print(json.dumps({'results': score_answer(sys.argv[1], answers)}, ensure_ascii=False, indent=1))


if __name__ == '__main__':
    main()
