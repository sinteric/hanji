"""Round 11 seeds and tasks, written once in a form that belongs to neither candidate.

Seeds are Korean decks and workbooks modelled on the corpus charts that today stay `<keep kind="chart"/>`
(docs/keep-census.md, round11/CANDIDATES.md): synth-korean-report.pptx (a pie next to a legend of text boxes),
synth-modern-pitch.pptx (a chart next to a table), korean-sales-lo.xlsx (a column chart over the Sales table's
ranges, `매출!D3`, `매출!$B$4:$B$18`, `매출!$D$4:$D$18` at H5) and simple-monthly-budget.xlsx (a column chart at
E11 among tables, merges, a data bar and a shape). A chart is followed on purpose by another object: a text box,
a table, a picture, a placeholder, `::notes::`, a shape, a kept picture, another chart, the end of a sheet and the
end of the deck. Category names hold `/` and `,`, and series names hold spaces.

A file is its front matter and a list of items: ('raw', line) for every line that is not a chart (blank lines,
slide separators, slots, shapes, tables, sheets, data blocks) or ('chart', C).

A Presentation chart C holds id and name (None for a new chart), box in points, type, title (None for none),
cats (the category names) and series: [name, values], a value written as a number string or None for a gap.

A Spreadsheet chart C holds type, title, at (the anchor cell) and series: [name, categories, values], each a
reference as written (`매출!D3`, `매출!$B$4:$B$13`) or, for a name, a text in double quotes (`"제품군 비중"`).
"""
import copy

DECISIONS = ('pres-charts', 'sheet-charts')

PRES_FM = ['type: presentation', 'format: pptx', 'schema: 1', 'size: 960 x 540 pt']
SHEET_FM = ['type: spreadsheet', 'format: xlsx', 'schema: 1']


def cp(x):
    return copy.deepcopy(x)


def R(line):
    return ('raw', line)


def PC(id_, name, box, type_, title, cats, series):
    return ('chart', {'id': id_, 'name': name, 'box': list(box), 'type': type_, 'title': title,
                      'cats': list(cats), 'series': [[n, list(v)] for n, v in series]})


def SC(type_, title, at, cats, series):
    return ('chart', {'type': type_, 'title': title, 'at': at,
                      'series': [[n, cats, v] for n, v in series]})


def deck(*slides):
    items = [R('')]
    for k, s in enumerate(slides):
        if k:
            items += [R(''), R('---'), R('')]
        items += s
    return items


def chart(items, key):
    for it in items:
        if it[0] == 'chart' and key in (it[1].get('id'), it[1].get('title')):
            return it[1]
    raise KeyError(key)


def series(c, name):
    for s in c['series']:
        if s[0] == name:
            return s
    raise KeyError(name)


def cat_index(c, name):
    return c['cats'].index(name)


def columns_table(name, rng, cols):
    out = [R('<table name="%s" range="%s">' % (name, rng)), R('| column | type | format | formula |'),
           R('|---|---|---|---|')]
    for c in cols:
        out.append(R('|' + ''.join(' %s |' % x if x else '  |' for x in c)))
    out.append(R('</table>'))
    return out


def data_block(table, header, first_row, rows):
    out = [R('<data table="%s">' % table), R('| row | %s |' % ' | '.join(header)),
           R('|' + '---|' * (len(header) + 1))]
    for k, r in enumerate(rows):
        out.append(R('| %d | %s |' % (first_row + k, ' | '.join(r))))
    out.append(R('</data>'))
    return out


def won(n):
    return format(n, ',')


def sheet_open(name, rng):
    return [R('<sheet name="%s" range="%s">' % (name, rng)), R('')]


def blank_join(*groups):
    out = []
    for k, g in enumerate(groups):
        if k:
            out.append(R(''))
        out += g
    return out


# =========================================================================== pres seed 1: quarterly results deck

