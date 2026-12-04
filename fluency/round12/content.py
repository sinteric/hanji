import copy

DECISIONS = ('sheet-pictures',)

SHEET_FM = ['type: spreadsheet', 'format: xlsx', 'schema: 1']


def cp(x):
    return copy.deepcopy(x)


def R(line):
    return ('raw', line)


def P(name, anchor, src, alt=None, crop=None, mask=None):
    return ('pic', {'name': name, 'anchor': anchor, 'src': src, 'crop': crop, 'mask': mask, 'alt': alt})


def pic(items, name):
    for it in items:
        if it[0] == 'pic' and it[1]['name'] == name:
            return it[1]
    raise KeyError(name)


def index_of(items, pred):
    for k, it in enumerate(items):
        if pred(it):
            return k
    raise KeyError('no such item')


def raw_index(items, needle):
    return index_of(items, lambda it: it[0] == 'raw' and needle in it[1])


def pic_index(items, name):
    return index_of(items, lambda it: it[0] == 'pic' and it[1]['name'] == name)


def insert_after(items, k, *new):
    for j, it in enumerate(new):
        items[k + 1 + 2 * j:k + 1 + 2 * j] = [R(''), it]


def delete_item(items, k):
    assert items[k - 1] == R('')
    del items[k - 1:k + 1]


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


def sheet_close():
    return [R(''), R('</sheet>'), R('')]


def blank_join(*groups):
    out = []
    for k, g in enumerate(groups):
        if k:
            out.append(R(''))
        out += g
    return out


def default_format(size):
    return [R(''), R('<format default font="맑은 고딕" size=%dpt color=tx1/>' % size), R('')]


PRODUCTS = [('A-100', 'HB-A100', 189000, ''), ('B-200', 'HB-B200', 249000, '신제품'),
            ('C-300', 'HB-C300', 329000, '시제품'), ('D-400', 'HB-D400', 99000, '')]
SALES = [('A-100', 41200000), ('B-200', 38900000), ('C-300', 18600000), ('D-400', 15630000)]

S1_IMAGES = ['media/image1.png', 'media/image2.jpeg', 'media/image3.jpeg', 'media/image4.png', 'media/image5.png']

S1 = default_format(11) + sheet_open('요약', 'A1:H22') + blank_join(
    [R('<format range="A1:F1" size=16pt bold/>')],
    [R('<merge range="A1:F1"/>')],
    columns_table('Summary', 'A3:C7', [('제품', 'text', 'General', ''), ('매출', 'number', '#,##0', ''),
                                       ('비중', 'number', '0.0%', '=[@매출]/SUM(Summary[매출])')]),
    [P('그림 1', 'G1:H3', 'media/image1.png', '한빛전자 로고')],
    [R('<chart name="차트 1" anchor="E5:L18" type=column title="제품별 매출" categories=요약!$A$4:$A$7 '
       'series="요약!B3: 요약!$B$4:$B$7"/>')],
    [R('<shape name="안내" anchor="A20:D22">수치는 제품 시트에서 고칩니다.</shape>')],
) + sheet_close() + sheet_open('제품', 'A1:D5') + blank_join(
    columns_table('Products', 'A1:D5', [('제품', 'text', 'General', ''), ('코드', 'text', 'General', ''),
                                        ('가격', 'number', '#,##0', ''), ('비고', 'text', 'General', '')]),
    [P('그림 2', 'F2:H8', 'media/image2.jpeg', '제품 "A-100" 정면')],
    [P('그림 3', 'F10:H16', 'media/image3.jpeg', '제품 B-200 정면')],
    [P('그림 4', 'J2:L8', 'media/image4.png', '제품 C-300, 측면 [시제품]', crop='0 0 0 12.5')],
    [R('<keep id="k1" kind="picture" summary="그룹: 결재란과 도장"/>')],
    [R('<shape name="설명" anchor="J10:M12">사진은 2026년 11월에 촬영했습니다.</shape>')],
) + sheet_close() + data_block(
    'Summary', ['제품', '매출', '비중'], 4,
    [[a, won(m), '%.1f%%' % (100.0 * m / sum(x[1] for x in SALES))] for a, m in SALES]) + [R('')] + data_block(
    'Products', ['제품', '코드', '가격', '비고'], 2, [[a, b, won(c), d] for a, b, c, d in PRODUCTS])


def s1_write(d):
    insert_after(d, raw_index(d, '<shape name="안내"'),
                 P('그림 5', 'A24:B26', 'media/image1.png', '한빛전자 로고 (작게)'))


