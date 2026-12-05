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

An equation is written in Word's linear format (UnicodeMath): letters, digits, operators and symbols as the characters themselves (`α`, `±`, `≤`, `∞`, `→`), and the structures below. Parentheses around the operand of `/`, `^`, `_` or `√` group it and are not shown; anywhere else they are shown. A space ends an operand.

- Fraction `(a+b)/c`; binomial coefficient `(n¦k)`.
- Superscript `x^2`, subscript `x_i`, both `x_i^2`; more than one character goes in parentheses: `x^(n-k)`, `a_(ij)`.
- Square root `√x` or `√(x+1)`, other roots `∛x` or `√(3&x)`.
- Sum `∑_(i=1)^n x_i`, product `∏_(k=1)^n k`, integral `∫_0^1 f(x) dx` (also `∬`, `∮`): the limits are the operator's subscript and superscript, then a space before what it applies to.
- Brackets `(x)`, `[x]`, `{x}`, `|x|`, `⟨x⟩`; they grow with what they hold.
- Greek `α`, `β`, `θ`, `π`, `σ`, `ω`, `Δ` …; symbols `±`, `×`, `⋅`, `≤`, `≥`, `≠`, `≈`, `∞`, `→`, `∂`, `⋯`.
- Functions `sin x`, `cos^2 θ`, `log_2 x`, `ln x`, `lim_(n→∞) a_n`, `max`, `det A`: the name, then a space.
- Accents: the combining character right after its letter: `x̂` (U+0302), `x̄` (U+0304), `v⃗` (U+20D7), `ẋ` (U+0307), `ẍ` (U+0308), `x̃` (U+0303).
- Matrix `■(a&b@c&d)`: `&` between cells, `@` between rows; in `(…)` for parentheses, `[…]` for square brackets, `|…|` for bars.
- Because a space ends an operand, `1/n ∑_(i=1)^n x_i` is 1/n times the sum, and `(4π^2 L)/T` keeps L in the fraction.

Example (an inline equation in a sentence that also holds money, then two display equations):

```
근의 공식은 $x=(-b±√(b^2-4ac))/(2a)$ 이고, 단가는 $5와 $10이다.

$∑_(i=1)^n x_i^2$

$R=(■(cos θ&-sin θ@sin θ&cos θ))$
```