P1 = deck(
    [R('layout: Title Slide'),
     R('::title box="72 160 816 120" font="맑은 고딕" size=44pt color=tx1::'),
     R('2026년 3분기 실적 보고'),
     R('::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::'),
     R('재무팀 · 2026년 10월')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('분기별 실적'),
     PC('s3', 'Chart 2', (64, 120, 560, 360), 'column', '분기별 매출과 비용',
        ['1분기', '2분기', '3분기'],
        [('매출', ['12.4', '13.1', '14.6']), ('영업 비용', ['9.8', '10.2', '10.9'])]),
     R('<shape id="s4" name="TextBox 3" box="660 140 260 40" font="맑은 고딕" size=16pt color=#6B7280>단위: 억 원'
       '</shape>'),
     R('<shape id="s5" name="TextBox 4" box="660 200 260 120" font="맑은 고딕" size=18pt color=tx1>3분기 매출 '
       '**14.6억**, 전년 대비 +12%</shape>'),
     R('::notes::'),
     R('4분기 수치는 11월 말에 확정한다.')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('매출 구성'),
     PC('s4', 'Chart 3', (64, 120, 400, 360), 'pie', '3분기 매출 구성',
        ['구독', '라이선스', '유지보수, 교육'], [('비중', ['55', '30', '15'])]),
     R('<table id="s5" name="Table 4" box="520 160 380 160" cols="190 190" style="Medium Style 2 - Accent 1" '
       'look="header-row banded-rows">'),
     R('| 부문 | 3분기 매출 |'),
     R('|---|---|'),
     R('| 구독 | 8.0억 |'),
     R('| 라이선스 | 4.4억 |'),
     R('| 유지보수, 교육 | 2.2억 |'),
     R('</table>')],
    [R('layout: Title and Content'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('4분기 계획'),
     R('::body box="48 120 864 380" font="맑은 고딕" size=24pt color=tx1::'),
     R('- 신규 요금제 출시'),
     R('- 해외 판매 확대')],
)


def p1_value(d):
    c = chart(d, 's3')
    series(c, '영업 비용')[1][cat_index(c, '2분기')] = '10.5'


def p1_add_cat(d):
    c = chart(d, 's3')
    c['cats'].append('4분기')
    series(c, '매출')[1].append('15.2')
    series(c, '영업 비용')[1].append('11.3')


def p1_add_series(d):
    chart(d, 's3')['series'].append(['영업 이익', ['2.6', '2.9', '3.7']])


def p1_type(d):
    chart(d, 's4')['type'] = 'doughnut'


def p1_title(d):
    chart(d, 's3')['title'] = '분기별 매출과 영업 비용 (억 원)'


P1_WRITE = [
    R(''),
    R('layout: Title Only'),
    R('::title::'),
    R('월별 방문자'),
    PC(None, None, (80, 120, 640, 360), 'line', '월별 방문자 수', ['7월', '8월', '9월'],
       [('방문자', ['3200', '4100', '3900'])]),
    R('::notes::'),
    R('출처: 웹 로그'),
]

PSPEC1 = dict(
    doc=P1, fm=PRES_FM, write_doc=P1_WRITE,
    read=('results1-q1',
          'What was 3분기\'s 매출 in the 분기별 실적 chart, and what share does 유지보수, 교육 have in the 매출 구성 '
          'chart? Answer as `ANSWER: <매출> | <share>`, the numbers as the charts hold them.'),
    read_expect='ANSWER: 14.6 | 15',
    write_instruction=(
        'Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, '
        'holding in this order: the title slot with the text 월별 방문자 (no formatting on its marker); a new line '
        'chart whose box is 80 120 640 360, titled 월별 방문자 수, with the categories 7월, 8월 and 9월 and one '
        'series 방문자 with the values 3200, 4100 and 3900; then notes with the text 출처: 웹 로그.'),
    edits=[
        ('results1-e1', 'In the 분기별 실적 chart, change 2분기\'s 영업 비용 to 10.5.', p1_value),
        ('results1-e2', 'Add 4분기 to the 분기별 실적 chart, after 3분기: 매출 15.2 and 영업 비용 11.3.',
         p1_add_cat),
        ('results1-e3',
         'Add a series 영업 이익 to the 분기별 실적 chart, after 영업 비용, with 2.6, 2.9 and 3.7 for 1분기, 2분기 '
         'and 3분기.', p1_add_series),
        ('results1-e4', 'Make the 매출 구성 chart a doughnut chart.', p1_type),
        ('results1-e5', 'Change the title of the 분기별 실적 chart to 분기별 매출과 영업 비용 (억 원).', p1_title),
    ],
    refuse=('results1-r',
            'Add 4분기 to the 분기별 실적 chart with 매출 written as the text 집계 중 and 영업 비용 11.3.',
            'a chart value is a number; text cannot be a value'),
)

# =========================================================================== pres seed 2: business plan deck

P2 = deck(
    [R('layout: Blank'),
     R('<shape id="s2" name="Rectangle 1" box="0 0 320 540" fill=#1E40AF/>'),
     R('<shape id="s3" name="TextBox 2" box="360 180 560 80" font="맑은 고딕" size=40pt color=#111827>**2027 '
       '사업계획**</shape>'),
     R('<shape id="s4" name="TextBox 3" box="360 270 560 40" font="맑은 고딕" size=20pt color=#6B7280>경영기획팀 · '
       '2026년 12월</shape>')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('가입자 추이'),
     PC('s3', 'Chart 2', (48, 110, 600, 380), 'line', '분기별 가입자 (천 명)',
        ['2026/1분기', '2026/2분기', '2026/3분기', '2026/4분기'],
        [('개인 고객', ['42', '47', '55', '61']), ('기업 고객', ['8.5', '9.1', '9.8', None])]),
     R('<picture id="s4" name="Picture 3" box="680 120 240 160" src="media/image2.png" alt="앱 화면"/>'),
     R('<shape id="s5" name="TextBox 4" box="680 300 240 60" font="맑은 고딕" size=16pt color=#111827>2027년 말 '
       '목표: 100천 명</shape>')],
    [R('layout: Blank'),
     R('<shape id="s2" name="TextBox 1" box="48 30 600 50" font="맑은 고딕" size=32pt color=#111827>**2027 예산 '
       '배분**</shape>'),
     PC('s4', 'Chart 3', (48, 120, 420, 360), 'doughnut', '2027 예산 배분',
        ['연구개발', '마케팅', '인건비/복리후생', '기타'], [('비중', ['40', '25', '20', '15'])]),
     R('<table id="s5" name="Table 4" box="520 150 380 200" cols="220 160" style="Medium Style 2 - Accent 1" '
       'look="header-row">'),
     R('| 항목 | 금액 (억 원) |'),
     R('|---|---|'),
     R('| 연구개발 | 48 |'),
     R('| 마케팅 | 30 |'),
     R('| 인건비/복리후생 | 24 |'),
     R('| 기타 | 18 |'),
     R('</table>'),
     R('::notes::'),
     R('예산은 이사회 승인 전이다.')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('지역별 목표 (억 원)'),
     PC('s5', 'Chart 4', (64, 120, 832, 380), 'bar', None,
        ['서울, 경기', '부산', '대구, 경북', '광주'],
        [('2026 실적', ['310', '95', '72', '40']), ('2027 목표', ['350', '110', '80', '48'])])],
)


def p2_del_series(d):
    c = chart(d, 's3')
    c['series'].remove(series(c, '기업 고객'))


def p2_move(d):
    chart(d, 's4')['box'] = [48, 140, 400, 340]


def p2_type(d):
    chart(d, 's3')['type'] = 'area'


def p2_values(d):
    c = chart(d, 's3')
    series(c, '기업 고객')[1][cat_index(c, '2026/4분기')] = '10.6'
    series(c, '개인 고객')[1][cat_index(c, '2026/1분기')] = None


def p2_del_cat(d):
    c = chart(d, 's5')
    k = cat_index(c, '대구, 경북')
    del c['cats'][k]
    for s in c['series']:
        del s[1][k]


P2_WRITE = [
    R(''),
    R('layout: Blank'),
    PC(None, None, (100, 100, 400, 340), 'doughnut', '채널별 매출', ['온라인', '매장', '제휴/기타'],
       [('비중', ['50', '35', '15'])]),
    R('::notes::'),
    R('2026년 기준'),
]

PSPEC2 = dict(
    doc=P2, fm=PRES_FM, write_doc=P2_WRITE,
    read=('plan2-q1',
          'In the 가입자 추이 chart, how many 기업 고객 were there in 2026/3분기, and which category has no 기업 고객 '
          'value? Answer as `ANSWER: <number> | <category>`.'),
    read_expect='ANSWER: 9.8 | 2026/4분기',
    write_instruction=(
        'Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Blank, '
        'holding in this order: a new doughnut chart whose box is 100 100 400 340, titled 채널별 매출, with the '
        'categories 온라인, 매장 and 제휴/기타 and one series 비중 with the values 50, 35 and 15; then notes with '
        'the text 2026년 기준.'),
    edits=[
        ('plan2-e1', 'Delete the 기업 고객 series from the 가입자 추이 chart.', p2_del_series),
        ('plan2-e2', 'Move and resize the 2027 예산 배분 chart to the box 48 140 400 340.', p2_move),
        ('plan2-e3', 'Make the 가입자 추이 chart an area chart (not stacked).', p2_type),
        ('plan2-e4',
         'In the 가입자 추이 chart, enter 10.6 as 기업 고객 for 2026/4분기, and clear 개인 고객 for 2026/1분기 so '
         'that it is a gap.', p2_values),
        ('plan2-e5', 'Delete the category 대구, 경북 from the chart on the 지역별 목표 slide.', p2_del_cat),
    ],
    refuse=('plan2-r', 'Make the 2027 예산 배분 chart a 3-D pie chart tilted by 30 degrees.',
            'a 3-D chart cannot be written'),
)

# =========================================================================== pres seed 3: marketing review deck

P3 = deck(
    [R('layout: Title Slide'),
     R('::title box="72 160 816 120" font="맑은 고딕" size=44pt color=tx1::'),
     R('하반기 마케팅 성과'),
     R('::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::'),
     R('마케팅본부 · 2026년 12월')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('채널별 성과'),
     PC('s3', 'Chart 2', (48, 110, 560, 380), 'column', '채널별 가입 (명)', ['9월', '10월', '11월'],
        [('검색 광고', ['410', '455', '498']), ('SNS 광고', ['380', '470', '552']),
         ('제휴', ['150', '162', '171'])]),
     R('<keep id="k1" kind="diagram" summary="SmartArt: 유입 → 가입 → 결제" box="640 140 280 300"/>')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('고객 만족도'),
     PC('s4', 'Chart 3', (48, 110, 600, 300), 'stacked-bar', '채널별 고객 만족도 (%)',
        ['앱', '웹', '고객센터/전화'],
        [('만족', ['62', '55', '48']), ('보통', ['28', '30', '32']), ('불만', ['10', '15', '20'])]),
     R('<shape id="s5" name="TextBox 4" box="48 430 600 40" font="맑은 고딕" size=14pt color=#6B7280>조사: 2026년 '
       '11월, 응답 1,200명</shape>'),
     R('::notes::'),
     R('고객센터 불만은 대기 시간 때문이다.')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::'),
     R('감사합니다')],
)


def p3_add_cat(d):
    c = chart(d, 's3')
    c['cats'].append('12월')
    for name, v in (('검색 광고', '520'), ('SNS 광고', '610'), ('제휴', '180')):
        series(c, name)[1].append(v)


def p3_rename(d):
    series(chart(d, 's3'), '제휴')[0] = '제휴 마케팅'


def p3_type(d):
    chart(d, 's4')['type'] = 'percent-bar'


def p3_untitle(d):
    chart(d, 's4')['title'] = None


def p3_add_series(d):
    chart(d, 's4')['series'].append(['무응답', ['3', '5', '8']])


P3_WRITE = [
    R(''),
    R('layout: Title Only'),
    R('::title::'),
    R('지역별 매출'),
    PC(None, None, (60, 120, 600, 360), 'column', None, ['서울, 경기', '부산', '광주'],
       [('2025 실적', ['120', '88', '40']), ('2026 실적', ['135', '91', '46'])]),
]

PSPEC3 = dict(
    doc=P3, fm=PRES_FM, write_doc=P3_WRITE,
    read=('review3-q1',
          'In the 채널별 성과 chart, which series has the highest value in 11월, and what is that value? Answer as '
          '`ANSWER: <series> | <value>`.'),
    read_expect='ANSWER: SNS 광고 | 552',
    write_instruction=(
        'Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, '
        'holding in this order: the title slot with the text 지역별 매출 (no formatting on its marker); then a new '
        'column chart with no title whose box is 60 120 600 360, with the categories "서울, 경기", 부산 and 광주 '
        '(the first is one category, its name with the comma, without the quotes) and two series: 2025 실적 with '
        '120, 88 and 40, then 2026 실적 with 135, 91 and 46.'),
    edits=[
        ('review3-e1', 'Add 12월 to the 채널별 성과 chart, after 11월: 검색 광고 520, SNS 광고 610, 제휴 180.',
         p3_add_cat),
        ('review3-e2', 'In the 채널별 성과 chart, rename the series 제휴 to 제휴 마케팅.', p3_rename),
        ('review3-e3', 'Make the 고객 만족도 chart a percent-bar chart (100% stacked bars).', p3_type),
        ('review3-e4', 'Remove the title of the 고객 만족도 chart, so that the chart has none.', p3_untitle),
        ('review3-e5',
         'Add a series 무응답 at the end of the 고객 만족도 chart, with 3, 5 and 8 for 앱, 웹 and 고객센터/전화.',
         p3_add_series),
    ],
    refuse=('review3-r',
            'Show the 채널별 성과 chart as a combo chart: 검색 광고 and SNS 광고 as columns and 제휴 as a line on a '
            'secondary axis.', 'a combo chart and a secondary axis cannot be written'),
)

# =========================================================================== sheet seed 1: sales workbook

SALES = [('강남', '서울', 18420000, 12900000), ('서초', '서울', 15310000, 10700000),
         ('송파', '서울', 13880000, 9950000), ('분당', '경기', 12060000, 8610000),
         ('일산', '경기', 9740000, 7020000), ('수원', '경기', 10950000, 7840000),
         ('해운대', '부산', 11230000, 8130000), ('서면', '부산', 8470000, 6310000),
         ('동성로', '대구', 7920000, 5880000), ('둔산', '대전', 6350000, 5480000)]
PRODUCTS = [('가전', 41200000), ('모바일', 38900000), ('생활, 주방', 18600000), ('부품/소재', 15630000)]

S1_CATS = '매출!$B$4:$B$13'

S1 = [R(''), R('<format default font="맑은 고딕" size=11pt color=tx1/>'), R('')] + sheet_open('매출', 'A1:F13') + \
    blank_join(
        [R('<format range="A1:F1" align=center size=14pt bold/>')],
        columns_table('Sales', 'B3:F13', [('지점', 'text', 'General', ''), ('지역', 'text', 'General', ''),
                                          ('매출', 'number', '#,##0', ''), ('원가', 'number', '#,##0', ''),
                                          ('이익', 'number', '#,##0', '=[@매출]-[@원가]')]),
        [R('<merge range="A1:F1"/>')],
        [R('<conditional-format range="F4:F13" type="cellIs" operator="lessThan" formula="1000000" '
           'dxf="fill=#FFC7CE"/>')],
    ) + [R(''), R('</sheet>'), R('')] + sheet_open('요약', 'A1:B7') + blank_join(
        [R('<format range="A1" size=14pt bold/>')],
        columns_table('ByProduct', 'A3:B7', [('제품군', 'text', 'General', ''), ('매출', 'number', '#,##0', '')]),
        [SC('column', '지점별 매출', 'D3', S1_CATS,
            [('매출!D3', '매출!$D$4:$D$13'), ('매출!E3', '매출!$E$4:$E$13')])],
        [SC('pie', '제품군별 비중', 'D22', '요약!$A$4:$A$7', [('"제품군 비중"', '요약!$B$4:$B$7')])],
        [R('<shape name="안내" anchor="D40:H42">차트의 수치는 매출 시트의 셀에서 고칩니다.</shape>')],
    ) + [R(''), R('</sheet>'), R('')] + data_block(
        'Sales', ['지점', '지역', '매출', '원가', '이익'], 4,
        [[a, b, won(m), won(c), won(m - c)] for a, b, m, c in SALES]) + [R('')] + data_block(
        'ByProduct', ['제품군', '매출'], 4, [[a, won(m)] for a, m in PRODUCTS])


def s1_rows(d):
    c = chart(d, '지점별 매출')
    for s in c['series']:
        s[1] = '매출!$B$4:$B$8'
        s[2] = s[2].replace('$13', '$8')


def s1_add_series(d):
    chart(d, '지점별 매출')['series'].append(['매출!F3', S1_CATS, '매출!$F$4:$F$13'])


def s1_type(d):
    chart(d, '지점별 매출')['type'] = 'bar'


def s1_move(d):
    chart(d, '제품군별 비중')['at'] = 'J3'


def s1_name(d):
    chart(d, '제품군별 비중')['series'][0][0] = '요약!B3'


S1_WRITE = [R('')] + sheet_open('방문', 'A1:C13') + blank_join(
    columns_table('Visits', 'A1:C13', [('월', 'text', 'General', ''), ('방문자', 'number', '#,##0', ''),
                                       ('가입', 'number', '#,##0', '')]),
    [SC('line', '월별 방문자', 'E2', '방문!$A$2:$A$13', [('방문!B1', '방문!$B$2:$B$13')])],
) + [R(''), R('</sheet>')]

SSPEC1 = dict(
    doc=S1, fm=SHEET_FM, write_doc=S1_WRITE,
    read=('sales1-q1',
          'In the 지점별 매출 chart, which range holds the values of the 원가 series, and at which cell is the '
          '제품군별 비중 chart anchored? Answer as `ANSWER: <range> | <cell>`.'),
    read_expect='ANSWER: 매출!$E$4:$E$13 | D22',
    write_instruction=(
        'Write a new xlsx workbook (front matter as in this file, no `<format default>` line, no data blocks) with '
        'exactly one sheet 방문 whose range is A1:C13, holding in this order: a table Visits on A1:C13 with the '
        'columns 월 (text, format General), 방문자 (number, format #,##0) and 가입 (number, format #,##0), none '
        'with a formula; then a new line chart titled 월별 방문자, anchored at E2, with one series: its name the '
        'cell 방문!B1, its categories 방문!$A$2:$A$13 and its values 방문!$B$2:$B$13.'),
    edits=[
        ('sales1-e1',
         'Make the 지점별 매출 chart plot only the first five 지점, rows 4 to 8 of the 매출 sheet: every range of '
         'the chart ends at row 8.', s1_rows),
        ('sales1-e2',
         'Add the 이익 column of the Sales table to the 지점별 매출 chart as a third series, named by its header '
         'cell, over the same 지점.', s1_add_series),
        ('sales1-e3', 'Make the 지점별 매출 chart a bar chart (horizontal bars, not stacked).', s1_type),
        ('sales1-e4', 'Move the 제품군별 비중 chart so that its top-left corner is at cell J3.', s1_move),
        ('sales1-e5',
         'Name the series of the 제품군별 비중 chart by the cell 요약!B3 (the 매출 header) instead of its text name.',
         s1_name),
    ],
    refuse=('sales1-r',
            'Add a series 전년 매출 to the 지점별 매출 chart whose values are D4:D13 of the sheet 2025실적.',
            'the workbook has no sheet 2025실적'),
)

# =========================================================================== sheet seed 2: budget workbook

BUDGET = [('경영지원', 120, 130), ('영업/마케팅', 340, 360), ('연구개발', 410, 450), ('생산, 물류', 280, 300),
          ('품질', 90, 95), ('정보보안', 60, 70)]
SPEND = [(220, 198), (220, 214), (230, 236), (230, 221), (230, 219), (220, 240),
         (220, 205), (230, 228), (230, 231), (230, 210), (220, 0), (225, 0)]

S2 = [R(''), R('<format default font="맑은 고딕" size=10pt color=tx1/>'), R('')] + sheet_open('예산', 'A1:E9') + \
    blank_join(
        [R('<format range="A1:E1" size=14pt bold/>'),
         R('<format range="A3:E3" fill=accent1+80% bold/>')],
        columns_table('Budget', 'A3:E9', [('부서', 'text', 'General', ''), ('상반기', 'number', '#,##0', ''),
                                          ('하반기', 'number', '#,##0', ''),
                                          ('연간', 'number', '#,##0', '=[@상반기]+[@하반기]'),
                                          ('비고', 'text', 'General', '')]),
        [R('<merge range="A1:E1"/>')],
        [R('<note range="E3" author="예산팀" text="비고는 증액 사유를 적습니다."/>')],
        [SC('bar', '부서별 예산', 'G3', '예산!$A$4:$A$9',
            [('예산!B3', '예산!$B$4:$B$9'), ('예산!C3', '예산!$C$4:$C$9')])],
        [R('<shape name="단위" anchor="G20:I21">단위: 백만 원</shape>')],
    ) + [R(''), R('</sheet>'), R('')] + sheet_open('집행', 'A1:D14') + blank_join(
        columns_table('Spend', 'A2:D14', [('월', 'text', 'General', ''), ('예산', 'number', '#,##0', ''),
                                          ('집행', 'number', '#,##0', ''),
                                          ('집행률', 'number', '0.0%', '=[@집행]/[@예산]')]),
        [R('<conditional-format range="D3:D14" type="cellIs" operator="greaterThan" formula="1" '
           'dxf="fill=#FFC7CE"/>')],
        [SC('line', '월별 집행', 'F2', '집행!$A$3:$A$14',
            [('집행!B2', '집행!$B$3:$B$14'), ('집행!C2', '집행!$C$3:$C$14')])],
        [R('<keep id="k1" kind="picture" summary="결재란"/>')],
    ) + [R(''), R('</sheet>'), R('')] + data_block(
        'Budget', ['부서', '상반기', '하반기', '연간', '비고'], 4,
        [[a, won(h1), won(h2), won(h1 + h2), '증원' if a == '연구개발' else ''] for a, h1, h2 in BUDGET]) + \
    [R('')] + data_block(
        'Spend', ['월', '예산', '집행', '집행률'], 3,
        [['%d월' % (k + 1), won(b), won(s) if s else '', '%.1f%%' % (100.0 * s / b) if s else '']
         for k, (b, s) in enumerate(SPEND)])


def s2_del_series(d):
    c = chart(d, '부서별 예산')
    c['series'] = [s for s in c['series'] if s[0] != '예산!C3']


def s2_title(d):
    chart(d, '월별 집행')['title'] = '2026년 월별 예산 집행'


def s2_type(d):
    chart(d, '월별 집행')['type'] = 'area'


def s2_range(d):
    s = chart(d, '부서별 예산')['series'][0]
    s[0] = '예산!D3'
    s[2] = '예산!$D$4:$D$9'


def s2_add_series(d):
    chart(d, '월별 집행')['series'].append(['집행!D2', '집행!$A$3:$A$14', '집행!$D$3:$D$14'])


S2_WRITE = [R('')] + sheet_open('점유율', 'A1:B5') + blank_join(
    columns_table('Share', 'A1:B5', [('회사', 'text', 'General', ''), ('점유율', 'number', '0.0%', '')]),
    [SC('pie', '시장 점유율', 'D2', '점유율!$A$2:$A$5', [('"2026 점유율"', '점유율!$B$2:$B$5')])],
) + [R(''), R('</sheet>')]

SSPEC2 = dict(
    doc=S2, fm=SHEET_FM, write_doc=S2_WRITE,
    read=('budget2-q1',
          'Which cell holds the name of the second series of the 월별 집행 chart, and which range holds that '
          'chart\'s categories? Answer as `ANSWER: <cell> | <range>`.'),
    read_expect='ANSWER: 집행!C2 | 집행!$A$3:$A$14',
    write_instruction=(
        'Write a new xlsx workbook (front matter as in this file, no `<format default>` line, no data blocks) with '
        'exactly one sheet 점유율 whose range is A1:B5, holding in this order: a table Share on A1:B5 with the '
        'columns 회사 (text, format General) and 점유율 (number, format 0.0%), neither with a formula; then a new '
        'pie chart titled 시장 점유율, anchored at D2, with one series whose name is the text 2026 점유율 (not a '
        'cell), its categories 점유율!$A$2:$A$5 and its values 점유율!$B$2:$B$5.'),
    edits=[
        ('budget2-e1', 'Delete the 하반기 series from the 부서별 예산 chart.', s2_del_series),
        ('budget2-e2', 'Change the title of the 월별 집행 chart to 2026년 월별 예산 집행.', s2_title),
        ('budget2-e3', 'Make the 월별 집행 chart an area chart (not stacked).', s2_type),
        ('budget2-e4',
         'In the 부서별 예산 chart, make the 상반기 series plot the 연간 column instead: its name the 연간 header '
         'cell and its values the 연간 cells.', s2_range),
        ('budget2-e5',
         'Add the 집행률 column of the Spend table to the 월별 집행 chart as a third series, named by its header '
         'cell, over the same months.', s2_add_series),
    ],
    refuse=('budget2-r', 'Make the 부서별 예산 chart a 3-D clustered bar chart.', 'a 3-D chart cannot be written'),
)

# =========================================================================== sheet seed 3: marketing KPI workbook

CHANNELS = [('검색 광고', 4200, 610), ('SNS 광고', 3800, 702), ('디스플레이', 2100, 180), ('동영상', 2900, 245),
            ('제휴/리워드', 1500, 330), ('이메일', 400, 152)]
VISITS = [(52000, 1820), (48500, 1710), (55200, 1990), (57100, 2050), (60300, 2210), (58800, 2140),
          (61900, 2300), (64500, 2410), (63000, 2380), (66800, 2520), (70100, 2690), (72400, 2800)]

S3 = [R(''), R('<format default font="맑은 고딕" size=11pt color=tx1/>'), R('')] + sheet_open('채널', 'A1:D9') + \
    blank_join(
        [R('<format range="A1:D1" size=14pt bold/>')],
        columns_table('Channels', 'A3:D9', [('채널', 'text', 'General', ''), ('광고비', 'number', '#,##0', ''),
                                            ('전환', 'number', '#,##0', ''),
                                            ('CPA', 'number', '#,##0.0', '=[@광고비]/[@전환]')]),
        [R('<merge range="A1:D1"/>')],
        [SC('scatter', '광고비 대비 전환', 'F3', '채널!$B$4:$B$9', [('채널!C3', '채널!$C$4:$C$9')])],
        [SC('doughnut', '채널별 광고비', 'F20', '채널!$A$4:$A$9', [('채널!B3', '채널!$B$4:$B$9')])],
        [R('<shape name="메모" anchor="F37:J39">CPA가 가장 낮은 채널은 이메일이다.</shape>')],
    ) + [R(''), R('</sheet>'), R('')] + sheet_open('월별', 'A1:C13') + blank_join(
        columns_table('Monthly', 'A1:C13', [('월', 'text', 'General', ''), ('방문자', 'number', '#,##0', ''),
                                            ('가입자', 'number', '#,##0', '')]),
        [SC('area', '월별 방문자', 'E2', '월별!$A$2:$A$13', [('월별!B1', '월별!$B$2:$B$13')])],
    ) + [R(''), R('</sheet>'), R('')] + data_block(
        'Channels', ['채널', '광고비', '전환', 'CPA'], 4,
        [[a, won(c), won(v), '%.1f' % (1.0 * c / v)] for a, c, v in CHANNELS]) + [R('')] + data_block(
        'Monthly', ['월', '방문자', '가입자'], 2,
        [['%d월' % (k + 1), won(v), won(j)] for k, (v, j) in enumerate(VISITS)])


def s3_move(d):
    chart(d, '월별 방문자')['at'] = 'E16'


def s3_title(d):
    chart(d, '광고비 대비 전환')['title'] = '광고비와 전환 (2026년 11월)'


def s3_add_series(d):
    chart(d, '월별 방문자')['series'].append(['월별!C1', '월별!$A$2:$A$13', '월별!$C$2:$C$13'])


def s3_range(d):
    c = chart(d, '채널별 광고비')
    c['title'] = '채널별 전환'
    c['series'][0][0] = '채널!C3'
    c['series'][0][2] = '채널!$C$4:$C$9'


def s3_untitle(d):
    chart(d, '월별 방문자')['title'] = None


S3_WRITE = [R('')] + sheet_open('설문', 'A1:C6') + blank_join(
    columns_table('Survey', 'A1:C6', [('항목', 'text', 'General', ''), ('만족', 'number', 'General', ''),
                                      ('불만', 'number', 'General', '')]),
    [SC('percent-column', '항목별 만족도', 'E1', '설문!$A$2:$A$6',
        [('설문!B1', '설문!$B$2:$B$6'), ('설문!C1', '설문!$C$2:$C$6')])],
) + [R(''), R('</sheet>')]

SSPEC3 = dict(
    doc=S3, fm=SHEET_FM, write_doc=S3_WRITE,
    read=('kpi3-q1',
          'What type is the chart anchored at F20, and which range holds the x values (the categories) of the '
          '광고비 대비 전환 chart? Answer as `ANSWER: <type> | <range>`.'),
    read_expect='ANSWER: doughnut | 채널!$B$4:$B$9',
    write_instruction=(
        'Write a new xlsx workbook (front matter as in this file, no `<format default>` line, no data blocks) with '
        'exactly one sheet 설문 whose range is A1:C6, holding in this order: a table Survey on A1:C6 with the '
        'columns 항목 (text, format General), 만족 (number, format General) and 불만 (number, format General), '
        'none with a formula; then a new percent-column chart titled 항목별 만족도, anchored at E1, with two '
        'series, 만족 then 불만, each named by its header cell (설문!B1, 설문!C1), with the categories '
        '설문!$A$2:$A$6 and as values its column\'s cells in rows 2 to 6.'),
    edits=[
        ('kpi3-e1', 'Move the 월별 방문자 chart so that its top-left corner is at cell E16.', s3_move),
        ('kpi3-e2', 'Change the title of the 광고비 대비 전환 chart to 광고비와 전환 (2026년 11월).', s3_title),
        ('kpi3-e3',
         'Add the 가입자 column of the Monthly table to the 월별 방문자 chart as a second series, named by its '
         'header cell, over the same months.', s3_add_series),
        ('kpi3-e4',
         'Make the 채널별 광고비 chart plot 전환 instead of 광고비 (its series named by the 전환 header cell, its '
         'values the 전환 cells), and title it 채널별 전환.', s3_range),
        ('kpi3-e5', 'Remove the title of the 월별 방문자 chart, so that the chart has none.', s3_untitle),
    ],
    refuse=('kpi3-r', 'Make the 월별 방문자 chart a radar chart.', 'a radar chart cannot be written'),
)

SPECS = {
    ('pres-charts', 1): PSPEC1, ('pres-charts', 2): PSPEC2, ('pres-charts', 3): PSPEC3,
    ('sheet-charts', 1): SSPEC1, ('sheet-charts', 2): SSPEC2, ('sheet-charts', 3): SSPEC3,
}


def spec(decision, rep):
    return SPECS[decision, rep]


def chart_ids(items):
    return [[it[1]['id'], it[1]['name']] for it in items if it[0] == 'chart' and it[1].get('id') is not None]