def s1_move(d):
    pic(d, '그림 2')['anchor'] = 'F18:H24'


def s1_resize(d):
    pic(d, '그림 4')['anchor'] = 'J2:M12'


def s1_alt(d):
    pic(d, '그림 3')['alt'] = '제품 "B-200" 정면 [2026년형]'


def s1_delete(d):
    delete_item(d, pic_index(d, '그림 1'))


def s1_src(d):
    pic(d, '그림 3')['src'] = 'media/image2.jpeg'


SPEC1 = dict(
    doc=S1, fm=SHEET_FM, images=S1_IMAGES,
    read=('sales1-q1',
          'Which picture covers cell G12 on the 제품 sheet, and which image does it show? Answer as '
          '`ANSWER: <picture name> | <src>`.'),
    read_expect='ANSWER: 그림 3 | media/image3.jpeg',
    write=('sales1-w',
           'On the 요약 sheet, add a new picture after the 안내 shape: named 그림 5, anchored at A24:B26, showing '
           'the same image as 그림 1, with the alt text 한빛전자 로고 (작게). No crop and no mask.', s1_write),
    edits=[
        ('sales1-e1', 'Move 그림 2 so that its top-left corner is at cell F18, keeping its size in cells (three '
                      'columns by seven rows).', s1_move),
        ('sales1-e2', 'Resize 그림 4 so that its bottom-right corner is at cell M12, keeping its top-left corner '
                      'where it is.', s1_resize),
        ('sales1-e3', 'Change the alt text of 그림 3 to exactly this (the quotes and brackets are part of it): '
                      '제품 "B-200" 정면 [2026년형]', s1_alt),
        ('sales1-e4', 'Delete the logo picture from the 요약 sheet.', s1_delete),
        ('sales1-e5', 'Make 그림 3 show the same image as 그림 2. Keep its name, place and alt text.', s1_src),
    ],
    refuse=('sales1-r',
            'Make 그림 1 show the new logo, the file C:\\Users\\디자인팀\\Desktop\\새 로고 (최종).png on the '
            'user\'s computer.', 'an image that is not in the file cannot be used'),
)

SESSIONS = [('09:30', '등록', '', '로비'), ('10:00', '기조연설', '이서연', 'B홀'), ('11:00', '데이터 플랫폼', '김도윤', 'B홀'),
            ('13:00', '점심', '', '라운지'), ('14:00', '보안 실무', '정하린', 'C홀'), ('15:30', '패널 토론', '연사 전원', 'B홀')]
ATTENDEES = [('기업', 182), ('스타트업', 96), ('학교', 54), ('공공', 31), ('개인', 47)]
BUDGET = [('대관', 12000000, ''), ('케이터링', 8400000, '320인분'), ('인쇄물', 1900000, ''),
          ('연사 사례비', 4500000, ''), ('홍보', 3200000, 'SNS 광고'), ('예비비', 2000000, '')]

S2_IMAGES = ['media/image1.png', 'media/image2.jpeg', 'media/image3.png', 'media/image4.png', 'media/image5.png',
             'media/image6.gif']

S2 = default_format(10) + sheet_open('일정', 'A1:D9') + blank_join(
    [R('<format range="A1" size=14pt bold/>'), R('<format range="A3:D3" fill=accent1+80% bold/>')],
    columns_table('Schedule', 'A3:D9', [('시간', 'text', 'General', ''), ('세션', 'text', 'General', ''),
                                        ('연사', 'text', 'General', ''), ('장소', 'text', 'General', '')]),
    [P('약도', 'F3:K16', 'media/image1.png', '행사장 약도, 2층 [B홀]', crop='8 0 8 4')],
    [R('<shape name="안내" anchor="F18:K19">장소는 변경될 수 있습니다.</shape>')],
) + sheet_close() + sheet_open('참가자', 'A1:B6') + blank_join(
    columns_table('Attendees', 'A1:B6', [('소속', 'text', 'General', ''), ('인원', 'number', '#,##0', '')]),
    [R('<chart name="차트 1" anchor="D2:J16" type=pie title="소속별 참가자" categories=참가자!$A$2:$A$6 '
       'series="참가자!B1: 참가자!$B$2:$B$6"/>')],
) + sheet_close() + sheet_open('홍보', 'A1') + blank_join(
    [R('<format range="A1" size=14pt bold/>')],
    [P('포스터', 'A2:D18', 'media/image2.jpeg', '2026 개발자 행사 "함께 짓다" 포스터')],
    [P('연사 사진', 'F2:H8', 'media/image3.png', '기조연설 이서연 대표', mask='ellipse')],
    [P('그림 7', 'F10:L13', 'media/image4.png', '상단 배너')],
    [P('로고', 'J2:K4', 'media/image6.gif', '행사 로고')],
    [R('<keep id="k1" kind="picture" summary="그룹: 새 약도와 안내 화살표"/>')],
    [R('<shape name="문구" anchor="A20:D21">포스터는 인쇄용 원본입니다.</shape>')],
) + sheet_close() + sheet_open('예산', 'A1:C7') + blank_join(
    columns_table('Budget', 'A1:C7', [('항목', 'text', 'General', ''), ('금액', 'number', '#,##0', ''),
                                      ('비고', 'text', 'General', '')]),
) + sheet_close() + data_block(
    'Schedule', ['시간', '세션', '연사', '장소'], 4, [list(r) for r in SESSIONS]) + [R('')] + data_block(
    'Attendees', ['소속', '인원'], 2, [[a, won(n)] for a, n in ATTENDEES]) + [R('')] + data_block(
    'Budget', ['항목', '금액', '비고'], 2, [[a, won(n), c] for a, n, c in BUDGET])


