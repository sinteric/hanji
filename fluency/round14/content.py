import copy
import re

DECISIONS = ('pres-fields',)

PRES_FM = ['type: presentation', 'format: pptx', 'schema: 1', 'size: 960 x 540 pt']

FONT = 'font="맑은 고딕"'

FOOT = [['date', 'text', [66, 500, 216, 29]], ['footer', 'text', [318, 500, 324, 29]],
        ['number', 'text', [678, 500, 216, 29]]]

LAYOUTS = [
    ['Title Slide', [['title', 'text', [120, 88, 720, 188]], ['subtitle', 'text', [120, 284, 720, 130]]] + FOOT],
    ['Title and Content', [['title', 'text', [66, 29, 828, 104]], ['body', 'text', [66, 144, 828, 343]]] + FOOT],
    ['Two Content', [['title', 'text', [66, 29, 828, 104]], ['left', 'text', [66, 144, 408, 343]],
                     ['right', 'text', [486, 144, 408, 343]]] + FOOT],
    ['Title Only', [['title', 'text', [66, 29, 828, 104]]] + FOOT],
    ['Blank', list(FOOT)],
]

DATE_SHOWS = [
    ('datetime1', '2026. 12. 5.'),
    ('datetime2', '2026년 December 5일 토요일'),
    ('datetime3', '단기 4359년 12월 5일'),
    ('datetime4', '2026년 12월 5일'),
    ('datetime5', '2026/12/5'),
    ('datetime6', '2026년 12월'),
    ('datetime7', '단기 4359년 12월'),
    ('datetime8', '26년 12월 5일 9시 10분 5초'),
    ('datetime9', '2026년 12월 5일 오전 9시 10분'),
    ('datetime10', '09:10'),
    ('datetime11', '09:10:05'),
    ('datetime12', '오전 9시 10분'),
    ('datetime13', '오전 9시 10분 5초'),
]

DATE_TYPES = ('datetime', 'datetimeFigureOut') + tuple(t for t, _ in DATE_SHOWS)

FIELD_TYPES = ('slidenum',) + DATE_TYPES

TOKEN = re.compile(r'\{\{([A-Za-z][\w-]*)\}\}')


def F(type_):
    return '{{%s}}' % type_


def cp(x):
    return copy.deepcopy(x)


def layout_box(layout, slot):
    for name, slots in LAYOUTS:
        if name == layout:
            for s, _, b in slots:
                if s == slot:
                    return list(b)
    raise KeyError((layout, slot))


def marker(slot, layout, size):
    return '::%s box="%s" %s size=%dpt color=tx1::' % (slot, ' '.join(str(x) for x in layout_box(layout, slot)),
                                                        FONT, size)


def deck(*slides):
    items = ['']
    for k, s in enumerate(slides):
        if k:
            items += ['', '---', '']
        items += s
    return items


def slide_range(items, title):
    starts = [0] + [k + 1 for k, it in enumerate(items) if it == '---']
    ends = [k for k, it in enumerate(items) if it == '---'] + [len(items)]
    for s, e in zip(starts, ends):
        if title in items[s:e]:
            return s, e
    raise KeyError(title)


def find(items, title, needle):
    s, e = slide_range(items, title)
    for k in range(s, e):
        if needle in items[k]:
            return k
    raise KeyError((title, needle))


def replace_in(items, title, needle, old, new):
    k = find(items, title, needle)
    assert old in items[k], (items[k], old)
    items[k] = items[k].replace(old, new, 1)


def set_line(items, title, needle, new):
    items[find(items, title, needle)] = new


def delete_slot(items, title, slot):
    k = find(items, title, '::%s ' % slot)
    _, e = slide_range(items, title)
    j = k + 1
    while j < e and items[j] and not items[j].startswith('::') and not items[j].startswith('<'):
        j += 1
    del items[k:j]


def insert_after(items, title, needle, lines):
    k = find(items, title, needle)
    items[k + 1:k + 1] = lines


def append_slide(items, slide):
    items += ['', '---', ''] + slide


def shape(id_, name, box, size, text):
    return '<shape id="%s" name="%s" box="%s" %s size=%dpt color=tx1>%s</shape>' % (
        id_, name, ' '.join(str(x) for x in box), FONT, size, text)


TS, TC, TW, TO = 'Title Slide', 'Title and Content', 'Two Content', 'Title Only'

