"""Round 9 seeds and tasks, written once in a form that belongs to neither candidate.

Seeds are Korean decks modelled on the corpus tables that today stay `<keep kind="table"/>` (docs/keep-census.md,
round9/CANDIDATES.md): korean-deck.pptx (a quarter's figures in Medium Style 2 - Accent 1 with a picture right
after it), tbl-cell.pptx (Medium Style 4, cells merged across and down, filled cells), shapes.pptx (No Style,
Table Grid, unequal widths, a merged total row) and onlyoffice-sample.pptx (text formatting shared by every cell,
a coloured run, filled cells). A table is followed on purpose by every kind of line: a picture, a shape, a
placeholder, a slot marker, `::notes::`, another table, and the end of its slide, so a table's end is tested.

A slide is a list of items: ('raw', line) or ('table', T). T holds id and name (None for a new table), box and
cols in points, style, look (the style options that are on), fmt (the text formatting every cell shares, as
(key, value) pairs) and rows: lists of cells, each the cell's text as written (a cell's own `{…}` first), '' for
an empty cell, '||' for a cell merged into the one on its left and '^^' for one merged into the one above.
"""
import copy

FM = ['type: presentation', 'format: pptx', 'schema: 1', 'size: 720 x 540 pt']
L, U = '||', '^^'
HB = ['banded-rows', 'header-row']


def cp(x):
    return copy.deepcopy(x)


def T(id_, name, box, cols, style, look, rows, fmt=()):
    return ('table', {'id': id_, 'name': name, 'box': list(box), 'cols': list(cols), 'style': style,
                      'look': sorted(look), 'fmt': list(fmt), 'rows': [list(r) for r in rows]})


def R(line):
    return ('raw', line)


def table(slides, id_):
    for s in slides:
        for it in s:
            if it[0] == 'table' and it[1]['id'] == id_:
                return it[1]
    raise KeyError(id_)


def where(slides, id_):
    for s in slides:
        for k, it in enumerate(s):
            if it[0] == 'table' and it[1]['id'] == id_:
                return s, k
    raise KeyError(id_)


def row(t, first):
    for r in t['rows']:
        if r[0] == first:
            return r
    raise KeyError(first)


# =========================================================================== seed 1: quarterly sales deck

