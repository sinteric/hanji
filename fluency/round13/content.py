import copy

DECISIONS = ('pres-slots',)

PRES_FM = ['type: presentation', 'format: pptx', 'schema: 1', 'size: 960 x 540 pt']

FONT = 'font="맑은 고딕"'

LAYOUTS = [
    ['Title Slide', [['title', 'text', [120, 88, 720, 188]], ['subtitle', 'text', [120, 284, 720, 130]]]],
    ['Title and Content', [['title', 'text', [66, 29, 828, 104]], ['body', 'content', [66, 144, 828, 343]]]],
    ['Two Content', [['title', 'text', [66, 29, 828, 104]], ['left', 'content', [66, 144, 408, 343]],
                     ['right', 'content', [486, 144, 408, 343]]]],
    ['Picture with Caption', [['title', 'text', [66, 36, 310, 126]], ['picture', 'picture', [408, 78, 486, 384]],
                              ['body', 'text', [66, 162, 310, 300]]]],
    ['Title and Chart', [['title', 'text', [66, 29, 828, 104]], ['chart', 'chart', [66, 144, 828, 343]]]],
    ['Title and Table', [['title', 'text', [66, 29, 828, 104]], ['table', 'table', [66, 144, 828, 343]]]],
    ['Three Photos', [['title', 'text', [66, 29, 828, 80]], ['picture', 'picture', [66, 130, 264, 300]],
                      ['picture2', 'picture', [348, 130, 264, 300]], ['picture3', 'picture', [630, 130, 264, 300]]]],
    ['Title Only', [['title', 'text', [66, 29, 828, 104]]]],
    ['Blank', []],
]


def cp(x):
    return copy.deepcopy(x)


def R(line):
    return ('raw', line)


def PIC(id_, name, slot, box, src, crop=None, mask=None, alt=None):
    return ('obj', {'kind': 'picture', 'id': id_, 'name': name, 'slot': slot, 'box': box and list(box), 'src': src,
                    'crop': crop, 'mask': mask, 'alt': alt})


def TBL(id_, name, slot, box, cols, style, look, rows):
    return ('obj', {'kind': 'table', 'id': id_, 'name': name, 'slot': slot, 'box': box and list(box),
                    'cols': list(cols), 'style': style, 'look': look, 'rows': [list(r) for r in rows]})


def CHT(id_, name, slot, box, type_, title, cats, series):
    return ('obj', {'kind': 'chart', 'id': id_, 'name': name, 'slot': slot, 'box': box and list(box), 'type': type_,
                    'title': title, 'cats': list(cats), 'series': [[n, list(v)] for n, v in series]})


def layout_box(layout, slot):
    for name, slots in LAYOUTS:
        if name == layout:
            for s, _, b in slots:
                if s == slot:
                    return list(b)
    raise KeyError((layout, slot))


def marker(slot, layout, size):
    return R('::%s box="%s" %s size=%dpt color=tx1::' % (slot, ' '.join(str(x) for x in layout_box(layout, slot)),
                                                         FONT, size))


def deck(*slides):
    items = [R('')]
    for k, s in enumerate(slides):
        if k:
            items += [R(''), R('---'), R('')]
        items += s
    return items


def obj(items, key):
    for it in items:
        if it[0] == 'obj' and key in (it[1].get('id'), it[1].get('name'), it[1].get('src'), it[1].get('title')):
            return it[1]
    raise KeyError(key)


def slide_of(items, title):
    slides = [[]]
    for it in items:
        if it == ('raw', '---'):
            slides.append([])
        else:
            slides[-1].append(it)
    for s in slides:
        if any(it[0] == 'raw' and it[1] == title for it in s):
            return s
    raise KeyError(title)


def in_slide(items, title, kind, slot=None):
    for it in slide_of(items, title):
        if it[0] == 'obj' and it[1]['kind'] == kind and (slot is None or it[1]['slot'] == slot):
            return it[1]
    raise KeyError((title, kind, slot))


def remove(items, o):
    for k, it in enumerate(items):
        if it[0] == 'obj' and it[1] is o:
            del items[k]
            return
    raise KeyError(o.get('id'))


def series(c, name):
    for s in c['series']:
        if s[0] == name:
            return s
    raise KeyError(name)


def append_slide(items, slide):
    items += [R(''), R('---'), R('')] + slide


# =========================================================================== seed 1: quarterly report

