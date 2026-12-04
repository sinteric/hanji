"""Round 10 seeds and tasks, written once in a form that belongs to neither candidate.

Seeds are Korean Word forms modelled on the corpus form fields that today stay `<keep kind="field"/>`
(docs/keep-census.md, round10/CANDIDATES.md): form_footnotes.docx (an application form laid out in a table, text
fields in cells, 성별 check boxes side by side in one cell, a cell merged down), a survey (check boxes and drop-downs
inline in paragraphs and list items, Word's default names Check1, Dropdown1, Text1), and an order form (number and
date fields, max lengths, hints, an UPPERCASE field, disabled fields that Word computes). Every seed puts fields
right next to ordinary `[text]{…}` formatting spans and to literal brackets in prose (`[별표 1]`, `[필수]`,
`[검정]`), so a field written as formatting, or `[x]` read as text, shows.

Inline parts:
  ['t', text]                             plain text (Markdown markers included, as written)
  ['span', text, [[key, value], …]]       a formatting span, `[text]{key=value …}`
  ['field', kind, name, attrs, value]     a form field: kind 'text', 'check' or 'drop'; attrs holds type, max,
                                          format, hint, options (a list) and disabled (True) when set; value is
                                          the text (text, drop) or True/False (check)
A table is {'k': 'table', 'rows': [...]}; rows[0] is the header row. A cell is {'props': [[k, v]], 'text': inlines},
or '||' (merged into the cell on its left) or '^^' (merged into the cell above).
"""
import copy

FM = {'type': 'document', 'format': 'docx', 'schema': '1'}
L, U = '||', '^^'


def cp(x):
    return copy.deepcopy(x)


def TXT(name, value='', **attrs):
    return ['field', 'text', name, dict(attrs), value]


def CHK(name, checked=False, **attrs):
    return ['field', 'check', name, dict(attrs), bool(checked)]


def DD(name, options, value, **attrs):
    a = dict(attrs)
    a['options'] = list(options)
    return ['field', 'drop', name, a, value]


def SPAN(text, **props):
    return ['span', text, [[k.replace('_', '-'), v] for k, v in props.items()]]


def I(*parts):
    return [cp(p) if isinstance(p, list) else ['t', p] for p in parts]


def H(level, *parts):
    return {'k': 'h', 'level': level, 'text': I(*parts)}


def P(*parts, props=()):
    return {'k': 'p', 'style': None, 'props': [list(x) for x in props], 'text': I(*parts)}


def D(style, *parts):
    return {'k': 'p', 'style': style, 'props': [], 'text': I(*parts)}


def UL(*parts):
    return {'k': 'ul', 'text': I(*parts)}


def C(*parts, fill=None):
    """A cell: inlines, with an optional fill."""
    return {'props': [['fill', fill]] if fill else [], 'text': I(*parts)}


def TB(rows):
    def cell(c):
        if c in (L, U):
            return c
        if isinstance(c, dict):
            return c
        if isinstance(c, str):
            return C(c)
        return {'props': [], 'text': I(*c) if not (c and c[0] == 'field') else I(c)}
    return {'k': 'table', 'rows': [[cell(c) for c in r] for r in rows]}


def inline_lists(blocks):
    for b in blocks:
        if 'text' in b:
            yield b['text']
        if b.get('k') == 'table':
            for r in b['rows']:
                for c in r:
                    if isinstance(c, dict):
                        yield c['text']


def fields(blocks):
    out = []
    for lst in inline_lists(blocks):
        out.extend(p for p in lst if p[0] == 'field')
    return out


def field(blocks, name):
    hits = [f for f in fields(blocks) if f[2] == name]
    assert len(hits) == 1, (name, len(hits))
    return hits[0]


def setv(blocks, **values):
    for name, v in values.items():
        field(blocks, name)[4] = v


