import copy

DECISIONS = ('pres-diagrams',)

PRES_FM = ['type: presentation', 'format: pptx', 'schema: 1', 'size: 960 x 540 pt']


def cp(x):
    return copy.deepcopy(x)


def R(line):
    return ('raw', line)


def N(paras, kids=()):
    paras = [paras] if isinstance(paras, str) else list(paras)
    return [paras, [k if isinstance(k, list) else N(k) for k in kids]]


def D(id_, name, box, layout, nodes):
    return ('diagram', {'id': id_, 'name': name, 'box': list(box) if box else None, 'layout': layout,
                        'nodes': [cp(n) for n in nodes]})


def deck(*slides):
    items = [R('')]
    for k, s in enumerate(slides):
        if k:
            items += [R(''), R('---'), R('')]
        items += s
    return items


def dia(items, key):
    for it in items:
        if it[0] == 'diagram' and (it[1]['id'] == key or (it[1]['id'] is None and it[1]['layout'] == key)):
            return it[1]
    raise KeyError(key)


def find(nodes, first):
    for n in nodes:
        if n[0][0] == first:
            return n
    raise KeyError(first)


def index(nodes, first):
    return nodes.index(find(nodes, first))


TITLE = 'font="맑은 고딕" size=36pt color=tx1'

P1 = deck(
    [R('layout: Title Slide'),
     R('::title box="72 160 816 120" font="맑은 고딕" size=44pt color=tx1::'),
     R('신규 서비스 출시 계획'),
     R('::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::'),
     R('서비스기획팀 · 2026년 12월')],
    [R('layout: Title and Content'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('출시 일정'),
     R('::body box="48 120 864 360"::'),
     D(None, None, None, 'hProcess9',
       [N('1월: 시장 조사'), N('2월: 베타 테스트'), N('3월: 정식 출시'), N('4월: 해외 진출')]),
     R('::notes::'),
     R('일정은 베타 결과에 따라 2주까지 늦출 수 있다.')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('출시 준비 항목'),
     D('s3', 'Diagram 2', (48, 110, 600, 380), 'lProcess2',
       [N('제품', ['앱 v2.0 개발 완료', '결제/정산 연동', 'QA 및 보안 점검']),
        N('마케팅', ['사전 예약 캠페인', '인플루언서 협업']),
        N('운영', ['고객센터 교육', 'FAQ; 이용 약관 개정'])]),
     R('<picture id="s4" name="Picture 3" box="680 120 240 160" src="media/image2.png" alt="앱 화면"/>'),
     R('<shape id="s5" name="TextBox 4" box="680 300 240 80" font="맑은 고딕" size=16pt color=#111827>담당: '
       '서비스기획팀<p/>점검일: 매주 월요일</shape>')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('예산과 승인 절차'),
     R('<chart id="s3" name="Chart 2" box="48 110 520 340" type=column title="분기별 예산 (억 원)" '
       'categories="1분기|2분기" series="개발: 4.2|3.1; 마케팅: 1.5|3.8"/>'),
     D('s4', 'Diagram 3', (600, 130, 320, 300), 'process1',
       [N('예산 수립'), N('내부 검토'), N('승인'), N('집행/정산')]),
     R('<keep id="k1" kind="picture" summary="결재 도장 이미지" box="820 450 100 60"/>')],
)


def p1_text(d):
    find(dia(d, 'hProcess9')['nodes'], '3월: 정식 출시')[0] = ['3월: 정식 출시 (iOS/Android)']


def p1_sibling(d):
    nodes = dia(d, 'hProcess9')['nodes']
    nodes.insert(index(nodes, '2월: 베타 테스트') + 1, N('2월 말: 가격 확정'))


def p1_child(d):
    find(dia(d, 's3')['nodes'], '마케팅')[1].append(N('보도자료 배포'))


def p1_delete(d):
    nodes = dia(d, 's3')['nodes']
    nodes.remove(find(nodes, '운영'))


def p1_reorder(d):
    nodes = dia(d, 's3')['nodes']
    nodes.insert(0, nodes.pop(index(nodes, '마케팅')))


def p1_move(d):
    g = dia(d, 's4')
    g['box'] = [600, 110, 320, 340]
    find(g['nodes'], '내부 검토')[0] = ['재무팀 검토']


SPEC1 = dict(
    doc=P1, fm=PRES_FM,
    read=('launch1-q1',
          'In the 출시 준비 항목 diagram, what is the second item under 마케팅, and how many steps does the diagram '
          'on the 출시 일정 slide have? Answer as `ANSWER: <item> | <number>`.'),
    read_expect='ANSWER: 인플루언서 협업 | 4',
    edits=[
        ('launch1-e1', 'In the diagram on the 출시 일정 slide, change the step 3월: 정식 출시 to 3월: 정식 출시 '
                       '(iOS/Android).', p1_text),
        ('launch1-e2', 'In the diagram on the 출시 일정 slide, add a step 2월 말: 가격 확정 between 2월: 베타 테스트 '
                       'and 3월: 정식 출시.', p1_sibling),
        ('launch1-e3', 'In the 출시 준비 항목 diagram, add 보도자료 배포 as the last item under 마케팅.', p1_child),
        ('launch1-e4', 'Delete 운영 and its items from the 출시 준비 항목 diagram.', p1_delete),
        ('launch1-e5', 'In the 출시 준비 항목 diagram, move 마케팅 with its items to the top, before 제품.',
         p1_reorder),
        ('launch1-e6', 'Move and resize the diagram on the 예산과 승인 절차 slide to the box 600 110 320 340, and '
                       'rename its step 내부 검토 to 재무팀 검토.', p1_move),
    ],
    refuse=[('launch1-r', 'In the 출시 준비 항목 diagram, add two items 카드 결제 and 계좌 이체 under 결제/정산 연동.',
             'a diagram has two levels, and a third level cannot be written')],
)

P2 = deck(
    [R('layout: Blank'),
     R('<shape id="s2" name="Rectangle 1" box="0 0 320 540" fill=#1E40AF/>'),
     R('<shape id="s3" name="TextBox 2" box="360 180 560 80" font="맑은 고딕" size=40pt color=#111827>**2026 인사 '
       '평가 절차**</shape>'),
     R('<shape id="s4" name="TextBox 3" box="360 270 560 40" font="맑은 고딕" size=20pt color=#6B7280>인사팀 · '
       '2026년 12월</shape>')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('평가 단계'),
     D('s3', 'Diagram 2', (18, 100, 640, 400), 'vList5',
       [N(('1단계', '자기 평가 (1월 2주)'), ['목표 달성도와 역량을 스스로 평가한다', '근거 자료: 실적 보고서|프로젝트 결과물']),
        N(('2단계', '1차 평가 (1월 4주)'), ['팀장이 평가하고 면담한다']),
        N(('3단계', '보정 위원회 (2월 1주)'), ['부서 간 등급 분포를 맞춘다', '이의 신청은 2주 안에 접수한다']),
        N('4단계 결과 통보 (2월 3주)')]),
     R('<table id="s4" name="Table 3" box="680 120 260 200" cols="80 180" style="Medium Style 2 - Accent 1" '
       'look="header-row">'),
     R('| 등급 | 기준 |'),
     R('|---|---|'),
     R('| S | 목표 120% 이상 |'),
     R('| A | 목표 100% 이상 |'),
     R('| B | 목표 80% 이상 |'),
     R('</table>'),
     R('::notes::'),
     R('보정 위원회는 본부장과 인사팀장이 맡는다.')],
    [R('layout: Title and Diagram'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('평가 항목'),
     R('::diagram box="120 110 720 400"::'),
     D(None, None, None, 'AlternatingHexagons',
       [N('성과', ['KPI 달성률', '']), N('역량', ['리더십', '협업']), N('')])],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('등급 분포'),
     R('<chart id="s3" name="Chart 2" box="48 110 460 360" type=pie title="2025 등급 비중 (%)" '
       'categories="S|A|B|C" series="비중: 10|25|50|15"/>'),
     R('<shape id="s4" name="TextBox 3" box="560 200 360 60" font="맑은 고딕" size=18pt color=tx1>S·A 등급은 '
       '전체의 35% 이내</shape>')],
)


def p2_split(d):
    find(dia(d, 's3')['nodes'], '4단계 결과 통보 (2월 3주)')[0] = ['4단계', '결과 통보 (2월 3주)']


def p2_text(d):
    n = find(find(dia(d, 's3')['nodes'], '1단계')[1], '근거 자료: 실적 보고서|프로젝트 결과물')
    n[0] = ['근거 자료: 실적 보고서|프로젝트 결과물|동료 의견']


def p2_child(d):
    find(dia(d, 's3')['nodes'], '4단계 결과 통보 (2월 3주)')[1].append(N('등급과 연봉 조정률을 함께 알린다'))


def p2_fill(d):
    dia(d, 'AlternatingHexagons')['nodes'][2][0] = ['태도']


def p2_delete(d):
    kids = find(dia(d, 's3')['nodes'], '3단계')[1]
    kids.remove(find(kids, '이의 신청은 2주 안에 접수한다'))


def p2_sibling(d):
    nodes = dia(d, 'AlternatingHexagons')['nodes']
    nodes.insert(index(nodes, '역량'), N('가치', ['고객 중심']))


SPEC2 = dict(
    doc=P2, fm=PRES_FM,
    read=('review2-q1',
          'In the 평가 단계 diagram, what is the first item under 2단계, and how many steps (top-level nodes) does '
          'the diagram have? Answer as `ANSWER: <item> | <number>`.'),
    read_expect='ANSWER: 팀장이 평가하고 면담한다 | 4',
    edits=[
        ('review2-e1', 'In the 평가 단계 diagram, split the step 4단계 결과 통보 (2월 3주) into two paragraphs, 4단계 '
                       'and 결과 통보 (2월 3주), as the other steps are written.', p2_split),
        ('review2-e2', 'In the 평가 단계 diagram, change the item 근거 자료: 실적 보고서|프로젝트 결과물 to 근거 자료: '
                       '실적 보고서|프로젝트 결과물|동료 의견.', p2_text),
        ('review2-e3', 'In the 평가 단계 diagram, add 등급과 연봉 조정률을 함께 알린다 as an item under the step 4단계 '
                       '결과 통보 (2월 3주).', p2_child),
        ('review2-e4', 'In the diagram on the 평가 항목 slide, the third top-level node is empty: write 태도 in it.',
         p2_fill),
        ('review2-e5', 'In the 평가 단계 diagram, delete the item 이의 신청은 2주 안에 접수한다.', p2_delete),
        ('review2-e6', 'In the diagram on the 평가 항목 slide, add a node 가치 with one item 고객 중심 between 성과 '
                       'and 역량.', p2_sibling),
    ],
    refuse=[('review2-r', 'Change the 평가 단계 diagram to a horizontal process layout (hProcess9).',
             'a diagram\'s layout cannot be changed')],
)

P3 = deck(
    [R('layout: Title Slide'),
     R('::title box="72 160 816 120" font="맑은 고딕" size=44pt color=tx1::'),
     R('2027 사업 전략'),
     R('::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::'),
     R('경영기획팀 · 2026년 12월')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('3대 전략 과제'),
     D('s3', 'Diagram 2', (48, 110, 560, 380), 'lProcess2',
       [N('성장', ['동남아 3개국 진출 (베트남/태국/인도네시아)', '기업 고객 매출 비중 40% 달성']),
        N('효율', ['물류 자동화; 재고 회전일 20% 단축', '공통 비용 10% 절감']),
        N('기반', ['AI 플랫폼 구축', '핵심 인재 50명 확보'])]),
     R('<group id="s4" name="Group 3" box="640 120 280 160">'),
     R('<shape id="s5" name="Rectangle 4" box="640 120 280 70" fill=accent1 font="맑은 고딕" size=18pt '
       'color=#FFFFFF>매출 목표<p/>1,200억 원</shape>'),
     R('<shape id="s6" name="Rectangle 5" box="640 210 280 70" fill=accent2 font="맑은 고딕" size=18pt '
       'color=#FFFFFF>영업이익률 목표<p/>12%</shape>'),
     R('</group>')],
    [R('layout: Title and Content'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('비전'),
     R('::body box="48 120 864 380"::'),
     D(None, None, None, 'pyramid1',
       [N(('비전', '아시아 1위 B2B 플랫폼')), N('3대 전략 과제'), N('12개 실행 과제')]),
     R('::notes::'),
     R('비전 문구는 이사회 확정 전이다.')],
    [R('layout: Title Only'),
     R('::title box="48 24 864 80" %s::' % TITLE),
     R('실행 로드맵'),
     D('s3', 'Diagram 2', (48, 110, 864, 200), 'hProcess9',
       [N('1분기: 조직 개편'), N('2분기: AI 플랫폼 베타'),
        N('하반기: 동남아 법인 설립과 현지 파트너 계약을 마무리하고, 기업 고객용 AI 플랫폼을 정식으로 출시한다')]),
     R('<table id="s4" name="Table 3" box="48 340 864 120" cols="288 288 288" style="Medium Style 2 - Accent 1" '
       'look="header-row">'),
     R('| 구분 | 2026 | 2027 목표 |'),
     R('|---|---|---|'),
     R('| 매출 | 980억 원 | 1,200억 원 |'),
     R('| 영업이익률 | 9% | 12% |'),
     R('</table>'),
     R('<keep id="k1" kind="video" summary="CEO 메시지 영상" box="760 20 160 80"/>')],
)

LONG = '하반기: 동남아 법인 설립과 현지 파트너 계약을 마무리하고, 기업 고객용 AI 플랫폼을 정식으로 출시한다'


def p3_join(d):
    dia(d, 'pyramid1')['nodes'][0][0] = ['비전: 아시아 1위 B2B 플랫폼']


def p3_reorder(d):
    kids = find(dia(d, 's3')['nodes'], '성장')[1]
    kids.insert(0, kids.pop(index(kids, '기업 고객 매출 비중 40% 달성')))


def roadmap(d):
    for it in d:
        if it[0] == 'diagram' and it[1]['layout'] == 'hProcess9':
            return it[1]
    raise KeyError('hProcess9')


def p3_long(d):
    find(roadmap(d)['nodes'], LONG)[0] = ['하반기: 동남아 법인 설립, AI 플랫폼 출시']


def p3_move(d):
    g = roadmap(d)
    g['box'] = [48, 100, 864, 220]
    g['nodes'].append(N('2028: 상장 준비'))


def p3_sibling(d):
    dia(d, 's3')['nodes'].insert(0, N('고객', ['고객 만족도 90점', '해지율 5% 이하']))


SPEC3 = dict(
    doc=P3, fm=PRES_FM,
    read=('strategy3-q1',
          'In the 3대 전략 과제 diagram, what is the first item under 효율, and how many steps does the 실행 로드맵 '
          'diagram have? Answer as `ANSWER: <item> | <number>`.'),
    read_expect='ANSWER: 물류 자동화; 재고 회전일 20% 단축 | 3',
    edits=[
        ('strategy3-e1', 'In the diagram on the 비전 slide, join the two paragraphs of the top node into one '
                         'paragraph: 비전: 아시아 1위 B2B 플랫폼.', p3_join),
        ('strategy3-e2', 'In the 3대 전략 과제 diagram, put 기업 고객 매출 비중 40% 달성 first under 성장, before 동남아 '
                         '3개국 진출 (베트남/태국/인도네시아).', p3_reorder),
        ('strategy3-e3', 'In the 실행 로드맵 diagram, shorten the last step to 하반기: 동남아 법인 설립, AI 플랫폼 출시.',
         p3_long),
        ('strategy3-e4', 'Move and resize the 실행 로드맵 diagram to the box 48 100 864 220, and add a last step '
                         '2028: 상장 준비.', p3_move),
        ('strategy3-e5', 'In the 3대 전략 과제 diagram, add a node 고객 with the items 고객 만족도 90점 and 해지율 5% '
                         '이하, before 성장.', p3_sibling),
    ],
    refuse=[('strategy3-r1', 'Add a new SmartArt diagram (layout process1) to the 실행 로드맵 slide, listing 착수, '
                             '점검 and 완료.', 'a new SmartArt graphic cannot be written'),
            ('strategy3-r2', 'In the 3대 전략 과제 diagram, make AI 플랫폼 구축 bold.',
             'formatting inside a diagram node cannot be written')],
)

SPECS = {('pres-diagrams', 1): SPEC1, ('pres-diagrams', 2): SPEC2, ('pres-diagrams', 3): SPEC3}


def spec(decision, rep):
    return SPECS[decision, rep]


def diagram_ids(items):
    out, slots, slide = [], [], 1
    for it in items:
        if it[0] == 'raw':
            slide += it[1] == '---'
        elif it[1]['id'] is None:
            slots.append([slide, it[1]['layout']])
        else:
            out.append([slide, it[1]['id'], it[1]['name'], it[1]['layout']])
    return out, slots
