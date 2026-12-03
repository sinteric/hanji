"""Round 8 seeds and tasks, written once in a form that belongs to neither candidate.

Seeds are Korean office files modelled on the corpus pictures that today stay `<keep kind="drawing"/>`
(docs/keep-census.md, round8/CANDIDATES.md): korean-report.docx (an org chart, inline, alt 조직도, 상자 5개),
sample-docx.docx (alt text that is a file path), docx4j-tables.docx (a logo in a table cell), hy-002.hwpx (a logo
in the header table as a character, and a floating strip at the end, probes H3 and H4), tb-img-03.hwpx and
fdi-2025q2.hwpx (Hancom's automatic description, 그림입니다.&#10;원본 그림의 이름: …). The same image used twice
and two pictures on one line are on purpose, so an edit must hit one picture.

A picture is ('pic', src, width_pt, height_pt, alt); width and height are None when not written, alt None when
there is none. A paragraph's `align` is the only paragraph property the seeds use.
"""
import copy

DOCX_FM = {'type': 'document', 'format': 'docx', 'schema': '1'}
HWPX_FM = {'type': 'document', 'format': 'hwpx', 'schema': '1'}


def cp(x):
    return copy.deepcopy(x)


def PIC(src, w=None, h=None, alt=None):
    return ('pic', src, w, h, alt)


def I(*parts):
    """Inlines from strings and PIC tuples."""
    return [list(p) if isinstance(p, tuple) else ['t', p] for p in parts]


def H(level, *parts):
    return {'k': 'h', 'level': level, 'text': I(*parts)}


def P(*parts, align=None):
    return {'k': 'p', 'style': None, 'align': align, 'text': I(*parts)}


def D(style, *parts):
    return {'k': 'p', 'style': style, 'align': None, 'text': I(*parts)}


def UL(*parts):
    return {'k': 'ul', 'text': I(*parts)}


def PB():
    return {'k': 'pagebreak'}


def KEEP(i, kind, summary):
    return {'k': 'keep', 'id': i, 'kind': kind, 'summary': summary}


def C(*parts):
    return I(*parts)


def TB(header, rows):
    """header: strings; rows: lists of cells, each a string or a list of inlines (C(...))."""
    def cell(c):
        return c if isinstance(c, list) else I(c) if c else []
    return {'k': 'table', 'header': [cell(c) for c in header], 'rows': [[cell(c) for c in r] for r in rows]}


def plain(inlines):
    return ''.join(p[1] for p in inlines if p[0] == 't')


def find_p(blocks, needle):
    for b in blocks:
        if b.get('k') in ('p', 'h', 'ul') and needle in plain(b['text']):
            return b
    raise KeyError(needle)


def find_pic(blocks, pred):
    """(container inlines, index) of the one picture pred accepts; asserts it is unique."""
    hits = []
    for b in blocks:
        lists = []
        if 'text' in b:
            lists.append(b['text'])
        if b.get('k') == 'table':
            for r in [b['header']] + b['rows']:
                lists.extend(r)
        for lst in lists:
            for i, p in enumerate(lst):
                if p[0] == 'pic' and pred(p):
                    hits.append((lst, i))
    assert len(hits) == 1, (len(hits), pred)
    return hits[0]


def by_alt(text):
    return lambda p: p[4] is not None and text in p[4]


def cell(blocks, row_first, col):
    for b in blocks:
        if b.get('k') == 'table':
            for r in b['rows']:
                if plain(r[0]) == row_first:
                    return r, col
    raise KeyError(row_first)


# =========================================================================== seed 1: docx sales report

ORG = PIC('media/image1.png', 340.2, 170.1, '조직도, 상자 5개')
UP = PIC('media/image2.png', 9, 9)
SHOT = PIC('media/image3.png', 300, 180, 'C:\\Users\\영업기획\\Pictures\\지역별매출.png')

S1 = [
    H(1, '3분기 영업 보고'),
    P('영업본부는 2026년 3분기 실적을 다음과 같이 보고합니다. 매출은 ', UP, ' 전년 대비 +12% 늘었고, 신규 고객 34곳 중 21곳이 '
      '수도권입니다.[^1]'),
    P('[^1]: 신규 고객은 첫 거래가 3분기에 있는 법인입니다.'),
    H(2, '조직'),
    P('3분기부터 영업본부는 다섯 팀입니다.'),
    P(ORG, align='center'),
    H(2, '지역별 현황'),
    P('지역별 매출은 수도권이 이끌었습니다. 서울 14곳의 매출은 전년 대비 +12%입니다.'),
    P(SHOT),
    P('지방은 ', UP, ' 전년 대비 +4%로, 부산 해운대 지점이 가장 컸습니다.'),
    TB(['지역', '지점', '매출', '증감'],
       [['서울', '강남', '120', '+12%'],
        ['서울', '종로', '95', '+8%'],
        ['부산', '해운대', '88', '+4%']]),
    KEEP('k1', 'chart', '막대 차트, 지역별 매출'),
    PB(),
    H(1, '부록'),
    P('첨부 1. 지점별 매출 원표는 영업지원팀에 있습니다. 조직도의 팀장 명단은 인사팀 자료입니다.'),
]


