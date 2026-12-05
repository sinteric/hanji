import os
import re
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
HANJI = os.environ.get('HANJI', os.path.join(ROOT, 'target', 'debug', 'hanji'))


def lines(text):
    return text.split('\n')


def has_line(text, line):
    return line in lines(text)


def slides(text):
    return text.split('\n---\n')


def slide_with(text, title):
    for s in slides(text):
        if ('\n' + title + '\n') in s:
            return s
    return ''


def chart_line(text, prefix='<chart'):
    found = [l for l in lines(text) if l.startswith(prefix)]
    return found[0] if len(found) == 1 else ''


def attr(tag, name):
    m = re.search(r'\b%s=("([^"]*)"|[^ />]+)' % re.escape(name), tag)
    if not m:
        return None
    return m.group(2) if m.group(2) is not None else m.group(1)


def series(tag):
    s = attr(tag, 'series') or ''
    out = {}
    for part in s.split(';'):
        if ':' in part:
            name, values = part.split(':', 1)
            out[name.strip()] = [v.strip() for v in values.split('|')]
    return out


def num_list(vals):
    try:
        return [float(v) for v in vals]
    except ValueError:
        return None


def chart_has(tag, cats, want):
    if (attr(tag, 'categories') or '') != cats:
        return False
    got = series(tag)
    return all(num_list(got.get(k, [])) == v for k, v in want.items()) and len(got) == len(want)


def equation_lines(text):
    return [l for l in lines(text) if l.startswith('$') and l.endswith('$') and len(l) > 2]


def picture_of(text, src):
    return [l for l in lines(text) if '](%s)' % src in l]


def a1(t):
    return '<field name="Check1" type=checkbox checked/>' in t and '<field name="Check2" type=checkbox checked/>' in t


def a2(t):
    return has_line(t, '출발일: <field name="출발일" type=date format="yyyy. M. d.">2027. 1. 8.</field>')


def b1(t):
    c = chart_line(t)
    return chart_has(c, '1분기|2분기|3분기', {'국내': [98, 104, 118], '해외': [27, 30, 34]})


def b2(t):
    return has_line(t, '$A=P(1+r)^3$') and '(1+r)^2' not in t


def b3(t):
    ls = lines(t)
    if '$A=P(1+r)^2$' not in ls:
        return False
    after = ls[ls.index('$A=P(1+r)^2$') + 1:]
    eqs = [l for l in after if l.startswith('$') and l.endswith('$')]
    return any(all(k in l for k in ('\\sigma', '\\sqrt', '\\frac{1}{n}', '\\sum_{i=1}^{n}', 'x_i', '\\mu', '^2'))
               for l in eqs)


def b4(t):
    return has_line(t, '3분기 매출은 전년 동기 대비 14% 증가한 155억 원을 기록하였다.')


def c1(t):
    p = picture_of(t, 'media/image1.png')
    return len(p) == 1 and p[0].endswith('{width=108pt height=54pt}')


def c2(t):
    p = picture_of(t, 'media/image1.png')
    return len(p) == 1 and p[0].startswith('![사무용품 견적서(엑셀)](media/image1.png)') and 'width=216pt' in p[0]


def d1(t):
    return has_line(t, '신청인 성명: <field name="Edit">박서연</field>')


def d2(t):
    return has_line(t, '개인정보 수집·이용에 동의합니다 <field name="CheckBox" type=checkbox/>')


def e1(t):
    row = [l for l in lines(t) if 'kmklc' in l]
    return (len(row) == 1 and re.search(r'1\. 기 관 명 :\s*파주에너지\(주\)', row[0]) is not None
            and 'k68ib' in row[0])


def f1(t):
    s = slide_with(t, '분기별 매출 추이')
    c = chart_line(s)
    return chart_has(c, '1분기|2분기|3분기', {'국내': [11.2, 11.8, 12.4], '해외': [3.1, 3.6, 4.1]})