D1 = deck(
    ['layout: Title Slide',
     marker('title', TS, 44),
     '2026년 3분기 실적 보고',
     marker('subtitle', TS, 24),
     '재무팀',
     marker('date', TS, 12),
     '2026. 10. 15.',
     '<picture id="s5" name="Picture 4" box="828 20 112 40" src="media/image1.png" alt="회사 로고"/>'],
    ['layout: Title and Content',
     marker('title', TC, 36),
     '매출 요약',
     marker('body', TC, 24),
     '- 매출 1,240억 원 (전년 대비 8% 증가)',
     '- 영업이익 162억 원',
     marker('footer', TC, 12),
     '사내 한정',
     marker('number', TC, 12),
     F('slidenum'),
     '::notes::',
     '지난 분기와 비교해 설명한다.'],
    ['layout: Two Content',
     marker('title', TW, 36),
     '지역별 실적',
     marker('left', TW, 24),
     '- 국내 820억 원',
     marker('right', TW, 24),
     '- 해외 420억 원',
     marker('footer', TW, 12),
     '사내 한정',
     marker('number', TW, 12),
     F('slidenum')],
    ['layout: Title and Content',
     marker('title', TC, 36),
     '4분기 계획',
     marker('body', TC, 24),
     '- 신규 거래처 12곳 확보',
     '- 원가 3% 절감',
     marker('date', TC, 12),
     F('datetime4'),
     marker('number', TC, 12),
     '4'],
    ['layout: Title Only',
     marker('title', TO, 36),
     '문의',
     shape('s3', 'TextBox 2', (66, 160, 828, 80), 20, '재무팀 · 내선 3120')],
)


def d1_write(d):
    append_slide(d, ['layout: Title and Content',
                     '::title::',
                     '감사합니다',
                     '::body::',
                     '문의: 재무팀',
                     '::date::',
                     F('datetime1'),
                     '::number::',
                     F('slidenum')])


def d1_number(d):
    k = find(d, '4분기 계획', '::number ')
    assert d[k + 1] == '4'
    d[k + 1] = F('slidenum')


def d1_text_date(d):
    replace_in(d, '2026년 3분기 실적 보고', '2026. 10. 15.', '2026. 10. 15.', '2026. 10. 20.')


def d1_type(d):
    replace_in(d, '4분기 계획', F('datetime4'), F('datetime4'), F('datetime5'))


def d1_delete(d):
    delete_slot(d, '지역별 실적', 'number')


def d1_shape(d):
    replace_in(d, '문의', '재무팀 · 내선 3120', '재무팀 · 내선 3120', '재무팀 · 내선 3120 · 페이지 ' + F('slidenum'))


SPEC1 = dict(
    doc=D1, fm=PRES_FM, images=['media/image1.png'],
    read=('report1-q1',
          'On the 지역별 실적 slide, which slot holds the slide number, and which date type does the date on the '
          '4분기 계획 slide use? Answer as `ANSWER: <slot> | <type>`.'),
    read_expect='ANSWER: number | datetime4',
    write=('report1-w',
           'Add a new slide at the end of the deck, layout Title and Content, holding in this order: the title slot '
           'with the text 감사합니다; the body slot with the text 문의: 재무팀; the date slot holding a date that '
           'PowerPoint keeps up to date, in the form 2026. 12. 5.; the number slot holding the slide number. Write '
           'no box or formatting on the markers.', d1_write),
    edits=[
        ('report1-e1',
         'On the 4분기 계획 slide, the slide number is typed as 4. Make it a slide number that PowerPoint keeps up to '
         'date instead.', d1_number),
        ('report1-e2', 'On the first slide, change the date to 2026. 10. 20.', d1_text_date),
        ('report1-e3',
         'On the 4분기 계획 slide, make the date show in the form 2026/12/5 instead, still kept up to date by '
         'PowerPoint.', d1_type),
        ('report1-e4', 'Remove the slide number from the 지역별 실적 slide.', d1_delete),
        ('report1-e5',
         'In the text box on the 문의 slide, add ` · 페이지 ` and then the slide number (kept up to date by '
         'PowerPoint) at the end of its text, so it reads 재무팀 · 내선 3120 · 페이지 <the slide number>.', d1_shape),
    ],
    refuse=[('report1-r',
             'On the 매출 요약 slide, make the footer show the total number of slides in the deck, updated '
             'automatically when slides are added.',
             'PowerPoint has no field for the number of slides: its fields are the slide number and the date')],
)