def s1_add(d):
    i = d.index(find_p(d, '지역별 매출은 수도권이'))
    d.insert(i + 1, P(PIC('지점지도.png', 200, 150, '지점 위치 지도')))


def s1_move(d):
    org = next(b for b in d if b.get('k') == 'p' and b['text'] and b['text'][0][0] == 'pic'
               and b['text'][0][1] == 'media/image1.png')
    d.remove(org)
    i = d.index(next(b for b in d if b.get('k') == 'h' and plain(b['text']) == '부록'))
    d.insert(i + 1, org)


def s1_resize(d):
    lst, i = find_pic(d, by_alt('지역별매출.png'))
    lst[i][2], lst[i][3] = 240, 144


def s1_alt(d):
    p = find_p(d, '영업본부는 2026년')
    lst, i = find_pic([p], lambda q: q[1] == 'media/image2.png')
    lst[i][4] = '증가'


def s1_delete(d):
    p = find_p(d, '지방은')
    p['text'] = I('지방은 전년 대비 +4%로, 부산 해운대 지점이 가장 컸습니다.')


S1_WRITE = [
    H(1, '주간 영업 메모'),
    P('강남 지점의 주간 매출 추이는 아래와 같습니다.'),
    P(PIC('추이.png', 240, 120, '강남 지점 주간 매출 추이'), align='center'),
    P('목표를 넘긴 지점은 ', PIC('별.png'), ' 표시입니다.'),
]

SPEC1 = dict(
    stem='report', fm=DOCX_FM, doc=S1,
    read=('report1-q1',
          'One picture has alt text that is a file path. What are its width and height in points, and what is the '
          'file name at the end of that path? Answer as `ANSWER: <width> x <height> | <file name>`, the numbers '
          'without a unit.'),
    read_expect='ANSWER: 300 x 180 | 지역별매출.png',
    write_instruction=(
        'Write a new docx document (front matter as in this file) with exactly these blocks, in this order, and '
        'nothing else: a heading level 1 "주간 영업 메모"; a paragraph "강남 지점의 주간 매출 추이는 아래와 같습니다."; a '
        'centered paragraph holding only the picture from the file 추이.png (the user hands this file over), 240 pt '
        'wide and 120 pt high, with alt text "강남 지점 주간 매출 추이"; a paragraph "목표를 넘긴 지점은 " then the picture '
        'from the file 별.png at its own size with no alt text, then " 표시입니다."'),
    write_doc=S1_WRITE,
    edits=[
        ('report1-e1',
         'After the paragraph that begins 지역별 매출은 수도권이, add a new paragraph holding only the picture from the '
         'file 지점지도.png (the user hands it over), 200 pt wide and 150 pt high, with alt text "지점 위치 지도". Do not '
         'change the other pictures.',
         s1_add),
        ('report1-e2',
         'Move the 조직도 picture, with its centered paragraph, from the 조직 section to right after the 부록 heading. '
         'Keep its size and alt text.',
         s1_move),
        ('report1-e3',
         'Make the picture whose alt text is a file path 240 pt wide, keeping its proportions.',
         s1_resize),
        ('report1-e4',
         'The small arrow icon in the opening paragraph (영업본부는 …) has no alt text. Give it the alt text "증가". '
         'Leave the same icon in the 지방은 paragraph as it is.',
         s1_alt),
        ('report1-e5',
         'Delete the arrow icon from the paragraph that begins 지방은, keeping its text (one space between 지방은 and '
         '전년). Leave the icon in the opening paragraph.',
         s1_delete),
    ],
    refuse=('report1-r',
            'Crop the 조직도 picture to its left half and rotate it 90 degrees clockwise.',
            'cropping and rotating a picture cannot be written'),
)

# =========================================================================== seed 2: hwpx press release

LOGO = PIC('BinData/image1.jpg', 112.5, 29.7,
           '그림입니다.\n원본 그림의 이름: 해수부로고.jpg\n원본 그림의 크기: 가로 450pixel, 세로 119pixel')
PHOTO = PIC('BinData/image3.png', 255, 170,
            '그림입니다.\n원본 그림의 이름: 현장사진.png\n원본 그림의 크기: 가로 1020pixel, 세로 680pixel')
STRIP = PIC('BinData/image2.bmp', 481.9, 43.3)