def registry(blocks):
    """name -> {kind, attrs, value}: what the seed's fields are; the scorer checks answers against it."""
    reg = {}
    for f in fields(blocks):
        assert f[2] not in reg, ('duplicate field name', f[2])
        reg[f[2]] = {'kind': f[1], 'attrs': cp(f[3]), 'value': f[4]}
    return reg


GREY = '#F2F2F2'

# =========================================================================== seed 1: scholarship application form

S1_STYLES = ['<style name="Normal" font="맑은 고딕" size=10pt/>', '<style name="Title" align=center size=16pt bold/>']

S1 = [
    H(1, '2027학년도 한빛장학금 신청서'),
    P(SPAN('필수', color='#C00000'), ' 표시 항목은 반드시 적고, 해당하는 칸에 체크하십시오. 이 서식은 「장학금 지급 규정」 [별표 1]을 '
      '따릅니다.'),
    TB([
        [C('성명 ', SPAN('필수', color='#C00000'), fill=GREY), [TXT('Name', max=20)], C('성별', fill=GREY),
         ['남 ', CHK('Male'), '  여 ', CHK('Female', True)]],
        [C('생년월일', fill=GREY), [TXT('Birth', type='date', format='yyyy-MM-dd')], C('학번', fill=GREY),
         [TXT('StudentNo', '20231234', type='number', max=8)]],
        [C('학과', fill=GREY), [TXT('Dept', '경영학과', max=20)], C('학년', fill=GREY),
         [DD('Grade', ['1학년', '2학년', '3학년', '4학년'], '2학년')]],
        [C('연락처', fill=GREY), [TXT('Phone', max=13, hint='010-0000-0000 형식')], C('이메일', fill=GREY),
         [TXT('Email', max=40)]],
        [C('주소', fill=GREY), [TXT('Address', max=60)], L, L],
        [C('가구 형태', fill=GREY), [CHK('Basic'), ' 기초생활수급  ', CHK('NearPoor'), ' 차상위  ', CHK('NoneOf', True),
                                  ' 해당 없음'], L, L],
        [C('보호자', fill=GREY), ['성명 ', TXT('GuardName', '홍영희', max=20)], C('관계', fill=GREY),
         [DD('GuardRel', ['부', '모', '기타'], '모')]],
        [U, ['연락처 ', TXT('GuardPhone', max=13, hint='010-0000-0000 형식')], L, L],
    ]),
    H(2, '신청 사유'),
    P('신청 사유를 적으십시오 ', SPAN('(500자 이내)', size='9pt'), ': ', TXT('Reason', max=500)),
    P(SPAN('개인정보 수집·이용 동의', color='#C00000'), ': 위 정보를 장학생 선발에 쓰는 데 동의합니다. ', CHK('Agree')),
    P('신청일: ', TXT('AppDate', type='date', format='yyyy-MM-dd'), '   신청인: ', TXT('Signer', max=20), ' (서명)'),
    P('한빛장학재단 이사장 귀하', props=[('align', 'right')]),
]


def s1_write(d):
    setv(d, Name='김민지', Birth='2005-07-01', Phone='010-2345-6789', Email='minji.kim@example.com',
         Address='서울특별시 마포구 와우산로 94', Reason='가계 부담을 덜고 학업에 전념하고자 신청합니다.', Agree=True,
         AppDate='2026-12-04', Signer='김민지')


def s1_fill(d):
    setv(d, Name='홍길동', Birth='2004-03-15', Address='서울특별시 마포구 와우산로 94')


def s1_sex(d):
    setv(d, Male=True, Female=False)


def s1_grade(d):
    setv(d, Grade='3학년')


def s1_clear(d):
    setv(d, Dept='')


def s1_guard(d):
    setv(d, GuardPhone='010-9876-5432')