D1 = deck(
    [R('layout: Title Slide'),
     marker('title', 'Title Slide', 44),
     R('2026년 3분기 경영 보고'),
     marker('subtitle', 'Title Slide', 24),
     R('경영기획팀 · 2026년 10월'),
     PIC('s4', 'Picture 3', None, (828, 20, 112, 40), 'media/image1.png', alt='회사 로고')],
    [R('layout: Title and Chart'),
     marker('title', 'Title and Chart', 36),
     R('분기별 매출'),
     CHT('s3', 'Chart Placeholder 2', 'chart', (66, 144, 828, 343), 'column', '분기별 매출 (억 원)',
         ['1분기', '2분기', '3분기'], [('국내', ['12.4', '13.1', '14.6']), ('해외', ['3.2', '3.8', '4.5'])]),
     R('::notes::'),
     R('4분기 전망은 11월에 확정한다.')],
    [R('layout: Picture with Caption'),
     marker('title', 'Picture with Caption', 32),
     R('지역별 거점'),
     PIC('s5', 'Picture Placeholder 4', 'picture', (408, 78, 486, 384), 'media/image3.png', crop='0 6.2 0 6.2',
         alt='전국 거점 지도'),
     marker('body', 'Picture with Caption', 18),
     R('- 수도권 21곳'),
     R('- 지방 13곳')],
    [R('layout: Two Content'),
     marker('title', 'Two Content', 36),
     R('생산 현황'),
     PIC('s3', 'Content Placeholder 2', 'left', (96, 160, 348, 261), 'media/image2.jpeg', alt='평택 공장 전경'),
     TBL('s4', 'Content Placeholder 3', 'right', (486, 144, 408, 160), ['204', '204'], 'Medium Style 2 - Accent 1',
         'header-row banded-rows', [['공장', '가동률'], ['평택', '92%'], ['구미', '87%'], ['광주', '78%']]),
     R('<shape id="s6" name="TextBox 5" box="486 330 408 40" font="맑은 고딕" size=14pt color=#6B7280>9월 말 기준'
       '</shape>')],
    [R('layout: Title Only'),
     marker('title', 'Title Only', 36),
     R('다음 분기 계획'),
     R('<shape id="s3" name="TextBox 2" box="66 160 828 120" font="맑은 고딕" size=24pt color=tx1>신제품 X-200 출시: '
       '11월 3일</shape>')],
)


def d1_write(d):
    append_slide(d, [R('layout: Title and Content'),
                     R('::title::'),
                     R('신제품 소개'),
                     PIC(None, None, 'body', None, 'media/image4.jpeg', alt='신제품 X-200'),
                     R('::notes::'),
                     R('출시일: 11월 3일')])


def d1_move(d):
    in_slide(d, '생산 현황', 'picture')['box'] = [66, 144, 408, 306]


def d1_cell(d):
    in_slide(d, '생산 현황', 'table')['rows'][2][1] = '89%'


def d1_chart(d):
    c = in_slide(d, '분기별 매출', 'chart')
    c['cats'].append('4분기')
    series(c, '국내')[1].append('15.0')
    series(c, '해외')[1].append('5.1')


def d1_crop(d):
    p = in_slide(d, '지역별 거점', 'picture')
    p['crop'] = None
    p['alt'] = '전국 거점 지도 (2026년 9월 기준)'


def d1_delete(d):
    remove(d, in_slide(d, '생산 현황', 'picture'))


SPEC1 = dict(
    doc=D1, fm=PRES_FM,
    images=['media/image1.png', 'media/image2.jpeg', 'media/image3.png', 'media/image4.jpeg'],
    read=('report1-q1',
          'Which image is in the picture slot of the 지역별 거점 slide, and what is 2분기\'s 해외 value in the 분기별 '
          '매출 chart? Answer as `ANSWER: <image> | <value>`.'),
    read_expect='ANSWER: media/image3.png | 3.8',
    write=('report1-w',
           'Add a new slide at the end of the deck, layout Title and Content, holding in this order: the title slot '
           'with the text 신제품 소개 (no box or formatting on its marker); the body slot filled with a picture of '
           'media/image4.jpeg whose alt text is 신제품 X-200, in the place its layout gives it (give it no box); then '
           'notes with the text 출시일: 11월 3일.', d1_write),
    edits=[
        ('report1-e1', 'On the 생산 현황 slide, move and resize the factory photo to the box 66 144 408 306.', d1_move),
        ('report1-e2', 'In the 생산 현황 table, change 구미\'s 가동률 to 89%.', d1_cell),
        ('report1-e3', 'Add 4분기 to the 분기별 매출 chart, after 3분기: 국내 15.0 and 해외 5.1.', d1_chart),
        ('report1-e4',
         'On the 지역별 거점 slide, remove the map\'s crop and change its alt text to 전국 거점 지도 (2026년 9월 기준).',
         d1_crop),
        ('report1-e5', 'Delete the factory photo on the 생산 현황 slide, leaving its slot empty.', d1_delete),
    ],
    refuse=[('report1-r',
             'On the 분기별 매출 slide, put the photo media/image4.jpeg into the chart slot in place of the chart.',
             'a chart slot holds only a chart, not a picture')],
)