D2 = deck(
    ['layout: Title Slide',
     marker('title', TS, 44),
     '스마트 텀블러 T-1 출시 계획',
     marker('subtitle', TS, 24),
     '상품기획팀 · 2026년 12월',
     marker('footer', TS, 12),
     '대외비'],
    ['layout: Title Only',
     marker('title', TO, 36),
     '출시 일정',
     shape('s3', 'TextBox 2', (66, 160, 828, 120), 24, '1차 사전 판매: 12월 15일<p/>정식 출시: 2027년 1월 5일'),
     shape('s4', 'TextBox 3', (780, 500, 150, 29), 12, '페이지 %s / 12' % F('slidenum'))],
    ['layout: Title and Content',
     marker('title', TC, 36),
     '가격 정책',
     marker('body', TC, 24),
     '- T-1 미니 29,000원',
     '- T-1 35,000원',
     '- T-1 맥스 42,000원',
     shape('s4', 'TextBox 3', (780, 500, 150, 29), 12, '페이지 3 / 12')],
    ['layout: Two Content',
     marker('title', TW, 36),
     '경쟁사 비교',
     marker('left', TW, 24),
     '- T-1: 보온 12시간',
     marker('right', TW, 24),
     '- A사 제품: 보온 8시간',
     shape('s5', 'TextBox 4', (780, 500, 150, 29), 12, '페이지 %s / 12' % F('slidenum')),
     '::notes::',
     '자료 기준일: 2026. 11. 30.'],
    ['layout: Title Only',
     marker('title', TO, 36),
     '다음 단계',
     shape('s3', 'TextBox 2', (66, 160, 828, 80), 24, '최종 승인: 12월 10일')],
)


def d2_write(d):
    append_slide(d, ['layout: Title Only',
                     '::title::',
                     'Q&A',
                     '<shape box="780 500 150 29">페이지 %s / 12</shape>' % F('slidenum')])


def d2_number(d):
    replace_in(d, '가격 정책', '페이지 3 / 12', '페이지 3 / 12', '페이지 %s / 12' % F('slidenum'))


def d2_total(d):
    for title in ('출시 일정', '가격 정책', '경쟁사 비교'):
        replace_in(d, title, '페이지 ', ' / 12</shape>', ' / 6</shape>')


def d2_date_slot(d):
    insert_after(d, '출시 일정', '출시 일정', ['::date::', F('datetime4')])


def d2_move(d):
    replace_in(d, '출시 일정', '페이지 ', 'box="780 500 150 29"', 'box="66 500 150 29"')


def d2_notes(d):
    insert_after(d, '경쟁사 비교', '자료 기준일: 2026. 11. 30.', ['작성일: ' + F('datetime1')])


SPEC2 = dict(
    doc=D2, fm=PRES_FM, images=['media/image1.png'],
    read=('launch2-q1',
          'Which slides have a page text box whose number is a slide number that PowerPoint keeps up to date (not a '
          'typed number)? Answer as `ANSWER: <slide titles in slide order, separated by commas>`.'),
    read_expect='ANSWER: 출시 일정, 경쟁사 비교',
    write=('launch2-w',
           'Add a new slide at the end of the deck, layout Title Only, holding in this order: the title slot with the '
           'text Q&A (no box or formatting on its marker); then a new text box, box 780 500 150 29, with no other '
           'attributes, whose text is 페이지, a space, the slide number kept up to date by PowerPoint, then a space '
           'and / 12.', d2_write),
    edits=[
        ('launch2-e1',
         'On the 가격 정책 slide, the page text box\'s number is typed (3). Make it a slide number that PowerPoint '
         'keeps up to date, keeping the text around it.', d2_number),
        ('launch2-e2', 'The deck will have 6 slides: change / 12 to / 6 in every page text box.', d2_total),
        ('launch2-e3',
         'On the 출시 일정 slide, add the date slot right after the title\'s text, with no box or formatting on its '
         'marker, holding a date that PowerPoint keeps up to date, in the form 2026년 12월 5일.', d2_date_slot),
        ('launch2-e4', 'On the 출시 일정 slide, move the page text box to the box 66 500 150 29.', d2_move),
        ('launch2-e5',
         'In the notes of the 경쟁사 비교 slide, add a line at the end: 작성일: followed by a space and a date that '
         'PowerPoint keeps up to date, in the form 2026. 12. 5.', d2_notes),
    ],
    refuse=[('launch2-r',
             'On the 다음 단계 slide, add to the text box a date that PowerPoint keeps up to date showing only the '
             'year (2026).',
             'no date type shows the year alone')],
)