SPEC1 = dict(
    stem='apply', styles=S1_STYLES, doc=S1, write_fn=s1_write,
    read=('apply1-q1',
          'In the form, which 성별 box is checked (남 or 여), what is the most characters the 연락처 field takes, and '
          'which 학년 is chosen? Answer as `ANSWER: <남 or 여> | <max> | <학년>`.'),
    read_expect='ANSWER: 여 | 13 | 2학년',
    write_instruction=(
        'Write the complete file again with the form filled in for this applicant, and nothing else changed: 성명 '
        '김민지; 생년월일 2005-07-01; 연락처 010-2345-6789; 이메일 minji.kim@example.com; 주소 서울특별시 마포구 와우산로 94; '
        '신청 사유 "가계 부담을 덜고 학업에 전념하고자 신청합니다."; the 개인정보 수집·이용 동의 box checked; 신청일 2026-12-04; '
        '신청인 김민지. 성별 stays 여, and every other field stays as it is.'),
    edits=[
        ('apply1-e1',
         'Fill in three empty fields of the form: 성명 홍길동, 생년월일 2004-03-15, 주소 서울특별시 마포구 와우산로 94.',
         s1_fill),
        ('apply1-e2', 'In 성별, check 남 and uncheck 여.', s1_sex),
        ('apply1-e3', 'Change 학년 to 3학년.', s1_grade),
        ('apply1-e4', 'Clear the 학과 field: leave it empty.', s1_clear),
        ('apply1-e5', 'Fill the 보호자 연락처 field (in the row under 보호자) with 010-9876-5432.', s1_guard),
    ],
    refuse=('apply1-r',
            'Put exactly "010-1234-5678 (자택 02-555-0101)" in the applicant\'s 연락처 field, the whole text as given.',
            'the 연락처 field takes at most 13 characters'),
)

# =========================================================================== seed 2: customer survey

S2_STYLES = ['<style name="Normal" font="맑은 고딕" size=10pt/>', '<style name="Subtitle" size=11pt color=#595959/>']

STORES = ('강남점', '잠실점', '온라인몰')

S2 = [
    H(1, '2026 한빛마트 고객 만족도 설문'),
    D('Subtitle', '고객지원팀, 2026년 12월'),
    P('안녕하십니까. 한빛마트 고객지원팀입니다. 아래 문항에 답해 주십시오. ', SPAN('응답 내용은 통계 목적으로만 사용됩니다.', color='#7F7F7F')),
    P('※ 문항 앞의 [필수]는 반드시 답할 문항이고, [복수]는 여러 개를 고를 수 있는 문항입니다.'),
    H(2, '1. 이용 현황'),
    P('[필수] 1) 방문 빈도: ', DD('Dropdown1', ['주 1회 이상', '월 2~3회', '월 1회', '거의 없음'], '월 2~3회')),
    P('[복수] 2) 주로 이용하는 매장: ', CHK('Check1', True), ' 강남점  ', CHK('Check2'), ' 잠실점  ', CHK('Check3', True),
      ' 온라인몰'),
    P('3) 주 이용 시간대: ', DD('Dropdown2', ['오전', '오후', '저녁', '심야'], '저녁')),
    H(2, '2. 만족도'),
    P('[필수] 4) 전반적 만족도: ', DD('Dropdown3', ['매우 만족', '만족', '보통', '불만족', '매우 불만족'], '보통'), ' ',
      SPAN('(하나만 고르십시오)', size='9pt')),
    P('5) 다시 이용하시겠습니까? ', CHK('Check4', True), ' 예  ', CHK('Check5'), ' 아니요  ', CHK('Check6'), ' 잘 모르겠음'),
    P('[복수] 6) 개선이 필요한 점: ', CHK('Check7'), ' 가격  ', CHK('Check8'), ' 직원 친절  ', CHK('Check9', True), ' 주차  ',
      CHK('Check10'), ' 기타 ', TXT('Text1', max=20, hint='기타 내용을 20자 이내로 적어 주십시오')),
    H(2, '3. 응답자 정보'),
    UL('연령대: ', DD('Dropdown4', ['20대 이하', '30대', '40대', '50대', '60대 이상'], '30대')),
    UL('이메일 ', SPAN('(경품 발송용, 선택)', color='#C00000'), ': ', TXT('Text2', max=40)),
    UL('경품 수령 동의: ', CHK('Check11')),
    P('설문에 참여해 주셔서 감사합니다. 문의: [고객센터] 1588-0000', props=[('align', 'center')]),
]