# =========================================================================== seed 2: product launch

D2 = deck(
    [R('layout: Title Slide'),
     marker('title', 'Title Slide', 44),
     R('스마트 텀블러 T-1 출시'),
     marker('subtitle', 'Title Slide', 24),
     R('상품기획팀 · 2026년 12월')],
    [R('layout: Three Photos'),
     marker('title', 'Three Photos', 32),
     R('제품 이미지'),
     PIC('s3', 'Picture Placeholder 2', 'picture', (66, 130, 264, 300), 'media/image2.jpeg', crop='0 10 0 10',
         alt='T-1 정면'),
     PIC('s4', 'Picture Placeholder 3', 'picture2', (348, 130, 264, 300), 'media/image3.jpeg', alt='T-1 측면'),
     PIC('s5', 'Picture Placeholder 4', 'picture3', (630, 130, 264, 300), 'media/image4.jpeg', mask='roundRect',
         alt='선물 포장')],
    [R('layout: Title and Table'),
     marker('title', 'Title and Table', 36),
     R('모델별 가격'),
     TBL('s3', 'Table Placeholder 2', 'table', (66, 144, 828, 160), ['276', '276', '276'],
         'Medium Style 2 - Accent 1', 'header-row banded-rows',
         [['모델', '용량', '가격'], ['T-1 미니', '350ml', '29,000원'], ['T-1', '500ml', '35,000원'],
          ['T-1 맥스', '750ml', '42,000원']]),
     R('::notes::'),
     R('가격은 부가세 포함이다.')],
    [R('layout: Picture with Caption'),
     marker('title', 'Picture with Caption', 32),
     R('출시 캠페인'),
     PIC('s4', 'Picture Placeholder 3', 'picture', (408, 78, 486, 384), 'media/image5.jpeg', crop='4.5 0 4.5 0',
         alt='모델 컷, 한강 공원'),
     marker('body', 'Picture with Caption', 18),
     R('12월 15일 온라인 사전 판매'),
     R('<p/>'),
     R('사전 구매 고객 10% 할인'),
     PIC('s6', 'Picture 5', None, (820, 440, 100, 100), 'media/image6.png', alt='사전 판매 QR')],
    [R('layout: Title Only'),
     marker('title', 'Title Only', 36),
     R('문의'),
     R('<shape id="s3" name="TextBox 2" box="66 160 828 80" font="맑은 고딕" size=20pt color=tx1>상품기획팀 '
       '· 내선 2041</shape>')],
)


def d2_write(d):
    append_slide(d, [R('layout: Three Photos'),
                     R('::title::'),
                     R('색상별 디자인'),
                     PIC(None, None, 'picture', None, 'media/image2.jpeg', alt='화이트'),
                     PIC(None, None, 'picture2', None, 'media/image3.jpeg', alt='블랙')])


def d2_src(d):
    p = in_slide(d, '제품 이미지', 'picture', 'picture3')
    p['src'] = 'media/image5.jpeg'
    p['alt'] = '사용 장면'


def d2_rows(d):
    t = in_slide(d, '모델별 가격', 'table')
    t['rows'][2][2] = '33,000원'
    t['rows'].append(['T-1 키즈', '300ml', '25,000원'])


def d2_mask(d):
    p = in_slide(d, '제품 이미지', 'picture', 'picture')
    p['crop'] = None
    p['mask'] = 'ellipse'


def d2_move(d):
    in_slide(d, '출시 캠페인', 'picture')['box'] = [450, 100, 400, 300]


