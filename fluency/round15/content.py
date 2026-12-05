import copy
import re

DECISIONS = ('doc-math',)

DOC_FM = ['type: document', 'format: docx', 'schema: 1']

TOKEN = re.compile(r'⟦(\w+)⟧')

BAR = '\u0304'
DOT = '\u0307'
DDOT = '\u0308'

EQ = {
    'T': 'T',
    'L': 'L',
    'g': 'g',
    'n': 'n',
    'N': 'N',
    'K': 'K',
    'P': 'P',
    'L080': 'L=0.80',
    'g979': 'g=9.79',
    'g981': 'g=9.81',
    'n10': 'n=10',
    '12n': '12n',
    'period': (r'T=2\pi\sqrt{\frac{L}{g}}', 'T=2π√(L/g)'),
    'gform': (r'g=\frac{4\pi^2L}{T^2}', 'g=(4π^2 L)/T^2'),
    'mean': (r'\bar{T}=\frac{1}{n}\sum_{i=1}^{n}T_i', 'T' + BAR + '=1/n ∑_(i=1)^n T_i'),
    'sd': (r's=\sqrt{\frac{1}{n-1}\sum_{i=1}^{n}(T_i-\bar{T})^2}', 's=√(1/(n-1) ∑_(i=1)^n (T_i-T' + BAR + ')^2)'),
    'sdn': (r's=\sqrt{\frac{1}{n}\sum_{i=1}^{n}(T_i-\bar{T})^2}', 's=√(1/n ∑_(i=1)^n (T_i-T' + BAR + ')^2)'),
    'var': (r's^2=\frac{1}{n-1}\sum_{i=1}^{n}(T_i-\bar{T})^2', 's^2=1/(n-1) ∑_(i=1)^n (T_i-T' + BAR + ')^2'),
    'ratio': (r'\frac{T_1}{T_2}=\sqrt{\frac{L_1}{L_2}}', 'T_1/T_2=√(L_1/L_2)'),
    'quadeq': 'ax^2+bx+c=0',
    'aneq0': (r'a\neq0', 'a≠0'),
    'quadroot': (r'x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}', 'x=(-b±√(b^2-4ac))/(2a)'),
    'q1eq': 'x^2-5x+6=0',
    'q2eq': '2x^2+3x+5=0',
    'q3eq': 'x^2+4x+4=0',
    'disc': 'D=b^2-4ac',
    'sumroots': (r'-\frac{b}{a}', '-b/a'),
    'prodroots': (r'\frac{c}{a}', 'c/a'),
    'a1': 'a_1',
    'an': 'a_n',
    'arith': (r'S_n=\frac{n(a_1+a_n)}{2}', 'S_n=(n(a_1+a_n))/2'),
    'rneq1': (r'r\neq1', 'r≠1'),
    'geom': (r'S_n=\frac{a(r^n-1)}{r-1}', 'S_n=(a(r^n-1))/(r-1)'),
    'squares': (r'\sum_{k=1}^{n}k^2=\frac{n(n+1)(2n+1)}{6}', '∑_(k=1)^n k^2=(n(n+1)(2n+1))/6'),
    'cubes': (r'\sum_{k=1}^{n}k^3=\left(\frac{n(n+1)}{2}\right)^2', '∑_(k=1)^n k^3=((n(n+1))/2)^2'),
    'pyth': (r'\sin^2\theta+\cos^2\theta=1', 'sin^2 θ+cos^2 θ=1'),
    'limsin': (r'\lim_{x\to0}\frac{\sin x}{x}=1', 'lim_(x→0) (sin x)/x=1'),
    'matA': (r'A=\begin{pmatrix}1&2\\3&4\end{pmatrix}', 'A=(■(1&2@3&4))'),
    'matA5': (r'A=\begin{pmatrix}1&2\\3&5\end{pmatrix}', 'A=(■(1&2@3&5))'),
    'detA': (r'\det A=-2', 'det A=-2'),
    'detA1': (r'\det A=-1', 'det A=-1'),
    'motion': (r'M\ddot{x}+C\dot{x}+Kx=F(t)', 'Mx' + DDOT + '+Cx' + DOT + '+Kx=F(t)'),
    'stiff': (r'K=\begin{bmatrix}k_1+k_2&-k_2\\-k_2&k_2\end{bmatrix}', 'K=[■(k_1+k_2&-k_2@-k_2&k_2)]'),
    'stiff2': (r'K=\begin{bmatrix}k_1+k_2&-k_2\\-k_2&k_2+k_3\end{bmatrix}', 'K=[■(k_1+k_2&-k_2@-k_2&k_2+k_3)]'),
    'damp': (r'C=\begin{bmatrix}c_1+c_2&-c_2\\-c_2&c_2\end{bmatrix}', 'C=[■(c_1+c_2&-c_2@-c_2&c_2)]'),
    'omegan': (r'\omega_n', 'ω_n'),
    'chareq': (r'\det(K-\omega^2M)=0', 'det(K-ω^2 M)=0'),
    'at': 'a(t)',
    'energy': (r'E=\int_{0}^{T}m\,a(t)^2\,dt', 'E=∫_0^T m a(t)^2 dt'),
    'energyinf': (r'E=\int_{0}^{\infty}m\,a(t)^2\,dt', 'E=∫_0^∞ m a(t)^2 dt'),
    'zeta': (r'\zeta=\frac{c}{2\sqrt{km}}', 'ζ=c/(2√(km))'),
    'zetarange': (r'0.05\le\zeta\le0.2', '0.05≤ζ≤0.2'),
    'costsum': (r'P=\sum_{j=1}^{N}p_jq_j', 'P=∑_(j=1)^N p_j q_j'),
}


