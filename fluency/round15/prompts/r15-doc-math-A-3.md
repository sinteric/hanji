You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a Word (docx) document. It begins with a front matter block between two `---` lines; keep it as it is. The body is Markdown: `#` headings, one line per paragraph, `- ` and `1. ` list items (`1.` for every numbered item), `**bold**` and `*italic*`, pipe tables (a header row, a `---` row, then one line per row). A blank line only separates blocks; it is never a paragraph itself. `<keep id="…" kind="…" summary="…"/>` stands for content kept for you; leave every one exactly as it is (you may delete one).

### Equations

An equation (Word's equation editor) is written in the text where it is, between two `$`: `$…$`.

- An equation alone in its paragraph (its whole line, list item or table cell) is a display equation: Word sets it on its own line, centred. An equation inside a sentence is inline. To make an inline equation a display one, move it into a paragraph of its own; to make a display equation inline, move it into a sentence and delete its paragraph.
- A `$` opens an equation only when the next character is not a space, and the equation ends at the next `$` that follows a non-space and is not followed by a digit. So `$5와 $10` is ordinary text. A `$` that is money but would open an equation by that rule (because a later `$` in the same paragraph could close it) is written `\$`, as in `단가는 \$12이며 수량은 $n$이다`. An equation directly followed by a digit, or starting or ending with a space, is written `<math>…</math>` instead of `$…$`.
- An equation holds fractions, superscripts and subscripts, square and other roots, sums, products and integrals with their limits, brackets of every kind, Greek letters and symbols, functions (sin, cos, tan, log, ln, exp, lim, max, min, det), accents (hat, bar, vector arrow, dot, double dot, tilde) and matrices, each written as shown below.
- Refused, with the reason: anything else in an equation (a brace with cases, several aligned lines, an equation number, a colour, a font, a box), a `$` inside an equation (money is written as text outside it), and a bracket or brace that is not closed.
- `<keep kind="math" …/>` is an equation holding something outside that list. It cannot be edited or rewritten; you may move or delete it.

Besides Markdown, only the tags and markers described here exist; there are no other tags or attributes.

### Writing an equation

An equation is written in LaTeX: letters, digits and `+ - = < > ( ) [ ] |` as themselves, everything else as a command starting with `\`. Braces `{…}` group what belongs together and are never shown. Spaces do not matter.

- Fraction `\frac{a+b}{c}`; binomial coefficient `\binom{n}{k}`.
- Superscript `x^2`, subscript `x_i`, both `x_i^2`; more than one character goes in braces: `x^{n-k}`, `a_{ij}`.
- Square root `\sqrt{x}`, other roots `\sqrt[3]{x}`.
- Sum `\sum_{i=1}^{n} x_i`, product `\prod_{k=1}^{n} k`, integral `\int_{0}^{1} f(x)\,dx` (also `\iint`, `\oint`): the limits are the operator's subscript and superscript.
- Brackets `(x)`, `[x]`, `\{x\}`, `|x|`, `\langle x\rangle`; `\left(` … `\right)` makes them grow with what they hold.
- Greek `\alpha`, `\beta`, `\theta`, `\pi`, `\sigma`, `\omega`, `\Delta` …; symbols `\pm`, `\times`, `\cdot`, `\le`, `\ge`, `\neq`, `\approx`, `\infty`, `\to`, `\partial`, `\cdots`.
- Functions `\sin x`, `\cos^2\theta`, `\log_2 x`, `\ln x`, `\lim_{n\to\infty} a_n`, `\max`, `\det A`.
- Accents `\hat{x}`, `\bar{x}`, `\vec{v}`, `\dot{x}`, `\ddot{x}`, `\tilde{x}`.
- Matrix `\begin{pmatrix}a&b\\c&d\end{pmatrix}`: `&` between cells, `\\` between rows; `bmatrix` for square brackets, `vmatrix` for bars, `matrix` for none.
- A space such as `\,` may be written; it changes nothing.

Example (an inline equation in a sentence that also holds money, then two display equations):

```
근의 공식은 $x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$ 이고, 단가는 $5와 $10이다.

$\sum_{i=1}^{n} x_i^2$

$R=\begin{pmatrix}\cos\theta&-\sin\theta\\\sin\theta&\cos\theta\end{pmatrix}$
```

An equation is written exactly as shown.     
## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: document
format: docx
schema: 1
---
# 진동 저감 장치 VD-200 설계 사양서

문서 번호: ENG-2026-114 · 개정 2

## 1. 개요

본 사양서는 VD-200의 운동 방정식, 강성 행렬, 응답 에너지와 원가 산정 기준을 정한다.

부품 단가는 $12이며, 시제품 3대 제작 예산은 $4,500이다.

## 2. 운동 방정식

2자유도 모델의 운동 방정식은 다음과 같다.

$M\ddot{x}+C\dot{x}+Kx=F(t)$

강성 행렬 $K$는 다음과 같다.

$K=\begin{bmatrix}k_1+k_2&-k_2\\-k_2&k_2\end{bmatrix}$

고유진동수 $\omega_n$은 $\det(K-\omega^2M)=0$에서 구한다.

## 3. 응답 에너지

입력 가속도 $a(t)$에 대한 누적 응답 에너지는 다음과 같이 정의한다.

$E=\int_{0}^{T}m\,a(t)^2\,dt$

감쇠비는 $\zeta=\frac{c}{2\sqrt{km}}$이며, 설계 기준은 $0.05\le\zeta\le0.2$이다.

## 4. 원가

| 항목 | 단가 | 수량 |
|---|---|---|
| 스프링 | $12 | 4 |
| 댐퍼 | $85 | 2 |
| 브래킷 | $9.50 | 4 |

총 원가 $P$는 부품 종류 수 $N$에 대해 $P=\sum_{j=1}^{N}p_jq_j$로 계산한다.
=== FILE END ===

## Tasks

1. `spec3-q1` (read): What is the exponent of ω in the equation the natural frequency is found from, and what is the upper limit of the integral in the energy equation? Answer as `ANSWER: <exponent> | <upper limit>`.
2. `spec3-w` (write): At the end of section 2, after the paragraph about the natural frequency, add a paragraph holding only the damping matrix equation: C equals the 2-by-2 matrix in square brackets whose first row is c sub 1 plus c sub 2, then minus c sub 2, and whose second row is minus c sub 2, then c sub 2.
3. `spec3-e1` (edit): In the stiffness matrix K, change the entry in the second row, second column from k sub 2 to k sub 2 plus k sub 3.
4. `spec3-e2` (edit): At the end of the paragraph with the unit price in section 1, add the sentence 부품 n개의 원가는 12n 달러이다. (after a space), with n and 12n as inline equations; 12, 4,500 and every other amount stay money in the text.
5. `spec3-e3` (edit): In the energy equation, change the upper limit of the integral from T to infinity.
6. `spec3-e4` (edit): In section 2, make the equation of motion inline: the sentence before it becomes 2자유도 모델의 운동 방정식은 <the equation>이다. and the equation's own paragraph is removed.
7. `spec3-r1` (edit): In the stiffness matrix, make the two off-diagonal entries (minus k sub 2) red.
8. `spec3-r2` (edit): In section 4, after the sentence about the total cost, add a paragraph holding one equation for the unit cost of a spring with the dollar sign inside the equation: c sub s equals $12.

## Rules

- Read tasks: answer in the form the task asks for, starting with `ANSWER:`.
- Write and edit tasks: answer with exact text edits. Each edit is `{"old": "...", "new": "..."}`: `old` is copied exactly from the file (same spaces and characters) and occurs exactly once in it, and `new` replaces it. Edits apply in order. Change only what the task asks for; every other line must stay exactly as it is.
- If a task cannot be done in this file format, do not edit: answer `REFUSE: <one sentence why>` and `"edits": []`. Refuse only when the task cannot be done as asked.

## Answer format

Reply with one JSON object and nothing else:

```
{"answers": [
  {"task_id": "…", "text": "ANSWER: …"},
  {"task_id": "…", "edits": [{"old": "…", "new": "…"}]},
  {"task_id": "…", "text": "REFUSE: …", "edits": []}
]}
```

One entry per task, in the order of the tasks.