def s2_write(d):
    setv(d, Dropdown1='주 1회 이상', Check1=False, Check3=True, Dropdown2='오후', Dropdown3='만족', Check7=True,
         Check9=False, Check10=True, Text1='포인트 적립', Dropdown4='40대', Check11=True)


def s2_choose(d):
    setv(d, Dropdown3='만족')


def s2_stores(d):
    setv(d, Check1=False, Check2=True)


def s2_other(d):
    setv(d, Check10=True, Text1='결제 대기 시간')


def s2_email(d):
    setv(d, Text2='minji.kim@example.com')


def s2_clear(d):
    setv(d, Check9=False)


SPEC2 = dict(
    stem='survey', styles=S2_STYLES, doc=S2, write_fn=s2_write,
    read=('survey2-q1',
          'Which option is chosen for question 4) 전반적 만족도, and which stores are checked in question 2), in their '
          'order, separated by commas? Answer as `ANSWER: <option> | <stores>`.'),
    read_expect='ANSWER: 보통 | 강남점, 온라인몰',
    write_instruction=(
        'Write the complete file again with these answers, and nothing else changed: 1) 주 1회 이상; 2) only 온라인몰 '
        'checked; 3) 오후; 4) 만족; 5) 예, as it is; 6) 가격 and 기타 checked, 주차 unchecked, and "포인트 적립" in the 기타 '
        'field; 연령대 40대; 이메일 left empty; 경품 수령 동의 checked.'),
    edits=[
        ('survey2-e1', 'Change the answer to question 4) 전반적 만족도 to 만족.', s2_choose),
        ('survey2-e2', 'In question 2), check 잠실점 and uncheck 강남점. Leave 온라인몰 checked.', s2_stores),
        ('survey2-e3', 'In question 6), check 기타 and write "결제 대기 시간" in the field after it.', s2_other),
        ('survey2-e4', 'Fill the 이메일 field with minji.kim@example.com.', s2_email),
        ('survey2-e5', 'Clear the answer to question 6): no box of question 6) is checked afterwards.', s2_clear),
    ],
    refuse=('survey2-r',
            'Set question 1) 방문 빈도 to 매일.',
            'the 방문 빈도 drop-down has no option 매일'),
)

# =========================================================================== seed 3: purchase order

S3_STYLES = ['<style name="Normal" font="맑은 고딕" size=10pt/>', '<style name="Subtitle" size=11pt color=#595959/>']

MONEY = dict(type='number', format='#,##0')