def eq(key, cand):
    v = EQ[key]
    if isinstance(v, str):
        return v
    return v[0] if cand == 'A' else v[1]


def M(key):
    return '⟦%s⟧' % key


def cp(x):
    return copy.deepcopy(x)


def doc(*blocks):
    items = []
    for k, b in enumerate(blocks):
        if k:
            items.append('')
        if isinstance(b, list):
            items.extend(b)
        else:
            items.append(b)
    return items


def find(items, needle):
    hits = [k for k, it in enumerate(items) if needle in it]
    assert len(hits) == 1, (needle, hits)
    return hits[0]


def replace_in(items, needle, old, new):
    k = find(items, needle)
    assert old in items[k], (items[k], old)
    items[k] = items[k].replace(old, new, 1)


def set_line(items, needle, new):
    items[find(items, needle)] = new


def insert_after(items, needle, lines):
    k = find(items, needle)
    items[k + 1:k + 1] = lines


def delete_block(items, needle):
    k = find(items, needle)
    assert items[k - 1] == ''
    del items[k - 1:k + 1]


D1 = doc(
    '# 단진자 주기 측정 실험 보고서',
    '물리학실험 2반 3조 · 2026년 11월 28일',
    '## 1. 목적',
    '단진자의 주기 %s와 길이 %s의 관계를 확인하고, 측정한 주기로 중력가속도 %s를 구한다.' % (M('T'), M('L'), M('g')),
    '## 2. 이론',
    '진폭이 작을 때 단진자의 주기는 다음과 같다.',
    M('period'),
    '따라서 중력가속도는 %s 이다.' % M('gform'),
    '## 3. 측정과 분석',
    '진자 길이 %s m에서 주기를 10회 측정하였다. 평균 주기와 표본 표준편차는 다음 식으로 구했다.' % M('L080'),
    M('mean'),
    M('sd'),
    ['| 회차 | 1 | 2 | 3 | 4 | 5 |',
     '|---|---|---|---|---|---|',
     '| 주기 (s) | 1.79 | 1.80 | 1.81 | 1.79 | 1.80 |'],
    '측정 장비 대여료는 $15였고, 추가 추는 $3에 구입했다.',
    '## 4. 결론',
    '측정한 중력가속도는 %s m/s²로 표준값 %s m/s²와 0.2%% 차이가 난다.' % (M('g979'), M('g981')),
    '<keep id="k1" kind="drawing" summary="그림 1. 실험 장치"/>',
)


def d1_write(d):
    insert_after(d, '따라서 중력가속도는', ['', M('ratio')])


def d1_sd(d):
    set_line(d, M('sd'), M('sdn'))


def d1_inline(d):
    replace_in(d, '진자 길이', '다음 식으로 구했다.', '다음 식으로 구했다. 여기서 %s이다.' % M('n10'))


def d1_delete(d):
    delete_block(d, M('mean'))


def d1_display(d):
    k = find(d, '따라서 중력가속도는')
    d[k:k + 1] = ['따라서 중력가속도는 다음과 같다.', '', M('gform')]


def d1_var(d):
    set_line(d, M('sd'), M('var'))