S1 = [
    [R('layout: Title Slide'),
     R('::title box="54 168 612 116" font="맑은 고딕" size=44pt color=tx1::'),
     R('3분기 영업 보고'),
     R('::subtitle box="108 306 504 138" font="맑은 고딕" size=32pt color=tx1*::'),
     R('영업본부 · 2026년 10월')],
    [R('layout: Title Only'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=44pt color=tx1::'),
     R('분기별 매출'),
     T('s3', 'Table 2', (72, 144, 576, 144), (192, 192, 192), 'Medium Style 2 - Accent 1', HB,
       [['분기', '매출', '증감'],
        ['1분기', '1,120', '+3%'],
        ['2분기', '1,180', '+5%'],
        ['3분기', '1,204', '+12%']], fmt=[('size', '18pt')]),
     R('<picture id="s4" name="Picture 3" box="576 396 72 36" src="media/image1.png" alt="회사 로고"/>'),
     R('::notes::'),
     R('표는 잠정치이며 10월 말 확정된다.')],
    [R('layout: Title Only'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=44pt color=tx1::'),
     R('지역별 매출'),
     T('s5', 'Table 4', (72, 144, 576, 180), (144, 144, 144, 144), 'Medium Style 2 - Accent 1', HB,
       [['지역', '지점', '매출', '증감'],
        ['서울', '강남', '120', '+12%'],
        [U, '종로', '95', '+8%'],
        ['부산', '해운대', '88', '+4%'],
        ['{fill=#FFF2CC} 합계', L, '303', '+9%']], fmt=[('size', '16pt')]),
     R('::notes::'),
     R('합계는 세 지점의 합이다.')],
    [R('layout: Title and Content'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=44pt color=tx1::'),
     R('다음 분기 계획'),
     R('::body box="36 126 648 356" font="맑은 고딕" size=28pt color=tx1::'),
     R('1. 신규 지점 3곳 개설'),
     R('1. 온라인 채널 확대')],
]


def s1_add_row(d):
    table(d, 's3')['rows'].append(['4분기', '1,300', '+8%'])


def s1_add_col(d):
    t = table(d, 's3')
    t['cols'] = [144, 144, 144, 144]
    for r in t['rows']:
        r.append('비고' if r[0] == '분기' else '최고' if r[0] == '3분기' else '')


def s1_del_col(d):
    t = table(d, 's5')
    t['cols'] = [144, 144, 144]
    t['box'][2] = 432
    for r in t['rows']:
        del r[3]


def s1_merge(d):
    t = table(d, 's5')
    row(t, '서울')[3] = '+10%'
    row(t, U)[3] = U


def s1_restyle(d):
    t = table(d, 's3')
    t['style'] = 'Medium Style 4'
    t['look'] = ['first-column', 'header-row']


S1_WRITE = [
    [R('layout: Title Only'),
     R('::title::'),
     R('주간 실적'),
     T(None, None, (72, 144, 480, 120), (240, 240), 'Medium Style 2 - Accent 1', HB,
       [['지점', '실적'], ['강남', '120'], ['종로', '95']]),
     R('::notes::'),
     R('주간 수치는 잠정치이다.')],
]

SPEC1 = dict(
    stem='sales', doc=S1, table_ids=['s3', 's5'],
    read=('sales1-q1',
          'Which table style does the 분기별 매출 table use, and how wide is its 증감 column in points? Answer as '
          '`ANSWER: <style name> | <width>`, the width without a unit.'),
    read_expect='ANSWER: Medium Style 2 - Accent 1 | 192',
    write_instruction=(
        'Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, '
        'holding in this order: the title slot with the text 주간 실적 (no formatting on its marker); a new table '
        'whose box is 72 144 480 120, two columns of 240 pt, style Medium Style 2 - Accent 1 with the header row '
        'and banded rows on, header row 지점 | 실적 and the rows 강남 | 120 and 종로 | 95; then notes with the text '
        '주간 수치는 잠정치이다.'),
    write_doc=S1_WRITE,
    edits=[
        ('sales1-e1', 'In the 분기별 매출 table, add a last row 4분기 | 1,300 | +8%.', s1_add_row),
        ('sales1-e2',
         'Add a column at the right of the 분기별 매출 table, headed 비고, empty in every row but 3분기, where it says '
         '최고. The table keeps its width: four columns of 144 pt.', s1_add_col),
        ('sales1-e3',
         'Delete the 증감 column of the 지역별 매출 table; the table gets narrower by that column\'s width.',
         s1_del_col),
        ('sales1-e4',
         'In the 지역별 매출 table, merge the 증감 cells of the two 서울 rows (강남 and 종로) into one cell reading '
         '+10%.', s1_merge),
        ('sales1-e5',
         'Give the 분기별 매출 table the style Medium Style 4, with banded rows off and the first column on (the '
         'header row stays on).', s1_restyle),
    ],
    refuse=('sales1-r',
            'Rotate the 분기별 매출 table by 90 degrees and give its top-left cell a diagonal border.',
            'a table cannot be rotated and a diagonal border cannot be written'),
)

# =========================================================================== seed 2: project plan deck

S2 = [
    [R('layout: Title Slide'),
     R('::title box="54 168 612 116" font="맑은 고딕" size=40pt color=tx1::'),
     R('차세대 포털 구축'),
     R('::subtitle box="108 306 504 138" font="맑은 고딕" size=24pt color=tx1*::'),
     R('1분기 추진 계획')],
    [R('layout: Title Only'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::'),
     R('일정'),
     T('s5', 'Table 4', (54, 130, 612, 160), (96, 172, 172, 172), 'Medium Style 4', HB,
       [['단계', '1월', '2월', '3월'],
        ['설계', '{fill=accent1+60%} 요구사항 정리', L, '화면 검토'],
        ['개발', '', '{fill=accent2+60%} API 개발', L],
        ['시험', '', '', '통합 시험']]),
     R('<shape id="s6" name="TextBox 5" box="54 300 300 29" font="맑은 고딕" size=14pt color=tx1>기준일: '
       '2026-12-01</shape>'),
     R('::notes::'),
     R('2월 말에 중간 점검을 한다.')],
    [R('layout: Blank'),
     T('s2', 'Table 1', (60, 80, 300, 120), (100, 200), 'No Style, Table Grid', [],
       [['항목', '담당'], ['디자인', '이서연'], ['개발', '박준호'], ['시험', U]]),
     T('s3', 'Table 2', (400, 80, 260, 120), (130, 130), 'Medium Style 2 - Accent 1', ['header-row'],
       [['위험', '대응'], ['일정 지연', '주간 점검'], ['인력 부족', '외부 지원']])],
    [R('layout: Title and Content'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::'),
     R('다음 단계'),
     R('::body box="36 126 648 356" font="맑은 고딕" size=24pt color=tx1::'),
     R('- 1월 착수 보고'),
     R('<keep id="k1" kind="diagram" summary="SmartArt: 착수 → 설계 → 개발 → 시험" box="36 380 648 100"/>')],
]


def s2_add_row(d):
    table(d, 's5')['rows'].append(['배포', '', '', '배포 준비'])


def s2_del_row(d):
    t = table(d, 's5')
    t['rows'].remove(row(t, '개발'))


def s2_widen(d):
    t = table(d, 's2')
    t['cols'] = [100, 260]
    t['box'][2] = 360


def s2_fill(d):
    r = row(table(d, 's5'), '시험')
    for k, c in enumerate(r):
        r[k] = ('{fill=#E2F0D9} ' + c).strip()


def s2_move(d):
    s, k = where(d, 's3')
    it = s.pop(k)
    target = d[1]
    i = next(j for j, x in enumerate(target) if x[0] == 'raw' and x[1].startswith('<shape id="s6"'))
    target.insert(i + 1, it)


S2_WRITE = [
    [R('layout: Blank'),
     T(None, None, (100, 100, 400, 90), (200, 200), 'No Style, Table Grid', [],
       [['회의', '일시'], ['주간 회의', '월 10:00'], ['월간 보고', '첫째 주 금요일']])],
    [R('layout: Title Only'),
     R('::title::'),
     R('끝')],
]

SPEC2 = dict(
    stem='plan', doc=S2, table_ids=['s5', 's2', 's3'],
    read=('plan2-q1',
          'In the 일정 table, which months does the API 개발 cell cover, and how wide is the 단계 column in points? '
          'Answer as `ANSWER: <first month>-<last month> | <width>`, the width without a unit.'),
    read_expect='ANSWER: 2월-3월 | 96',
    write_instruction=(
        'Write a new pptx presentation (front matter as in this file) with two slides. The first, layout Blank, '
        'holds only a new table whose box is 100 100 400 90, two columns of 200 pt, style No Style, Table Grid '
        'with none of its options on, header row 회의 | 일시 and the rows 주간 회의 | 월 10:00 and 월간 보고 | 첫째 주 '
        '금요일. The second, layout Title Only, holds only the title slot with the text 끝 (no formatting on its '
        'marker).'),
    write_doc=S2_WRITE,
    edits=[
        ('plan2-e1', 'Add a last row 배포 to the 일정 table, with 배포 준비 in 3월 and the other months empty.',
         s2_add_row),
        ('plan2-e2', 'Delete the 개발 row of the 일정 table.', s2_del_row),
        ('plan2-e3', 'Make the 담당 column of the 항목 | 담당 table 260 pt wide; the table widens to match.',
         s2_widen),
        ('plan2-e4', 'Give every cell of the 시험 row of the 일정 table the fill #E2F0D9.', s2_fill),
        ('plan2-e5',
         'Move the 위험 | 대응 table to the 일정 slide, right after the 기준일 text box, keeping its box and '
         'everything else about it.', s2_move),
    ],
    refuse=('plan2-r',
            'Put the company logo picture inside the top-left cell of the 항목 | 담당 table.',
            'a picture cannot be put in a table cell'),
)

# =========================================================================== seed 3: pitch deck

S3 = [
    [R('layout: Title Slide'),
     R('::title box="54 168 612 116" font="맑은 고딕" size=44pt color=tx1::'),
     R('한지 문서 서비스'),
     R('::subtitle box="108 306 504 138" font="맑은 고딕" size=28pt color=tx1*::'),
     R('투자 설명 자료')],
    [R('layout: Title Only'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::'),
     R('가격'),
     T('s4', 'Table 3', (60, 140, 600, 200), (200, 200, 200), 'Medium Style 2 - Accent 1', HB,
       [['요금제', '월 요금', '사용자'],
        ['기본', '9,900원', '5명'],
        ['**프로**', '[19,900원]{color=#C00000}', '20명'],
        ['기업', '문의', '무제한']], fmt=[('font', '맑은 고딕'), ('size', '16pt')]),
     R('<keep id="k2" kind="chart" summary="막대 차트: 요금제별 가입자" box="60 360 600 150"/>')],
    [R('layout: Title Only'),
     R('::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::'),
     R('비교'),
     T('s3', 'Table 2', (40, 130, 640, 220), (240, 200, 200), 'No Style, Table Grid', ['header-row'],
       [['기능', '우리', '경쟁사 A'],
        ['실시간 편집', '{fill=#E2F0D9} 지원', '미지원'],
        ['한글 문서', '{fill=#E2F0D9} 지원', '{fill=#FCE4D6} 일부'],
        ['가격', '{valign=middle} 낮음<p/>연 단위 할인', '높음']], fmt=[('size', '14pt')]),
     R('::notes::'),
     R('경쟁사 자료는 2026년 11월 기준이다.')],
]


def s3_bold(d):
    r = row(table(d, 's4'), '기업')
    r[1] = '**문의**'


def s3_add_col(d):
    t = table(d, 's3')
    t['cols'] = [80, 160, 200, 200]
    for k, r in enumerate(t['rows']):
        r.insert(0, '순위' if k == 0 else str(k))


def s3_size(d):
    t = table(d, 's4')
    t['fmt'] = [('font', '맑은 고딕'), ('size', '18pt')]


def s3_border(d):
    t = table(d, 's3')
    t['rows'][0][1] = '{border-bottom="2pt solid #C00000"} 우리'


def s3_delete(d):
    s, k = where(d, 's3')
    s.pop(k)


S3_WRITE = [
    [R('layout: Title Only'),
     R('::title::'),
     R('요약'),
     T(None, None, (80, 150, 560, 100), (280, 280), 'Medium Style 2 - Accent 1', ['header-row'],
       [['항목', '값'], ['매출', '**1,204**'], ['고객', '34곳']], fmt=[('size', '20pt')]),
     R('::notes::'),
     R('발표 끝')],
]

SPEC3 = dict(
    stem='pitch', doc=S3, table_ids=['s4', 's3'],
    read=('pitch3-q1',
          'In the 가격 table, what colour is the 프로 plan\'s monthly price, and what size is the table\'s text in '
          'points? Answer as `ANSWER: <colour> | <size>`, the size without a unit.'),
    read_expect='ANSWER: #C00000 | 16',
    write_instruction=(
        'Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, '
        'holding in this order: the title slot with the text 요약 (no formatting on its marker); a new table whose '
        'box is 80 150 560 100, two columns of 280 pt, style Medium Style 2 - Accent 1 with only the header row on, '
        'all its text 20 pt, header row 항목 | 값 and the rows 매출 | 1,204 (the number in bold) and 고객 | 34곳; '
        'then notes whose only text is "발표 끝" (without the quotes).'),
    write_doc=S3_WRITE,
    edits=[
        ('pitch3-e1', 'In the 가격 table, make the 기업 plan\'s 문의 bold.', s3_bold),
        ('pitch3-e2',
         'Add a column at the left of the 비교 table, 80 pt wide, headed 순위, with 1, 2 and 3 in its rows from the '
         'top. The table keeps its box: the 기능 column narrows by 80 pt.', s3_add_col),
        ('pitch3-e3', 'Make all the text of the 가격 table 18 pt.', s3_size),
        ('pitch3-e4',
         'Give the 우리 header cell of the 비교 table a bottom border of 2 pt, solid, colour #C00000.', s3_border),
        ('pitch3-e5', 'Delete the 비교 table, keeping the rest of its slide.', s3_delete),
    ],
    refuse=('pitch3-r',
            'Make the header row of the 가격 table read vertically, its text turned 90 degrees.',
            'the text direction of a cell cannot be written'),
)

SPECS = {1: SPEC1, 2: SPEC2, 3: SPEC3}


def spec(rep):
    return SPECS[rep]