D3 = deck(
    ['layout: Title Slide',
     marker('title', TS, 44),
     '2027 신입사원 입문 교육',
     marker('subtitle', TS, 24),
     '인재개발팀',
     marker('date', TS, 12),
     F('datetime4')],
    ['layout: Title and Content',
     marker('title', TC, 36),
     '교육 안내',
     marker('body', TC, 24),
     '- 교육 기간: 1월 5일 ~ 1월 9일',
     '- 이 자료는 %s 기준입니다.' % F('datetime4'),
     marker('footer', TC, 12),
     '인재개발팀',
     marker('number', TC, 12),
     F('slidenum')],
    ['layout: Title Only',
     marker('title', TO, 36),
     '회사 소개',
     '<picture id="s4" name="Picture 3" box="820 20 100 40" src="media/image1.png" alt="회사 로고"/>',
     shape('s5', 'TextBox 4', (66, 160, 828, 80), 24, '설립 2009년 · 임직원 420명'),
     marker('number', TO, 12),
     '3'],
    ['layout: Title and Content',
     marker('title', TC, 36),
     '교육 일정',
     marker('body', TC, 24),
     '- 1월 5일: 입문 교육',
     '- 1월 6일: 직무 교육',
     '- 1월 7일: 현장 견학',
     marker('footer', TC, 12),
     '인재개발팀',
     marker('number', TC, 12),
     F('slidenum')],
    ['layout: Title Only',
     marker('title', TO, 36),
     '문의',
     shape('s3', 'TextBox 2', (66, 160, 828, 80), 20, '인재개발팀 · 내선 2041')],
)


def d3_write(d):
    append_slide(d, ['layout: Two Content',
                     '::title::',
                     '교육장 안내',
                     '::left::',
                     '- 판교 본사 3층',
                     '::right::',
                     '- 주차 지원 없음',
                     '::footer::',
                     '인재개발팀',
                     '::number::',
                     F('slidenum')])


def d3_type(d):
    replace_in(d, '교육 안내', '이 자료는', F('datetime4'), F('datetime1'))


def d3_move(d):
    set_line(d, '교육 안내', '이 자료는', '- %s 기준 자료입니다.' % F('datetime4'))


def d3_delete(d):
    delete_slot(d, '2027 신입사원 입문 교육', 'date')


def d3_number(d):
    k = find(d, '회사 소개', '::number ')
    assert d[k + 1] == '3'
    d[k + 1] = F('slidenum')


SPEC3 = dict(
    doc=D3, fm=PRES_FM, images=['media/image1.png'],
    read=('training3-q1',
          'Which date type does the date in the body of the 교육 안내 slide use, and on which slide is the slide '
          'number typed rather than kept up to date by PowerPoint (its title)? Answer as `ANSWER: <type> | '
          '<title>`.'),
    read_expect='ANSWER: datetime4 | 회사 소개',
    write=('training3-w',
           'Add a new slide at the end of the deck, layout Two Content, holding in this order: the title slot with '
           'the text 교육장 안내; the left slot with the list item 판교 본사 3층; the right slot with the list item '
           '주차 지원 없음; the footer slot with the text 인재개발팀; the number slot holding the slide number. Write '
           'no box or formatting on the markers.', d3_write),
    edits=[
        ('training3-e1',
         'In the body of the 교육 안내 slide, make the date show in the form 2026. 12. 5. instead, still kept up to '
         'date by PowerPoint.', d3_type),
        ('training3-e2',
         'In the body of the 교육 안내 slide, rewrite the second list item so that it starts with the date and '
         'reads <the date> 기준 자료입니다. (the same date, kept up to date).', d3_move),
        ('training3-e3', 'Remove the date from the first slide.', d3_delete),
        ('training3-e4',
         'On the 회사 소개 slide, the slide number is typed as 3. Make it a slide number that PowerPoint keeps up to '
         'date instead.', d3_number),
    ],
    refuse=[('training3-r1',
             'On the 회사 소개 slide, put the slide number into the logo picture\'s alt text, so that it reads '
             '회사 로고 and the slide number, kept up to date.',
             'a field is text in a slot or a text box, and a picture\'s alt text is an attribute'),
            ('training3-r2',
             'In the text box on the 문의 slide, add the presentation\'s file name after the extension number, as a '
             'field that PowerPoint updates when the file is renamed.',
             'PowerPoint has no file name field: its fields are the slide number and the date')],
)

SPECS = {('pres-fields', 1): SPEC1, ('pres-fields', 2): SPEC2, ('pres-fields', 3): SPEC3}


def spec(decision, rep):
    return SPECS[decision, rep]


def slide_objects(items):
    out = [[]]
    for it in items:
        if it == '---':
            out.append([])
            continue
        m = re.match(r'^<(?:shape|picture|keep)\s+id="([^"]*)"\s+name="([^"]*)"', it)
        if m:
            out[-1].append([m.group(1), m.group(2)])
    return out
