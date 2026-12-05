BASICS = """\
A file is plain text: a Word (docx) document. It begins with a front matter block between two `---` lines; keep \
it as it is. The body is Markdown: `#` headings, one line per paragraph, `- ` and `1. ` list items (`1.` for every \
numbered item), `**bold**` and `*italic*`, pipe tables (a header row, a `---` row, then one line per row). A blank \
line only separates blocks; it is never a paragraph itself. `<keep id="…" kind="…" summary="…"/>` stands for \
content kept for you; leave every one exactly as it is (you may delete one).

### Equations

An equation (Word's equation editor) is written in the text where it is, between two `$`: `$…$`.

- An equation alone in its paragraph (its whole line, list item or table cell) is a display equation: Word sets it \
on its own line, centred. An equation inside a sentence is inline. To make an inline equation a display one, move \
it into a paragraph of its own; to make a display equation inline, move it into a sentence and delete its paragraph.
- A `$` opens an equation only when the next character is not a space, and the equation ends at the next `$` that \
follows a non-space and is not followed by a digit. So `$5와 $10` is ordinary text. A `$` that is money but would \
open an equation by that rule (because a later `$` in the same paragraph could close it) is written `\\$`, as in \
`단가는 \\$12이며 수량은 $n$이다`. An equation directly followed by a digit, or starting or ending with a space, is \
written `<math>…</math>` instead of `$…$`.
- An equation holds fractions, superscripts and subscripts, square and other roots, sums, products and integrals \
with their limits, brackets of every kind, Greek letters and symbols, functions (sin, cos, tan, log, ln, exp, lim, \
max, min, det), accents (hat, bar, vector arrow, dot, double dot, tilde) and matrices, each written as shown below.
- Refused, with the reason: anything else in an equation (a brace with cases, several aligned lines, an equation \
number, a colour, a font, a box), a `$` inside an equation (money is written as text outside it), and a bracket or \
brace that is not closed.
- `<keep kind="math" …/>` is an equation holding something outside that list. It cannot be edited or rewritten; \
you may move or delete it.

Besides Markdown, only the tags and markers described here exist; there are no other tags or attributes.
"""

MATH_A = """
### Writing an equation

An equation is written in LaTeX: letters, digits and `+ - = < > ( ) [ ] |` as themselves, everything else as a \
command starting with `\\`. Braces `{…}` group what belongs together and are never shown. Spaces do not matter.

- Fraction `\\frac{a+b}{c}`; binomial coefficient `\\binom{n}{k}`.
- Superscript `x^2`, subscript `x_i`, both `x_i^2`; more than one character goes in braces: `x^{n-k}`, `a_{ij}`.
- Square root `\\sqrt{x}`, other roots `\\sqrt[3]{x}`.
- Sum `\\sum_{i=1}^{n} x_i`, product `\\prod_{k=1}^{n} k`, integral `\\int_{0}^{1} f(x)\\,dx` (also `\\iint`, \
`\\oint`): the limits are the operator's subscript and superscript.
- Brackets `(x)`, `[x]`, `\\{x\\}`, `|x|`, `\\langle x\\rangle`; `\\left(` … `\\right)` makes them grow with what \
they hold.
- Greek `\\alpha`, `\\beta`, `\\theta`, `\\pi`, `\\sigma`, `\\omega`, `\\Delta` …; symbols `\\pm`, `\\times`, \
`\\cdot`, `\\le`, `\\ge`, `\\neq`, `\\approx`, `\\infty`, `\\to`, `\\partial`, `\\cdots`.
- Functions `\\sin x`, `\\cos^2\\theta`, `\\log_2 x`, `\\ln x`, `\\lim_{n\\to\\infty} a_n`, `\\max`, `\\det A`.
- Accents `\\hat{x}`, `\\bar{x}`, `\\vec{v}`, `\\dot{x}`, `\\ddot{x}`, `\\tilde{x}`.
- Matrix `\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}`: `&` between cells, `\\\\` between rows; `bmatrix` for square \
brackets, `vmatrix` for bars, `matrix` for none.
- A space such as `\\,` may be written; it changes nothing.

Example (an inline equation in a sentence that also holds money, then two display equations):

```
근의 공식은 $x=\\frac{-b\\pm\\sqrt{b^2-4ac}}{2a}$ 이고, 단가는 $5와 $10이다.

$\\sum_{i=1}^{n} x_i^2$

$R=\\begin{pmatrix}\\cos\\theta&-\\sin\\theta\\\\\\sin\\theta&\\cos\\theta\\end{pmatrix}$
```
"""

MATH_B = """
### Writing an equation

An equation is written in Word's linear format (UnicodeMath): letters, digits, operators and symbols as the \
characters themselves (`α`, `±`, `≤`, `∞`, `→`), and the structures below. Parentheses around the operand of `/`, \
`^`, `_` or `√` group it and are not shown; anywhere else they are shown. A space ends an operand.

- Fraction `(a+b)/c`; binomial coefficient `(n¦k)`.
- Superscript `x^2`, subscript `x_i`, both `x_i^2`; more than one character goes in parentheses: `x^(n-k)`, \
`a_(ij)`.
- Square root `√x` or `√(x+1)`, other roots `∛x` or `√(3&x)`.
- Sum `∑_(i=1)^n x_i`, product `∏_(k=1)^n k`, integral `∫_0^1 f(x) dx` (also `∬`, `∮`): the limits are the \
operator's subscript and superscript, then a space before what it applies to.
- Brackets `(x)`, `[x]`, `{x}`, `|x|`, `⟨x⟩`; they grow with what they hold.
- Greek `α`, `β`, `θ`, `π`, `σ`, `ω`, `Δ` …; symbols `±`, `×`, `⋅`, `≤`, `≥`, `≠`, `≈`, `∞`, `→`, `∂`, `⋯`.
- Functions `sin x`, `cos^2 θ`, `log_2 x`, `ln x`, `lim_(n→∞) a_n`, `max`, `det A`: the name, then a space.
- Accents: the combining character right after its letter: `x\u0302` (U+0302), `x\u0304` (U+0304), `v\u20d7` (U+20D7), `x\u0307` \
(U+0307), `x\u0308` (U+0308), `x\u0303` (U+0303).
- Matrix `■(a&b@c&d)`: `&` between cells, `@` between rows; in `(…)` for parentheses, `[…]` for square brackets, \
`|…|` for bars.
- Because a space ends an operand, `1/n ∑_(i=1)^n x_i` is 1/n times the sum, and `(4π^2 L)/T` keeps L in the \
fraction.

Example (an inline equation in a sentence that also holds money, then two display equations):

```
근의 공식은 $x=(-b±√(b^2-4ac))/(2a)$ 이고, 단가는 $5와 $10이다.

$∑_(i=1)^n x_i^2$

$R=(■(cos θ&-sin θ@sin θ&cos θ))$
```
"""

GUIDES = {
    ('doc-math', 'A'): BASICS + MATH_A,
    ('doc-math', 'B'): BASICS + MATH_B,
}


def example(dec, cand):
    g = GUIDES[dec, cand]
    k = g.index('```\n근의 공식은')
    return g[k + 4:g.index('```', k + 4)]


def _balance(dec):
    a, b = GUIDES[dec, 'A'], GUIDES[dec, 'B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nAn equation is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[dec, key] = GUIDES[dec, key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES[dec, 'A']) == len(GUIDES[dec, 'B'])


_balance('doc-math')