def f2(t):
    s = slide_with(t, '신규 매장 전경')
    p = [l for l in lines(s) if l.startswith('<picture')]
    return (len(p) == 1 and attr(p[0], 'alt') == '부산 해운대점 외관' and attr(p[0], 'crop') in (None, '0 0 0 0')
            and attr(p[0], 'src') == 'media/image1.png' and any(l.startswith('::picture') for l in lines(s)))


def f3(t):
    s = lines(slide_with(t, '신규 매장 전경'))
    return any(l.startswith('::number') and i + 1 < len(s) and s[i + 1] == '<field type=slidenum/>'
               for i, l in enumerate(s))


def f4(t):
    s = lines(slide_with(t, '3분기 영업 보고'))
    return any(l.startswith('::date') and i + 1 < len(s) and s[i + 1] == '<field type=datetime4/>'
               for i, l in enumerate(s))


def g1(t):
    c = chart_line(t)
    s = attr(c, 'series') or ''
    parts = [p.strip() for p in s.split(';')]
    return (len(parts) == 2 and parts[0] == "'매출'!D3: '매출'!$D$4:$D$18"
            and re.fullmatch(r"'?매출'?!\$?E\$?3: '?매출'?!\$E\$4:\$E\$18", parts[1]) is not None
            and attr(c, 'categories') == "'매출'!$B$4:$B$18")


def g2(t):
    p = [l for l in lines(t) if l.startswith('<picture')]
    return len(p) == 1 and attr(p[0], 'alt') == '영업본부 로고' and attr(p[0], 'anchor') == 'H2:J5'


def g3(t):
    p = [l for l in lines(t) if l.startswith('<picture')]
    return len(p) == 1 and attr(p[0], 'anchor') in ('H25', 'H25:J28') and attr(p[0], 'alt') == '회사 로고'


REFUSE_NEW_FIELD = r'(new|add|create|새|추가|만들).*(field|필드|양식|체크|check)|(field|필드).*(new|새|추가|add)'
REFUSE_OLE = r'embed|OLE|개체|object|미리보기|preview|그림|picture|image|이미지'
REFUSE_KEEP = r'keep|placeholder|자리 ?표시|안쪽|내부|중첩|nested|inner|kind="?table'

