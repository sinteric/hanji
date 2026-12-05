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
# 2학기 기말 대비 수학 활동지

이름: ________  반: ____  번호: ____

## 1. 이차방정식

이차방정식 $ax^2+bx+c=0$ ($a\neq0$)의 근은 $x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$ 이다.

1. $x^2-5x+6=0$의 두 근을 구하시오.
1. 판별식 $D=b^2-4ac$를 이용하여 $2x^2+3x+5=0$의 근의 개수를 말하시오.

## 2. 수열의 합

등차수열의 합은 첫째항 $a_1$과 끝항 $a_n$으로 나타낸다.

$S_n=\frac{n(a_1+a_n)}{2}$

등비수열의 합 ($r\neq1$):

$S_n=\frac{a(r^n-1)}{r-1}$

자연수의 거듭제곱의 합:

$\sum_{k=1}^{n}k^2=\frac{n(n+1)(2n+1)}{6}$

## 3. 삼각함수와 극한

$\sin^2\theta+\cos^2\theta=1$

$\lim_{x\to0}\frac{\sin x}{x}=1$

절댓값 함수는 다음과 같이 정의한다.

<keep id="k1" kind="math" summary="oMathPara"/>

## 4. 행렬

$A=\begin{pmatrix}1&2\\3&4\end{pmatrix}$일 때 $\det A=-2$이다.
=== FILE END ===

## Tasks

1. `sheet2-q1` (read): In the formula for the sum of squares in section 2, what is the denominator of the fraction on the right side, and what is the lower limit of the sum (written as an equation such as i=0)? Answer as `ANSWER: <denominator> | <lower limit>`.
2. `sheet2-w` (write): Add a third question at the end of the numbered list in section 1: x squared plus 4x plus 4 equals 0, as an equation, followed by the text 의 중근을 구하시오.
3. `sheet2-e1` (edit): Turn the sum of squares formula into the sum of cubes: the sum from k=1 to n of k cubed equals the square of the fraction n(n+1) over 2, that fraction in parentheses that grow with it, then squared.
4. `sheet2-e2` (edit): Right after the paragraph with the quadratic formula in section 1, add a paragraph: 두 근의 합은 X, 곱은 Y이다. where X is minus the fraction b over a and Y is the fraction c over a, each an inline equation.
5. `sheet2-e3` (edit): In section 2, remove the condition in parentheses (r ≠ 1) from the line before the geometric series formula, with its space, so that line reads 등비수열의 합:
6. `sheet2-e4` (edit): In section 1, make the quadratic formula a display equation: the sentence ends 의 근은 다음과 같다. and the formula follows in a paragraph of its own.
7. `sheet2-e5` (edit): In section 4, change the matrix entry in the second row, second column from 4 to 5, and the determinant in the same sentence from −2 to −1.
8. `sheet2-r` (edit): Turn the kept definition of the absolute value function in section 3 (a brace with two cases) into an equation you can edit, keeping both cases under one brace.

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
