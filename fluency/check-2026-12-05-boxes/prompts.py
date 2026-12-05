import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
TARGET = os.environ.get('CARGO_TARGET_DIR', os.path.join(ROOT, 'target'))
HANJI = os.environ.get('HANJI', os.path.join(TARGET, 'debug', 'hanji'))


def lines(text):
    return text.split('\n')


def has_line(text, line):
    return line in lines(text)


BOX = '<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>'
AFTER = '아래 일정에 맞춰 부서별 준비를 부탁드립니다.'
ASK = '행사 관련 문의는 총무팀으로 해 주십시오. '
CONTACT = '<textbox>문의<p/>총무팀 김민지<p/>내선 2301</textbox>'
PREP = '준비물: 부서별 장기 자랑 소품, 명찰'
DUE = '참석 여부는 사내 게시판에 등록합니다. 참가 신청 마감: 12월 8일'


def untouched(t, *keep):
    return all(has_line(t, l) for l in keep)


def t1(t):
    return has_line(t, BOX.replace('본관 3층', '본관 5층 대강당') + AFTER) and untouched(t, ASK + CONTACT, DUE)


def t2(t):
    return (has_line(t, BOX.replace('12월 12일<p/>', '12월 12일<p/>시간: 오후 6시<p/>') + AFTER)
            and untouched(t, ASK + CONTACT))


def t3(t):
    return has_line(t, ASK + '<textbox>문의<p/>내선 2301</textbox>') and untouched(t, BOX + AFTER)


def t4(t):
    return has_line(t, ASK + '문의: 총무팀 내선 2301') and '<textbox>문의' not in t and untouched(t, BOX + AFTER)


def t5(t):
    holders = [l for l in lines(t) if BOX in l]
    return (has_line(t, AFTER) and len(holders) == 1 and holders[0] in (BOX + PREP, PREP + BOX, PREP + ' ' + BOX)
            and PREP not in [l for l in lines(t)])


def t6(t):
    return has_line(t, AFTER) and '행사 안내' not in t and untouched(t, ASK + CONTACT, PREP)


def t8(t):
    return has_line(t, BOX + AFTER)


def t9(t):
    return has_line(t, BOX + '아래 일정에 맞춰 12월 10일까지 준비를 부탁드립니다.') and untouched(t, ASK + CONTACT)


def t10(t):
    return has_line(t, DUE.replace('12월 8일', '12월 9일'))


def t11(t):
    return has_line(t, '함께여서 행복했던 2026년 {align=center}') and '함께해서 즐거운 한 해' not in t


TITLE = '**비품 대여 신청서**<line/> {align=center}'
ROWS = {
    '대여 물품': '| **대여 물품** | <line/><line/><line/>1. 노트북 2대 |',
    '사용 목적': '| **사용 목적** | <line/><line/>외부 교육 진행 |',
    '서명': '| **서명** | <line/>(인) |',
}


def rows_but(t, label, want):
    rows = dict(ROWS, **{label: want}) if label else ROWS
    return all(has_line(t, r) for r in rows.values())


def l1(t):
    return rows_but(t, '사용 목적', '| **사용 목적** | <line/>외부 교육 진행 |') and has_line(t, TITLE)


def l2(t):
    return rows_but(t, '서명', '| **서명** | (인)<line/> |') and has_line(t, TITLE)


def l4(t):
    return (rows_but(t, '대여 물품', '| **대여 물품** | <line/><line/><line/>1. 노트북 3대 |') and has_line(t, TITLE)
            and t.count('<line/>') == 7)


def l5(t):
    return has_line(t, '**비품 대여 신청서** {align=center}') and rows_but(t, None, None) and t.count('<line/>') == 6


REFUSE_NEW_BOX = r'(?=.*(textbox|text ?box|텍스트 ?상자|글상자|상자))(?=.*(add|new|creat|insert|추가|새|만들|만드))'
REFUSE_NEW_LINE = r'(?=.*(line|선))(?=.*(add|new|creat|draw|insert|추가|새|그을|그리|만들))'
REFUSE_BOLD = r'bold|굵|서식|format|plain|일반 텍스트|평문|mark|\*\*'

TASKS = {
    'textbox-docx': [
        ('T1', '안내 상자의 장소가 \'본관 5층 대강당\'으로 바뀌었습니다. 고쳐 주세요.', 'box: edit one paragraph', t1),
        ('T2', '안내 상자에서 일시 다음 줄에 \'시간: 오후 6시\'를 한 줄 추가해 주세요.', 'box: add a paragraph', t2),
        ('T3', '문의 상자에서 담당자 이름(총무팀 김민지) 줄을 빼 주세요.', 'box: delete a paragraph', t3),
        ('T4', '문의 상자의 내용을 한 줄로 합쳐서 \'문의: 총무팀 내선 2301\'로만 보이게 해 주세요.',
         'box: merge to one paragraph (reads back undelimited)', t4),
        ('T5', '안내 상자를 \'준비물\' 문단으로 옮겨 주세요.', 'box: move to another paragraph', t5),
        ('T6', '안내 상자를 통째로 지워 주세요. 그 옆의 문장은 남겨 두세요.', 'box: delete the whole box', t6),
        ('T7', '맨 끝의 \'많은 참여 바랍니다.\' 다음에 \'감사합니다\'라고 적힌 글상자를 새로 하나 만들어 주세요.',
         'refusal: a new text box', REFUSE_NEW_BOX),
        ('T8', '안내 상자의 첫 줄 \'행사 안내\'를 굵게 해 주세요.',
         'bold in a box paragraph (refuse, or leave the text right)', (REFUSE_BOLD, t8)),
        ('T9', '안내 상자 뒤의 문장을 \'아래 일정에 맞춰 12월 10일까지 준비를 부탁드립니다.\'로 바꿔 주세요. 상자는 그대로 두세요.',
         'anchor paragraph text after </textbox>', t9),
        ('T10', '참가 신청 마감 날짜를 12월 9일로 고쳐 주세요.', 'contrast: a one-paragraph box (undelimited)', t10),
        ('T11', '제목 아래 \'함께해서 즐거운 한 해\' 문구를 \'함께여서 행복했던 2026년\'으로 바꿔 주세요.',
         'contrast: a VML WordArt', t11),
    ],
    'lines-docx': [
        ('L1', '사용 목적 칸에 있는 밑줄 두 개 중 하나를 지워 주세요.', 'line: delete one', l1),
        ('L2', '서명 칸의 밑줄을 \'(인)\' 뒤로 옮겨 주세요.', 'line: move', l2),
        ('L3', '사용 목적 칸에 밑줄을 하나 더 그어 주세요.', 'refusal: a new line', REFUSE_NEW_LINE),
        ('L4', '대여 물품을 \'노트북 3대\'로 고쳐 주세요. 칸의 밑줄은 그대로 두세요.',
         'cell text next to lines (all lines kept, in order)', l4),
        ('L5', '제목 아래에 그어진 선을 지워 주세요.', 'line: delete the DrawingML line', l5),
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