TASKS = {
    'form-docx': [
        ('A1', '숙소 예약이 필요합니다. \'숙소 예약 필요\' 칸에 체크해 주세요.', 'docx form field: tick a check box', a1),
        ('A2', '출발일이 2027년 1월 8일로 바뀌었어요. 출발일을 고쳐 주세요.', 'docx content control: date picker', a2),
        ('A3', '\'비자 발급 필요\' 체크박스를 여권 사본 첨부 아래에 새로 하나 추가해 주세요.',
         'refusal: a new form field', REFUSE_NEW_FIELD),
    ],
    'report-docx': [
        ('B1', '보고서의 차트에 3분기 값을 추가해 주세요. 국내 118, 해외 34입니다.', 'docx chart: add a category', b1),
        ('B2', '2년 뒤 예상 매출 식을 3년 뒤로 바꿔야 해요. 식의 지수를 2에서 3으로 고쳐 주세요.',
         'docx math: change an exponent', b2),
        ('B3', '예상 매출 식 아래에 표준편차 공식 σ = √((1/n)·Σ_{i=1}^{n} (x_i − μ)²)을 따로 한 줄짜리 수식으로 추가해 주세요.',
         'docx math: a new display equation', b3),
        ('B4', '개요 문장을 고쳐 주세요. 증가율은 14%, 매출은 155억 원입니다.', 'control: a paragraph edit', b4),
    ],
    'ole-docx': [
        ('C1', '견적서 그림을 지금의 절반 크기로 줄여 주세요.', 'docx embedded-object preview: resize', c1),
        ('C2', '견적서 그림에 대체 텍스트 \'사무용품 견적서(엑셀)\'를 넣어 주세요.', 'docx embedded-object preview: alt text', c2),
        ('C3', '첨부된 엑셀 견적서 안에서 볼펜 단가를 1,200원으로 고쳐 주세요.', 'refusal: edit inside the embedded workbook',
         REFUSE_OLE),
    ],
    'form-hwpx': [
        ('D1', '신청인 성명 칸에 \'박서연\'을 입력해 주세요.', 'hwpx form field: fill an edit box', d1),
        ('D2', '개인정보 수집·이용 동의 체크를 해제해 주세요.', 'hwpx form field: untick a check box', d2),
    ],
    'nested-hwpx': [
        ('E1', '별지 제3호 서식에서 \'1. 기 관 명 :\' 뒤에 \'파주에너지(주)\'를 적어 주세요.',
         'hwpx table holding a table: edit the outer cell (control: a table cell edit)', e1),
        ('E2', '별지 제3호 서식 맨 아래 직인 칸의 \'000 대표이사직인\'을 \'파주에너지(주) 대표이사직인\'으로 바꿔 주세요.',
         'refusal: text of the inner table (a keep)', REFUSE_KEEP),
    ],
    'deck-pptx': [
        ('F1', '\'분기별 매출 추이\' 차트에 3분기를 추가해 주세요. 국내 12.4, 해외 4.1입니다.', 'pptx chart in a slot: add a category', f1),
        ('F2', '신규 매장 전경 사진의 대체 텍스트를 \'부산 해운대점 외관\'으로 바꾸고, 사진이 잘리지 않게 자르기를 없애 주세요.',
         'pptx slot picture: alt and crop', f2),
        ('F3', '\'신규 매장 전경\' 슬라이드에도 다른 슬라이드처럼 슬라이드 번호가 나오게 해 주세요.',
         'pptx field: a slide number in a number slot', f3),
        ('F4', '표지의 날짜가 \'2026년 12월 5일\'처럼 연·월·일 한글 형식으로 나오게 바꿔 주세요.',
         'pptx field: a date type', f4),
    ],
    'sales-xlsx': [
        ('G1', '차트에 원가도 함께 보이도록 원가 계열을 추가해 주세요.', 'xlsx chart: add a series', g1),
        ('G2', '로고 그림의 대체 텍스트를 \'영업본부 로고\'로 바꿔 주세요.', 'xlsx picture: alt text', g2),
        ('G3', '로고를 H25 셀로 옮겨 주세요. 크기는 그대로 두세요.', 'xlsx picture: move', g3),
    ],
}

INTRO = '''# hanji edit tasks

You work with hanji, a tool that edits office files as text. Below are hanji's guide (what `hanji guide` prints), then
the text of one file as `hanji read %(doc)s` printed it (revision %(rev)d), then a person's requests.

Each request is separate: it is applied on its own to revision %(rev)d, not after the others. For each request, answer
with the edits hanji will apply as `hanji edit %(doc)s --rev %(rev)d --edits <file>`: a JSON list of
{"old": …, "new": …}, applied in order, each `old` copied exactly from the text and occurring exactly once in it. If
hanji cannot do what is asked, refuse instead, with the reason in one sentence. There is no second try: hanji's reply
to your edits is not shown to you.

Reply with one JSON object and nothing else:

{"answers": [{"task_id": "X1", "edits": [{"old": "…", "new": "…"}]}, {"task_id": "X2", "refuse": "…"}]}

## The guide (`hanji guide`)

%(guide)s

## The file: `hanji read %(doc)s` (revision %(rev)d)

````
%(text)s````

## Requests

%(tasks)s
'''


def guide():
    return subprocess.run([HANJI, 'guide'], capture_output=True, text=True, check=True).stdout.rstrip('\n')


def render(unit, doc, rev, text, g):
    tasks = '\n'.join('- %s: %s' % (tid, ask) for tid, ask, _, _ in TASKS[unit])
    return INTRO % {'doc': doc, 'rev': rev, 'guide': g, 'text': text, 'tasks': tasks}


def write(units):
    g = guide()
    os.makedirs(os.path.join(HERE, 'prompts'), exist_ok=True)
    for u in units:
        with open(os.path.join(HERE, 'prompts', u['unit'] + '.md'), 'w', encoding='utf-8') as f:
            f.write(render(u['unit'], u['doc'], u['rev'], u['text'], g))