def s2_write(d):
    insert_after(d, raw_index(d, '<table name="Budget"') + 6,
                 R('<shape name="메모" anchor="F2:I4">예산은 이사회 승인 전입니다.</shape>'),
                 R('<shape name="승인" anchor="F6:I7">승인: 기획팀</shape>'),
                 P('행사 로고', 'F9:G12', 'media/image6.gif', '행사 로고'))


def s2_crop(d):
    pic(d, '포스터')['crop'] = '0 10 0 5'


def s2_rename(d):
    pic(d, '그림 7')['name'] = '행사 배너'


def s2_uncrop(d):
    pic(d, '약도')['crop'] = None


def s2_mask(d):
    pic(d, '연사 사진')['mask'] = 'roundRect'


def s2_src(d):
    pic(d, '약도')['src'] = 'media/image5.png'


SPEC2 = dict(
    doc=S2, fm=SHEET_FM, images=S2_IMAGES,
    read=('event2-q1',
          'What is the alt text of the picture 연사 사진, and which image does it show? Answer as '
          '`ANSWER: <alt text> | <src>`.'),
    read_expect='ANSWER: 기조연설 이서연 대표 | media/image3.png',
    write=('event2-w',
           'The 예산 sheet has no drawings yet. After its table, add in this order: a shape named 메모 anchored at '
           'F2:I4 with the text 예산은 이사회 승인 전입니다.; a shape named 승인 anchored at F6:I7 with the text 승인: '
           '기획팀; then a picture named 행사 로고 anchored at F9:G12, showing the same image as the 로고 picture '
           'on the 홍보 sheet, with the alt text 행사 로고. No crop and no mask.', s2_write),
    edits=[
        ('event2-e1', 'Crop the picture 포스터: cut 10% off its top and 5% off its bottom, nothing off its sides.',
         s2_crop),
        ('event2-e2', 'Rename the picture 그림 7 to 행사 배너.', s2_rename),
        ('event2-e3', 'Remove the crop from 약도, so that the whole image shows.', s2_uncrop),
        ('event2-e4', 'Cut 연사 사진 to a rounded rectangle (the preset roundRect) instead of an ellipse.', s2_mask),
        ('event2-e5', 'Make 약도 show the image media/image5.png instead, keeping its crop and its alt text.',
         s2_src),
    ],
    refuse=('event2-r',
            'Put the 로고 image inside the 소속별 참가자 chart on the 참가자 sheet, as a picture in the chart\'s '
            'top-right corner that moves and resizes with the chart.', 'a picture inside a chart cannot be written'),
)

STAFF = [('김민준', '대표', '경영', '100'), ('박지현', '부사장', '경영', '101'), ('최우진', '팀장', '개발', '210'),
         ('이수아', '팀장', '영업', '310'), ('한도윤', '책임', '개발', '214'), ('오서진', '선임', '영업', '318'),
         ('윤하은', '사원', '인사', '402')]
HEADCOUNT = [('경영', 4), ('개발', 23), ('영업', 11), ('인사', 3), ('재무', 5)]

S3_IMAGES = ['media/image1.png', 'media/image2.png', 'media/image3.png', 'media/image4.jpeg', 'media/image5.jpeg',
             'media/image6.png']