S2 = [
    TB(['보도자료', C(LOGO)],
       [['보도시점', '2026. 5. 7.(목) 14:00 이후'],
        ['배포', '2026. 5. 7.(목)']]),
    H(1, '어업·해운 3개 법안 국회 본회의 통과'),
    P('해양수산부(장관 황종우)는 「지속가능한 연근해어업 발전법안」 등 2개 제정법률안과 「해운법 일부개정법률안」이 5월 7일(목) '
      '국회 본회의를 통과했다고 밝혔다.'),
    P('연근해어업 법안은 어업인 지원과 자원 관리를 함께 담았다. 어업인 지원은 소득 보전과 안전 장비 보급이 중심이다.'),
    P(PHOTO, align='center'),
    D('사진 설명', '어업인 간담회 현장 (5월 4일, 통영)'),
    P('해운법 개정안은 연안 여객선 운항 안정성을 높이기 위한 것이다. 시행은 공포 후 6개월이다.'),
    UL('연근해어업 법안: 공포 후 1년 시행'),
    UL('북극항로 법안: 공포 후 6개월 시행'),
    KEEP('k1', 'shape', '사각형, 문의처 안내'),
    P(STRIP),
]


def s2_add(d):
    p = find_p(d, '연근해어업 법안은 어업인')
    p['text'] = p['text'] + [['pic', '체크.png', 12, 12, None]]


def s2_move(d):
    strip = next(b for b in d if b.get('k') == 'p' and b['text'] and b['text'][0][1] == 'BinData/image2.bmp')
    d.remove(strip)
    p = find_p(d, '해양수산부(장관 황종우)는')
    p['text'] = [list(STRIP)] + p['text']


def s2_resize(d):
    lst, i = find_pic(d, by_alt('현장사진.png'))
    lst[i][2], lst[i][3] = 340, 226.7


def s2_alt(d):
    lst, i = find_pic(d, by_alt('해수부로고.jpg'))
    lst[i][4] = '해양수산부 로고'


def s2_delete(d):
    t = d[0]
    t['header'][1] = []


S2_WRITE = [
    H(1, '현장 점검 결과'),
    P('5월 4일 통영 어업인 간담회에서 안전 장비 보급 현황을 점검했다.'),
    P(PIC('점검사진.jpg', 240, 180, '점검 현장\n2026년 5월 4일'), align='center'),
    P('후속 점검은 6월에 한다.'),
]

SPEC2 = dict(
    stem='press', fm=HWPX_FM, doc=S2,
    read=('press2-q1',
          'The photo in the middle of the release carries Hancom\'s automatic description. What original file name '
          'does that description give, and what are the photo\'s width and height in points? Answer as '
          '`ANSWER: <file name> | <width> x <height>`, the numbers without a unit.'),
    read_expect='ANSWER: 현장사진.png | 255 x 170',
    write_instruction=(
        'Write a new hwpx document (front matter as in this file, format hwpx) with exactly these blocks, in this '
        'order, and nothing else: a heading level 1 "현장 점검 결과"; a paragraph "5월 4일 통영 어업인 간담회에서 안전 장비 보급 '
        '현황을 점검했다."; a centered paragraph holding only the picture from the file 점검사진.jpg (the user hands '
        'it over), 240 pt wide and 180 pt high, whose alt text is two lines: "점검 현장" then "2026년 5월 4일"; a '
        'paragraph "후속 점검은 6월에 한다."'),
    write_doc=S2_WRITE,
    edits=[
        ('press2-e1',
         'At the very end of the paragraph that begins 연근해어업 법안은 어업인, right after its last period, add the '
         'picture from the file 체크.png (the user hands it over), 12 pt wide and 12 pt high, with no alt text.',
         s2_add),
        ('press2-e2',
         'Move the strip picture at the bottom of the file (the last line) so it is the first thing in the paragraph '
         'that begins 해양수산부(장관 황종우)는, before that text. Its old line goes away.',
         s2_move),
        ('press2-e3',
         'Make the 현장 photo 340 pt wide, keeping its proportions (height to one decimal).',
         s2_resize),
        ('press2-e4',
         'Replace the description of the logo in the header table with "해양수산부 로고".',
         s2_alt),
        ('press2-e5',
         'Delete the logo from the header table and leave its cell empty. Keep the rest of the table.',
         s2_delete),
    ],
    refuse=('press2-r',
            'Make the 현장 photo float on the right of the page with the text wrapping around it (square wrap), '
            '20 mm from the right margin.',
            'a picture\'s wrap and position on the page cannot be written'),
)

# =========================================================================== seed 3: docx launch proposal