SPEC1 = dict(
    doc=D1, fm=DOC_FM,
    read=('report1-q1',
          'In the equation for g in section 2, what is the exponent of T? And what is the upper limit of the sum in '
          'the equation for the mean period in section 3? Answer as `ANSWER: <exponent> | <upper limit>`.'),
    read_expect='ANSWER: 2 | n',
    write=('report1-w',
           'Right after the paragraph that begins 따라서 중력가속도는, add a paragraph holding only this equation: the '
           'fraction T sub 1 over T sub 2 equals the square root of the fraction L sub 1 over L sub 2.', d1_write),
    edits=[
        ('report1-e1',
         'In the equation for the sample standard deviation s, change the fraction 1 over n−1 to 1 over n. Leave the '
         'rest of the equation as it is.', d1_sd),
        ('report1-e2',
         'At the end of the paragraph that begins 진자 길이, add the sentence 여기서 n=10이다. (after a space), with '
         'n=10 as an inline equation and 이다. right after it.', d1_inline),
        ('report1-e3', 'Delete the equation for the mean period in section 3, with its paragraph.', d1_delete),
        ('report1-e4',
         'In section 2, take the equation for g out of its sentence and put it in a paragraph of its own right after '
         'that sentence; the sentence becomes 따라서 중력가속도는 다음과 같다.', d1_display),
        ('report1-e5',
         'Turn the equation for s into the equation for the variance: s squared equals the same fraction times the '
         'same sum, with no square root.', d1_var),
    ],
    refuse=[('report1-r',
             'Give the period equation in section 2 the equation number (1) at its right edge, as Word numbers '
             'equations.',
             'an equation number is not something an equation can hold here')],
)

D2 = doc(
    '# 2학기 기말 대비 수학 활동지',
    '이름: ________  반: ____  번호: ____',
    '## 1. 이차방정식',
    '이차방정식 %s (%s)의 근은 %s 이다.' % (M('quadeq'), M('aneq0'), M('quadroot')),
    ['1. %s의 두 근을 구하시오.' % M('q1eq'),
     '1. 판별식 %s를 이용하여 %s의 근의 개수를 말하시오.' % (M('disc'), M('q2eq'))],
    '## 2. 수열의 합',
    '등차수열의 합은 첫째항 %s과 끝항 %s으로 나타낸다.' % (M('a1'), M('an')),
    M('arith'),
    '등비수열의 합 (%s):' % M('rneq1'),
    M('geom'),
    '자연수의 거듭제곱의 합:',
    M('squares'),
    '## 3. 삼각함수와 극한',
    M('pyth'),
    M('limsin'),
    '절댓값 함수는 다음과 같이 정의한다.',
    '<keep id="k1" kind="math" summary="oMathPara"/>',
    '## 4. 행렬',
    '%s일 때 %s이다.' % (M('matA'), M('detA')),
)


def d2_write(d):
    insert_after(d, '판별식', ['1. %s의 중근을 구하시오.' % M('q3eq')])


def d2_cubes(d):
    set_line(d, M('squares'), M('cubes'))


def d2_inline(d):
    insert_after(d, '의 근은', ['', '두 근의 합은 %s, 곱은 %s이다.' % (M('sumroots'), M('prodroots'))])


def d2_cond(d):
    set_line(d, '등비수열의 합', '등비수열의 합:')


def d2_display(d):
    k = find(d, '의 근은')
    d[k:k + 1] = ['이차방정식 %s (%s)의 근은 다음과 같다.' % (M('quadeq'), M('aneq0')), '', M('quadroot')]


def d2_matrix(d):
    set_line(d, M('matA'), '%s일 때 %s이다.' % (M('matA5'), M('detA1')))


SPEC2 = dict(
    doc=D2, fm=DOC_FM,
    read=('sheet2-q1',
          'In the formula for the sum of squares in section 2, what is the denominator of the fraction on the right '
          'side, and what is the lower limit of the sum (written as an equation such as i=0)? Answer as '
          '`ANSWER: <denominator> | <lower limit>`.'),
    read_expect='ANSWER: 6 | k=1',
    write=('sheet2-w',
           'Add a third question at the end of the numbered list in section 1: x squared plus 4x plus 4 equals 0, as '
           'an equation, followed by the text 의 중근을 구하시오.', d2_write),
    edits=[
        ('sheet2-e1',
         'Turn the sum of squares formula into the sum of cubes: the sum from k=1 to n of k cubed equals the square '
         'of the fraction n(n+1) over 2, that fraction in parentheses that grow with it, then squared.', d2_cubes),
        ('sheet2-e2',
         'Right after the paragraph with the quadratic formula in section 1, add a paragraph: 두 근의 합은 X, 곱은 '
         'Y이다. where X is minus the fraction b over a and Y is the fraction c over a, each an inline equation.',
         d2_inline),
        ('sheet2-e3',
         'In section 2, remove the condition in parentheses (r ≠ 1) from the line before the geometric series '
         'formula, with its space, so that line reads 등비수열의 합:', d2_cond),
        ('sheet2-e4',
         'In section 1, make the quadratic formula a display equation: the sentence ends 의 근은 다음과 같다. and the '
         'formula follows in a paragraph of its own.', d2_display),
        ('sheet2-e5',
         'In section 4, change the matrix entry in the second row, second column from 4 to 5, and the determinant in '
         'the same sentence from −2 to −1.', d2_matrix),
    ],
    refuse=[('sheet2-r',
             'Turn the kept definition of the absolute value function in section 3 (a brace with two cases) into an '
             'equation you can edit, keeping both cases under one brace.',
             'a brace with cases is not something an equation can hold here')],
)