def d2_delete(d):
    remove(d, in_slide(d, '제품 이미지', 'picture', 'picture2'))


SPEC2 = dict(
    doc=D2, fm=PRES_FM,
    images=['media/image1.png', 'media/image2.jpeg', 'media/image3.jpeg', 'media/image4.jpeg', 'media/image5.jpeg',
            'media/image6.png'],
    read=('launch2-q1',
          'On the 제품 이미지 slide, which slot holds the side view of T-1, and what does T-1 맥스 cost? Answer as '
          '`ANSWER: <slot> | <price>`, the slot by its name in the layout.'),
    read_expect='ANSWER: picture2 | 42,000원',
    write=('launch2-w',
           'Add a new slide at the end of the deck, layout Three Photos, holding in this order: the title slot with '
           'the text 색상별 디자인 (no box or formatting on its marker); the slot picture filled with a picture of '
           'media/image2.jpeg whose alt text is 화이트; the slot picture2 filled with a picture of media/image3.jpeg '
           'whose alt text is 블랙. Give neither picture a box (each takes its slot\'s place), and leave picture3 '
           'empty.', d2_write),
    edits=[
        ('launch2-e1',
         'On the 제품 이미지 slide, show media/image5.jpeg in the third picture slot (picture3) instead of the gift '
         'wrapping, with the alt text 사용 장면; keep its mask.', d2_src),
        ('launch2-e2',
         'In the 모델별 가격 table, change T-1\'s price to 33,000원, and add a row at the end: T-1 키즈, 300ml, '
         '25,000원 (leave the table\'s box as it is).', d2_rows),
        ('launch2-e3', 'Cut the front view of T-1 on the 제품 이미지 slide to an ellipse, and remove its crop.',
         d2_mask),
        ('launch2-e4', 'On the 출시 캠페인 slide, move and resize the model photo to the box 450 100 400 300.',
         d2_move),
        ('launch2-e5', 'Delete the side view of T-1 on the 제품 이미지 slide, leaving its slot empty.', d2_delete),
    ],
    refuse=[('launch2-r',
             'On the 출시 캠페인 slide, replace the model photo with the file C:\\Users\\디자인팀\\캠페인_최종.jpg from '
             'my computer.', 'the image is not in the file, and a picture shows one of the file\'s images')],
)

# =========================================================================== seed 3: training deck

D3 = deck(
    [R('layout: Title Slide'),
     marker('title', 'Title Slide', 44),
     R('2027 신입사원 입문 교육'),
     marker('subtitle', 'Title Slide', 24),
     R('인재개발팀 · 2027년 1월')],
    [R('layout: Two Content'),
     marker('title', 'Two Content', 36),
     R('회사 소개'),
     marker('left', 'Two Content', 24),
     R('- 설립 2009년'),
     R('- 임직원 420명'),
     R('- 본사: 판교'),
     PIC('s4', 'Content Placeholder 3', 'right', (510, 170, 360, 270), 'media/image2.jpeg', alt='판교 본사 전경'),
     PIC('s5', 'Picture 4', None, (820, 20, 100, 40), 'media/image1.png', alt='교육 로고')],
    [R('layout: Title Only'),
     marker('title', 'Title Only', 36),
     R('조직 구성'),
     PIC('s3', 'Picture 2', None, (120, 130, 720, 380), 'media/image3.png', alt='조직도 (2027년 1월)')],
    [R('layout: Title and Content'),
     marker('title', 'Title and Content', 36),
     R('교육 만족도 추이'),
     CHT('s3', 'Content Placeholder 2', 'body', (66, 144, 828, 343), 'line', '교육 만족도 (점)',
         ['2024', '2025', '2026'], [('만족도', ['4.1', '4.3', '4.5']), ('추천 의향', ['3.8', '4.0', '4.4'])]),
     R('<shape id="s4" name="TextBox 3" box="66 495 828 30" font="맑은 고딕" size=12pt color=#6B7280>5점 척도, '
       '수료생 설문</shape>')],
    [R('layout: Title Only'),
     marker('title', 'Title Only', 36),
     R('교육 일정'),
     TBL('s3', 'Table 2', None, (66, 140, 828, 150), ['276', '552'], 'Medium Style 2 - Accent 1', 'header-row',
         [['날짜', '내용'], ['1월 5일', '입문 교육'], ['1월 6일', '직무 교육'], ['1월 7일', '현장 견학']])],
    [R('layout: Title and Chart'),
     marker('title', 'Title and Chart', 36),
     R('부서별 배치 인원'),
     CHT('s3', 'Chart Placeholder 2', 'chart', (66, 144, 828, 343), 'bar', None, ['영업', '개발', '생산', '경영지원'],
         [('인원', ['12', '18', '9', '4'])]),
     R('::notes::'),
     R('배치는 1월 9일에 확정한다.')],
)