RENDER = PIC('media/image1.png', 337.5, 263.2, '한빛 노트 제품 렌더링, 정면')
EDIT_SCR = PIC('media/image2.png', 150, 300, '모바일 편집 화면')
FIX_SCR = PIC('media/image3.png', 150, 300, '모바일 교정 화면')
CHECK = PIC('media/image4.png', 9, 9)

S3 = [
    H(1, '한빛 노트 출시 제안서'),
    P('제품기획팀은 한빛 노트의 11월 출시를 제안합니다. 핵심 기능 3가지는 공동 편집, 오프라인 저장, 한글 교정입니다.'),
    P(RENDER, align='center'),
    H(2, '화면'),
    P('모바일 앱은 편집과 교정을 두 화면으로 나눕니다.'),
    P(EDIT_SCR, ' ', FIX_SCR, align='center'),
    H(2, '기능 비교'),
    TB(['제품', '공동 편집', '오프라인 저장', '한글 교정'],
       [['한빛 노트', C(CHECK), C(CHECK), ''],
        ['경쟁사 A', C(CHECK), '', C(CHECK)],
        ['경쟁사 B', '', C(CHECK), '']]),
    P('한글 교정은 12월 업데이트로 한빛 노트에 들어갑니다. 출시일 11월 20일은 이사회가 승인한 날짜입니다.'),
    KEEP('k1', 'chart', '원형 차트, 채널별 목표'),
]


def s3_add(d):
    r, _ = cell(d, '한빛 노트', 3)
    r[3] = [list(CHECK)]


def s3_move(d):
    p = next(b for b in d if b.get('k') == 'p' and b['text'] and b['text'][0][0] == 'pic'
             and b['text'][0][1] == 'media/image2.png')
    p['text'] = I(FIX_SCR, ' ', EDIT_SCR)


def s3_resize(d):
    lst, i = find_pic(d, by_alt('제품 렌더링'))
    lst[i][2], lst[i][3] = 270, 210.6


def s3_alt(d):
    lst, i = find_pic(d, by_alt('모바일 교정 화면'))
    lst[i][4] = '맞춤법 교정 화면'


def s3_delete(d):
    r, _ = cell(d, '경쟁사 A', 1)
    r[1] = []


S3_WRITE = [
    H(1, '출시 당일 공지'),
    P(PIC('배너1.png', 200, 100, '자사몰 배너'), ' ', PIC('배너2.png', 200, 100, '오픈마켓 배너'), align='center'),
    P('한빛 노트 판매를 시작합니다. 자사몰 쿠폰은 오늘 자정까지입니다.'),
]

SPEC3 = dict(
    stem='launch', fm=DOCX_FM, doc=S3,
    read=('launch3-q1',
          'Two screenshots share one line. What are their alt texts, left to right, and the width and height of each '
          'in points? Answer as `ANSWER: <left alt> | <right alt> | <width> x <height>` (they have the same size), '
          'the numbers without a unit.'),
    read_expect='ANSWER: 모바일 편집 화면 | 모바일 교정 화면 | 150 x 300',
    write_instruction=(
        'Write a new docx document (front matter as in this file) with exactly these blocks, in this order, and '
        'nothing else: a heading level 1 "출시 당일 공지"; a centered paragraph holding two pictures side by side, '
        'separated by one space: the file 배너1.png then the file 배너2.png (the user hands both over), each 200 pt '
        'wide and 100 pt high, with alt texts "자사몰 배너" and "오픈마켓 배너"; a paragraph "한빛 노트 판매를 시작합니다. '
        '자사몰 쿠폰은 오늘 자정까지입니다."'),
    write_doc=S3_WRITE,
    edits=[
        ('launch3-e1',
         'In the 기능 비교 table, the 한빛 노트 row\'s 한글 교정 cell is empty. Put the check icon in it: the same image '
         'file the other check cells use, at the same size, with no alt text.',
         s3_add),
        ('launch3-e2',
         'Swap the two screenshots so 모바일 교정 화면 comes first and 모바일 편집 화면 second, one space between them.',
         s3_move),
        ('launch3-e3',
         'Make the product rendering 270 pt wide, keeping its proportions (height to one decimal).',
         s3_resize),
        ('launch3-e4',
         'Change the alt text of the 모바일 교정 화면 screenshot to "맞춤법 교정 화면". Leave the other screenshot as it is.',
         s3_alt),
        ('launch3-e5',
         'Delete the check icon from the 경쟁사 A row\'s 공동 편집 cell and leave the cell empty. Leave every other '
         'check icon.',
         s3_delete),
    ],
    refuse=('launch3-r',
            'Put a 1 pt grey border around the product rendering and give it a soft drop shadow.',
            'a picture border and a shadow cannot be written'),
)

SPECS = {1: SPEC1, 2: SPEC2, 3: SPEC3}


def spec(rep):
    return SPECS[rep]