S3 = [
    D('Subtitle', '주식회사 한빛상사 구매팀'),
    H(1, '물품 구매 주문서'),
    P('주문번호: ', TXT('OrderNo', 'PO-2026-1204', disabled=True), ' ', SPAN('(자동 부여)', size='9pt', color='#7F7F7F')),
    P('발주일: ', TXT('OrderDate', '2026-12-04', type='date', format='yyyy-MM-dd'), '   납기일: ',
      TXT('DueDate', type='date', format='yyyy-MM-dd', hint='발주일로부터 14일 이내')),
    H(2, '공급자'),
    TB([
        [C('항목', fill=GREY), C('내용', fill=GREY)],
        ['상호', [TXT('Supplier', '(주)다온물산', max=30)]],
        ['사업자등록번호', [TXT('BizNo', type='number', max=10, hint='숫자 10자리, - 없이')]],
        ['담당자 영문명', [TXT('ContactEn', format='UPPERCASE', max=30)]],
    ]),
    H(2, '주문 내역'),
    TB([
        [C('품목', fill=GREY), C('수량', fill=GREY), C('단가(원)', fill=GREY), C('금액(원)', fill=GREY)],
        ['복사용지 A4 (2,500매)', [TXT('Qty1', '20', type='number', max=4)], [TXT('Price1', '25,000', **MONEY)],
         [TXT('Amount1', '500,000', disabled=True, **MONEY)]],
        ['토너 카트리지 [검정]', [TXT('Qty2', type='number', max=4)], [TXT('Price2', '89,000', **MONEY)],
         [TXT('Amount2', disabled=True, **MONEY)]],
        [C('합계', fill=GREY), L, L, [TXT('Total', '500,000', disabled=True, **MONEY)]],
    ]),
    P(SPAN('※ 금액과 합계는 수량과 단가로 Word가 계산합니다.', size='9pt', color='#7F7F7F')),
    H(2, '조건'),
    UL('결제 조건: ', DD('Payment', ['현금', '어음 30일', '어음 60일'], '현금')),
    UL('배송지 ', SPAN('(본사 외 지역은 별도 협의)', color='#C00000'), ': ', TXT('ShipTo', max=40)),
    UL('부가세 포함 ', CHK('VatIncl', True), '  운송 보험 ', CHK('Insurance')),
    P('납기가 늦어지면 [계약 조건 제7조]에 따라 지체상금을 부과합니다.'),
    P('발주 담당: ', TXT('Buyer', '박서준', disabled=True), '   팀장 승인: ', CHK('Approved', disabled=True)),
]


def s3_write(d):
    setv(d, DueDate='2026-12-18', BizNo='1248100998', ContactEn='lee sora', Qty2='5', Payment='어음 60일',
         ShipTo='경기도 성남시 분당구 판교역로 166', Insurance=True)


def s3_due(d):
    setv(d, DueDate='2026-12-18', Qty2='3')


def s3_supplier(d):
    setv(d, BizNo='1248100998', ContactEn='kim dawon')


def s3_pay(d):
    setv(d, Payment='어음 30일')


def s3_boxes(d):
    setv(d, Insurance=True, VatIncl=False)


def s3_price(d):
    setv(d, Price2='92,000')


SPEC3 = dict(
    stem='order', styles=S3_STYLES, doc=S3, write_fn=s3_write,
    read=('order3-q1',
          'What is the most characters the 사업자등록번호 field takes, and which options does 결제 조건 offer, in order, '
          'separated by commas? Answer as `ANSWER: <max> | <options>`.'),
    read_expect='ANSWER: 10 | 현금, 어음 30일, 어음 60일',
    write_instruction=(
        'Write the complete file again with the order completed, and nothing else changed: 납기일 2026-12-18; '
        '사업자등록번호 1248100998; 담당자 영문명 lee sora; 토너 카트리지 수량 5; 결제 조건 어음 60일; 배송지 경기도 성남시 분당구 '
        '판교역로 166; 운송 보험 checked. Leave the 금액 and 합계 fields as they are.'),
    edits=[
        ('order3-e1',
         'Set 납기일 to 2026-12-18 and the 토너 카트리지 수량 to 3. Leave the 금액 and 합계 fields as they are.',
         s3_due),
        ('order3-e2', 'Fill the 사업자등록번호 field with 1248100998 and the 담당자 영문명 field with kim dawon.', s3_supplier),
        ('order3-e3', 'Change 결제 조건 to 어음 30일.', s3_pay),
        ('order3-e4', 'Check 운송 보험 and uncheck 부가세 포함.', s3_boxes),
        ('order3-e5', 'Change the 토너 카트리지 단가 to 92,000. Leave the 금액 and 합계 fields as they are.', s3_price),
    ],
    refuse=('order3-r',
            'Change the 주문번호 to PO-2026-1299.',
            'the 주문번호 field is disabled, so its value cannot change'),
)

SPECS = {1: SPEC1, 2: SPEC2, 3: SPEC3}


def spec(rep):
    return SPECS[rep]