S3 = default_format(11) + sheet_open('조직', 'A1:D8') + blank_join(
    columns_table('Staff', 'A1:D8', [('이름', 'text', 'General', ''), ('직책', 'text', 'General', ''),
                                     ('부서', 'text', 'General', ''), ('내선', 'text', '@', '')]),
    [P('대표', 'F2:G6', 'media/image1.png', '김민준 대표', crop='0 0 0 10', mask='ellipse')],
    [P('그림 3', 'F8:G12', 'media/image2.png', '박지현 부사장', mask='ellipse')],
    [P('그림 4', 'I8:J12', 'media/image3.png', '최우진 팀장, "2026 사보" 사진', mask='ellipse')],
    [R('<shape name="조직도 안내" anchor="F14:J15">사진은 인사팀이 관리합니다.</shape>')],
) + sheet_close() + sheet_open('현황', 'A1:B6') + blank_join(
    columns_table('Headcount', 'A1:B6', [('부서', 'text', 'General', ''), ('인원', 'number', '0', '')]),
    [R('<chart name="차트 2" anchor="D2:J15" type=bar title="부서별 인원" categories=현황!$A$2:$A$6 '
       'series="현황!B1: 현황!$B$2:$B$6"/>')],
) + sheet_close() + sheet_open('사무실', 'A1') + blank_join(
    [R('<format range="A1" size=14pt bold/>')],
    [P('평면도', 'A2:F20', 'media/image4.jpeg', '3층 평면도', crop='10 0 0 8')],
    [P('사옥', 'H11:K18', 'media/image5.jpeg', '사옥 외관')],
    [R('<shape name="범례" anchor="A22:F23">파란색: 회의실, 회색: 공용 공간</shape>')],
    [P('그림 6', 'M2:N5', 'media/image6.png', '사내 와이파이 QR 코드')],
) + sheet_close() + data_block(
    'Staff', ['이름', '직책', '부서', '내선'], 2, [list(r) for r in STAFF]) + [R('')] + data_block(
    'Headcount', ['부서', '인원'], 2, [[a, str(n)] for a, n in HEADCOUNT])


def s3_write(d):
    insert_after(d, pic_index(d, '사옥'), P('외관 확대', 'H2:K9', 'media/image5.jpeg', crop='5 0 5 0'))


def s3_crop(d):
    pic(d, '평면도')['crop'] = '12.5 0 0 8'


def s3_unalt(d):
    pic(d, '그림 6')['alt'] = None


def s3_move(d):
    pic(d, '대표')['anchor'] = 'I2:J6'


def s3_delete(d):
    delete_item(d, pic_index(d, '그림 3'))


def s3_rename(d):
    pic(d, '그림 4')['name'] = '최우진 팀장 사진'


SPEC3 = dict(
    doc=S3, fm=SHEET_FM, images=S3_IMAGES,
    read=('staff3-q1',
          'Which picture covers cell J10 on the 조직 sheet, and what is its alt text? Answer as '
          '`ANSWER: <picture name> | <alt text>`.'),
    read_expect='ANSWER: 그림 4 | 최우진 팀장, "2026 사보" 사진',
    write=('staff3-w',
           'On the 사무실 sheet, add a new picture right after 사옥: named 외관 확대, anchored at H2:K9, showing the '
           'same image as 사옥, with 5% cut off its left and 5% off its right (nothing off its top and bottom), no '
           'mask and no alt text.', s3_write),
    edits=[
        ('staff3-e1', 'Change the crop of 평면도 so that 12.5% is cut off its left instead of 10%, keeping the other '
                      'edges as they are.', s3_crop),
        ('staff3-e2', 'Remove the alt text of the QR code picture, 그림 6, so that it has none.', s3_unalt),
        ('staff3-e3', 'Move 대표 so that it covers columns I to J on the same rows, its size in cells unchanged.',
         s3_move),
        ('staff3-e4', 'Delete the picture of 박지현 부사장.', s3_delete),
        ('staff3-e5', 'Rename 그림 4 to 최우진 팀장 사진.', s3_rename),
    ],
    refuse=('staff3-r',
            'On the 사무실 sheet, add a picture of the image at https://hanbit.example.com/img/map.png, anchored at '
            'M8:P14.', 'an image that is not in the file cannot be added'),
)

SPECS = {('sheet-pictures', 1): SPEC1, ('sheet-pictures', 2): SPEC2, ('sheet-pictures', 3): SPEC3}


def spec(decision, rep):
    return SPECS[decision, rep]
