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
# 단진자 주기 측정 실험 보고서

물리학실험 2반 3조 · 2026년 11월 28일

## 1. 목적

단진자의 주기 $T$와 길이 $L$의 관계를 확인하고, 측정한 주기로 중력가속도 $g$를 구한다.

## 2. 이론

진폭이 작을 때 단진자의 주기는 다음과 같다.

$T=2\pi\sqrt{\frac{L}{g}}$

따라서 중력가속도는 $g=\frac{4\pi^2L}{T^2}$ 이다.

## 3. 측정과 분석

진자 길이 $L=0.80$ m에서 주기를 10회 측정하였다. 평균 주기와 표본 표준편차는 다음 식으로 구했다.

$\bar{T}=\frac{1}{n}\sum_{i=1}^{n}T_i$

$s=\sqrt{\frac{1}{n-1}\sum_{i=1}^{n}(T_i-\bar{T})^2}$

| 회차 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| 주기 (s) | 1.79 | 1.80 | 1.81 | 1.79 | 1.80 |

측정 장비 대여료는 $15였고, 추가 추는 $3에 구입했다.

## 4. 결론

측정한 중력가속도는 $g=9.79$ m/s²로 표준값 $g=9.81$ m/s²와 0.2% 차이가 난다.

<keep id="k1" kind="drawing" summary="그림 1. 실험 장치"/>
=== FILE END ===

## Tasks

1. `report1-q1` (read): In the equation for g in section 2, what is the exponent of T? And what is the upper limit of the sum in the equation for the mean period in section 3? Answer as `ANSWER: <exponent> | <upper limit>`.
2. `report1-w` (write): Right after the paragraph that begins 따라서 중력가속도는, add a paragraph holding only this equation: the fraction T sub 1 over T sub 2 equals the square root of the fraction L sub 1 over L sub 2.
3. `report1-e1` (edit): In the equation for the sample standard deviation s, change the fraction 1 over n−1 to 1 over n. Leave the rest of the equation as it is.
4. `report1-e2` (edit): At the end of the paragraph that begins 진자 길이, add the sentence 여기서 n=10이다. (after a space), with n=10 as an inline equation and 이다. right after it.
5. `report1-e3` (edit): Delete the equation for the mean period in section 3, with its paragraph.
6. `report1-e4` (edit): In section 2, take the equation for g out of its sentence and put it in a paragraph of its own right after that sentence; the sentence becomes 따라서 중력가속도는 다음과 같다.
7. `report1-e5` (edit): Turn the equation for s into the equation for the variance: s squared equals the same fraction times the same sum, with no square root.
8. `report1-r` (edit): Give the period equation in section 2 the equation number (1) at its right edge, as Word numbers equations.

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