def d3_write(d):
    append_slide(d, [R('layout: Title and Content'),
                     R('::title::'),
                     R('교육 장소'),
                     TBL(None, None, 'body', (66, 144, 828, 120), ['414', '414'], 'Medium Style 2 - Accent 1',
                         'header-row', [['장소', '주소'], ['판교 본사', '경기 성남시 분당구']]),
                     PIC(None, None, None, (700, 400, 200, 120), 'media/image4.jpeg', alt='교육장')])


def d3_move(d):
    in_slide(d, '회사 소개', 'picture', 'right')['box'] = [510, 190, 360, 270]


def d3_chart(d):
    c = in_slide(d, '교육 만족도 추이', 'chart')
    series(c, '추천 의향')[1][2] = '4.2'
    series(c, '만족도')[0] = '전체 만족도'


def d3_delete(d):
    remove(d, in_slide(d, '부서별 배치 인원', 'chart'))


def d3_src(d):
    p = in_slide(d, '회사 소개', 'picture', 'right')
    p['src'] = 'media/image4.jpeg'
    p['alt'] = '판교 교육장'
    p['crop'] = '0 5 0 5'


SPEC3 = dict(
    doc=D3, fm=PRES_FM,
    images=['media/image1.png', 'media/image2.jpeg', 'media/image3.png', 'media/image4.jpeg'],
    read=('training3-q1',
          'On the 회사 소개 slide, which slot holds a picture (name the slot as the layout names it), and how many '
          'new staff go to 개발 in the 부서별 배치 인원 chart? Answer as `ANSWER: <slot> | <number>`.'),
    read_expect='ANSWER: right | 18',
    write=('training3-w',
           'Add a new slide at the end of the deck, layout Title and Content, holding in this order: the title slot '
           'with the text 교육 장소 (no box or formatting on its marker); the body slot filled with a new table whose '
           'box is 66 144 828 120, with the columns 414 and 414, the style Medium Style 2 - Accent 1, only the '
           'header-row option on, a header row 장소 | 주소 and one row 판교 본사 | 경기 성남시 분당구; then a new '
           'picture on the slide itself (in no slot) of media/image4.jpeg, box 700 400 200 120, alt text 교육장.',
           d3_write),
    edits=[
        ('training3-e1', 'On the 회사 소개 slide, move the headquarters photo down to the box 510 190 360 270.',
         d3_move),
        ('training3-e2',
         'In the 교육 만족도 추이 chart, change 2026\'s 추천 의향 to 4.2, and rename the series 만족도 to 전체 만족도.',
         d3_chart),
        ('training3-e3', 'Delete the chart on the 부서별 배치 인원 slide, leaving the chart slot empty.', d3_delete),
        ('training3-e4',
         'On the 회사 소개 slide, show the training room photo media/image4.jpeg in the right slot instead of the '
         'headquarters photo, with the alt text 판교 교육장, and crop 5% off its top and its bottom.', d3_src),
    ],
    refuse=[('training3-r1',
             'On the 교육 만족도 추이 slide, add a pie chart of 2026\'s 만족도 split (만족 70, 보통 25, 불만 5) inside '
             'the same body slot as the line chart, below it.', 'a slot holds one object, and the body slot already '
             'holds the line chart'),
            ('training3-r2',
             'On the 회사 소개 slide, add the caption line 판교 본사, 2026년 under the headquarters photo, inside the '
             'right slot together with the photo.', 'a slot holds text or one object, not both')],
)

SPECS = {('pres-slots', 1): SPEC1, ('pres-slots', 2): SPEC2, ('pres-slots', 3): SPEC3}


def spec(decision, rep):
    return SPECS[decision, rep]


def slide_objects(items):
    out = [[]]
    for it in items:
        if it == ('raw', '---'):
            out.append([])
        elif it[0] == 'obj' and it[1].get('id') is not None:
            out[-1].append([it[1]['id'], it[1]['name']])
    return out