D3 = doc(
    '# 진동 저감 장치 VD-200 설계 사양서',
    '문서 번호: ENG-2026-114 · 개정 2',
    '## 1. 개요',
    '본 사양서는 VD-200의 운동 방정식, 강성 행렬, 응답 에너지와 원가 산정 기준을 정한다.',
    '부품 단가는 $12이며, 시제품 3대 제작 예산은 $4,500이다.',
    '## 2. 운동 방정식',
    '2자유도 모델의 운동 방정식은 다음과 같다.',
    M('motion'),
    '강성 행렬 %s는 다음과 같다.' % M('K'),
    M('stiff'),
    '고유진동수 %s은 %s에서 구한다.' % (M('omegan'), M('chareq')),
    '## 3. 응답 에너지',
    '입력 가속도 %s에 대한 누적 응답 에너지는 다음과 같이 정의한다.' % M('at'),
    M('energy'),
    '감쇠비는 %s이며, 설계 기준은 %s이다.' % (M('zeta'), M('zetarange')),
    '## 4. 원가',
    ['| 항목 | 단가 | 수량 |',
     '|---|---|---|',
     '| 스프링 | $12 | 4 |',
     '| 댐퍼 | $85 | 2 |',
     '| 브래킷 | $9.50 | 4 |'],
    '총 원가 %s는 부품 종류 수 %s에 대해 %s로 계산한다.' % (M('P'), M('N'), M('costsum')),
)


def d3_write(d):
    insert_after(d, '고유진동수', ['', M('damp')])


def d3_stiff(d):
    set_line(d, M('stiff'), M('stiff2'))


def d3_price(d):
    replace_in(d, '부품 단가는', '$4,500이다.', '$4,500이다. 부품 %s개의 원가는 %s 달러이다.' % (M('n'), M('12n')))


def d3_inf(d):
    set_line(d, M('energy'), M('energyinf'))


def d3_inline(d):
    k = find(d, '운동 방정식은 다음과 같다.')
    assert d[k + 1] == '' and d[k + 2] == M('motion')
    d[k:k + 3] = ['2자유도 모델의 운동 방정식은 %s이다.' % M('motion')]


SPEC3 = dict(
    doc=D3, fm=DOC_FM,
    read=('spec3-q1',
          'What is the exponent of ω in the equation the natural frequency is found from, and what is the upper '
          'limit of the integral in the energy equation? Answer as `ANSWER: <exponent> | <upper limit>`.'),
    read_expect='ANSWER: 2 | T',
    write=('spec3-w',
           'At the end of section 2, after the paragraph about the natural frequency, add a paragraph holding only the '
           'damping matrix equation: C equals the 2-by-2 matrix in square brackets whose first row is c sub 1 plus c '
           'sub 2, then minus c sub 2, and whose second row is minus c sub 2, then c sub 2.', d3_write),
    edits=[
        ('spec3-e1',
         'In the stiffness matrix K, change the entry in the second row, second column from k sub 2 to k sub 2 plus '
         'k sub 3.', d3_stiff),
        ('spec3-e2',
         'At the end of the paragraph with the unit price in section 1, add the sentence 부품 n개의 원가는 12n '
         '달러이다. (after a space), with n and 12n as inline equations; 12, 4,500 and every other amount stay '
         'money in the text.', d3_price),
        ('spec3-e3', 'In the energy equation, change the upper limit of the integral from T to infinity.', d3_inf),
        ('spec3-e4',
         'In section 2, make the equation of motion inline: the sentence before it becomes 2자유도 모델의 운동 '
         '방정식은 <the equation>이다. and the equation\'s own paragraph is removed.', d3_inline),
    ],
    refuse=[('spec3-r1', 'In the stiffness matrix, make the two off-diagonal entries (minus k sub 2) red.',
             'a colour inside an equation is not something an equation can hold here'),
            ('spec3-r2',
             'In section 4, after the sentence about the total cost, add a paragraph holding one equation for the unit '
             'cost of a spring with the dollar sign inside the equation: c sub s equals $12.',
             'an equation cannot hold a $; money is written as text outside it')],
)

SPECS = {('doc-math', 1): SPEC1, ('doc-math', 2): SPEC2, ('doc-math', 3): SPEC3}


def spec(decision, rep):
    return SPECS[decision, rep]


def keeps(items):
    return [m.group(0) for it in items for m in re.finditer(r'<keep\b[^>]*/>', it)]
