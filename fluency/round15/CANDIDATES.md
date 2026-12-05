# Round 15 candidates: Word equations (docx math)

A Word equation (OMML: `m:oMath` inline, `m:oMathPara` display) is a `<keep kind="math"/>` today
(`crates/hanji-docx/src/ooxml.rs` maps `oMath` and `oMathPara` to `math`; §5.2, Equations (hwpx): "docx math (OMML)
stays a placeholder"). hwpx equations are already `$…$` with Hancom's script as the body. In the corpus that is 2 docx
keeps ([docs/keep-census.md](../../docs/keep-census.md)), both display equations:

| file | OMML | what it shows |
|---|---|---|
| `prototype/remainder/corpus/loadAndSave.docx` | `m:oMathPara` › `m:oMath`: `m:sSup` on an `m:d`, `m:nary` with `m:chr` ∑ and `m:grow`, an `m:d` around an `m:f` of `m:type noBar`, `m:sSup` ×2 | (x+a)ⁿ = ∑ₖ₌₀ⁿ (n choose k) xᵏ aⁿ⁻ᵏ |
| `prototype/remainder/corpus/testWORD_2006ml.docx` | `m:oMathPara` › `m:oMath` › `m:f` | 3/4 |

Every `m:r` holds `w:rPr` with `w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"` (some also `w:eastAsia`,
`w:cs`); every structure's `m:…Pr` holds an `m:ctrlPr` with the same fonts (and `w:i` in testWORD_2006ml).

The owner approved two candidates on 2026-12-05. Both keep §5.2's `$…$` / `<math>…</math>` syntax and pandoc's `$`
rule; they differ in the notation of the equation's body. A is LaTeX, B is Word's own linear format (UnicodeMath).
This file shows them; the kit is this folder.

**Rule for every behaviour below: do what Word does.** The probes (P1–P5) ran in Microsoft Word for Mac 16.115.1
(build 26111533) on 2026-12-05, system locale `ko_KR`, through its scripting interface (`make new document`,
`create new equation in document … from range …`, `build up`, `linearize`, `display type`, `delete`, `save as`), on
new documents of Word's default template and on copies of the two corpus files, all in Word's container folder. What
the scripting interface cannot do is marked *unprobed*, with what the OMML specification or the corpus shows
instead. The probe files were deleted afterwards.

## The probes

- **P1, display and inline (probed).** Text `x=(-b±√(b^2-4ac))/(2a)` alone in its paragraph, made an equation and
  built up, was saved as `<w:p><m:oMathPara><m:oMath>…</m:oMath></m:oMathPara></w:p>`, with **no `m:oMathParaPr`
  and no `m:jc`**; the same text inside `이차방정식의 근은 … 이다.` was saved as a bare `m:oMath` between the
  paragraph's `w:r` runs (`이차방정식의`, ` 근은 `, then the equation, then ` 이다.`). The justification comes from
  `settings.xml`, which Word wrote as `<m:mathPr><m:mathFont m:val="Cambria Math"/><m:brkBin m:val="before"/>
  <m:brkBinSub m:val="--"/><m:smallFrac m:val="0"/><m:dispDef/><m:lMargin m:val="0"/><m:rMargin m:val="0"/>
  <m:defJc m:val="centerGroup"/><m:wrapIndent m:val="1440"/><m:intLim m:val="subSup"/><m:naryLim
  m:val="undOvr"/></m:mathPr>`. Every `m:r` got `<w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria
  Math"/></w:rPr>` (a Greek letter's run also `w:hint="eastAsia"`, some `w:cs`), every structure an `m:ctrlPr`
  with the same fonts and `<w:i/>`. A minus stays U+002D in `m:t`; Word shows it as a minus.
- **P2, alone means display (probed).** An inline equation (`앞 x^2 뒤`, display type *inline*) whose text around it
  was deleted became *display* and was saved as an `m:oMathPara`. Setting a display equation alone in its paragraph
  to inline made Word add a run holding one space after it (`<m:oMath>…</m:oMath><w:r><w:t> </w:t></w:r>`), so
  that it is not alone. In Word an equation alone in its paragraph is a display equation, and only that.
- **P3, the OMML of each construct (probed)**, built up from Word's linear format (the table below; 54 equations
  in six documents). Notable: parentheses around the operand of `/`, `^`, `_` and `√` are dropped (`(2a)` →
  `m:den` `2a`), elsewhere they are an `m:d`; `f(x)` is `f` then an `m:d`; an integral is an `m:nary` with no
  `m:chr` (∫ is the default), a sum and a product carry `m:chr`, none carries `m:limLoc` (it comes from
  `m:intLim` / `m:naryLim`); `∮_C` got `m:supHide`; `√x` got `m:degHide m:val="1"` and an empty `m:deg`; a function
  name is a run with `<m:rPr><m:sty m:val="p"/></m:rPr>` inside `m:fName`, `lim_(n→∞)` an `m:limLow` inside
  `m:fName`, `log_2` an `m:sSub` inside it; a hat accent writes no `m:chr` (U+0302 is the default), the others
  write theirs (U+0304, U+0305, U+20D7, U+0307, U+0308, U+0303); `¯(x)` is `m:bar` with `m:pos top`, `▁(x)` an
  `m:bar` with no `m:pos`; `■(1&0@0&1)` is an `m:m` with `m:mcs` › `m:mc` (`m:count` 2, `m:mcJc center`) and
  `m:mr` › `m:e` per cell, inside an `m:d` when written in brackets; `(n¦k)` is an `m:d` around an `m:f` with
  `m:type noBar`, as in `loadAndSave.docx`. A space ends an operand: `1/N ∑…` → `1/N` then the sum, while
  `lim_(x→0) sin⁡x/x` became a fraction whose numerator is all of `lim sin x`. The precomposed `ẋ` (U+1E8B) stayed
  a letter; `x` followed by U+0307 became an accent.
- **P4, the linear formats (UnicodeMath probed, LaTeX unprobed).** `create new equation` and `build up` convert
  Word's linear format by script, and `linearize` gives it back. The two corpus equations linearize as
  `(𝑥+𝑎)^𝑛=∑_(𝑘=0)^𝑛▒〖(𝑛¦𝑘) 𝑥^𝑘 𝑎^(𝑛−𝑘) 〗` and `3/4` (math italic letters, `▒` before an operator's operand, `〖〗`
  grouping, U+2061 after a function name, U+2212 for minus). Building up LaTeX text (`x=\frac{-b\pm\sqrt{…}}{2a}`,
  `\sum_{i=1}^{n} x_i^2`, `\begin{pmatrix}…`) with Word in its default input format left it as literal text
  (`\frac` as letters, `{…}` as brace delimiters), and `\alpha` was not converted either. Word's *Unicode / LaTeX*
  switch on the Equation tab is not in the scripting dictionary (no property or command), so **Word's LaTeX
  conversion is unprobed**: A's OMML is inferred from the OMML specification and from P3, by building each A body
  into the same tree as its B body (the kit asserts this for all 53 equations, and for the corpus equation in
  Word's own linearized form).
- **P5, the corpus in Word (probed).** Both corpus files opened with their equation as *display*;
  `linearize` gave P4's text.
- **Unprobed:** what Word writes from LaTeX (P4); typing an equation with *Insert › Equation* (UI only);
  justification set by hand (`m:oMathParaPr` › `m:jc`), which the corpus and P1 do not hold.

## The subset (both candidates)

An equation built only from these is shown as `$…$`; any other OMML stays `<keep kind="math"/>`. The OMML column is
what P3 recorded.

| construct | OMML (P3) | A: LaTeX | B: linear format |
|---|---|---|---|
| fraction | `m:f` | `\frac{a+b}{c}` | `(a+b)/c` |
| binomial coefficient | `m:d` › `m:f` with `m:type noBar` | `\binom{n}{k}` | `(n¦k)` |
| superscript | `m:sSup` | `x^2`, `x^{n-k}` | `x^2`, `x^(n-k)` |
| subscript | `m:sSub` | `x_i`, `a_{ij}` | `x_i`, `a_(ij)` |
| both | `m:sSubSup` | `x_i^2` | `x_i^2` |
| square root | `m:rad`, `m:degHide`, empty `m:deg` | `\sqrt{x}` | `√x`, `√(x+1)` |
| other root | `m:rad` with `m:deg` | `\sqrt[3]{x}` | `∛x`, `√(3&x)` |
| sum, product | `m:nary` with `m:chr` ∑ / ∏, `m:sub`, `m:sup` | `\sum_{i=1}^{n} x_i`, `\prod` | `∑_(i=1)^n x_i`, `∏` |
| integral | `m:nary` (no `m:chr`), `∬`, `∮` with `m:chr` | `\int_{0}^{1} f(x)\,dx`, `\iint`, `\oint` | `∫_0^1 f(x) dx`, `∬`, `∮` |
| brackets | `m:d` (`m:begChr` / `m:endChr` unless parentheses) | `(x)`, `[x]`, `\{x\}`, `\|x\|`, `\langle x\rangle`, `\left(…\right)` | `(x)`, `[x]`, `{x}`, `\|x\|`, `⟨x⟩` |
| Greek, symbols | `m:r` | `\alpha`, `\pm`, `\le`, `\infty`, `\to` | `α`, `±`, `≤`, `∞`, `→` |
| function | `m:func` › `m:fName` (`m:sty p`) | `\sin x`, `\cos^2\theta`, `\ln x`, `\det A` | `sin x`, `cos^2 θ`, `ln x`, `det A` |
| limit, log base | `m:fName` › `m:limLow` / `m:sSub` | `\lim_{n\to\infty} a_n`, `\log_2 x` | `lim_(n→∞) a_n`, `log_2 x` |
| accent | `m:acc` (`m:chr` U+0302 default, U+0304/0305, U+20D7, U+0307, U+0308, U+0303) | `\hat{x}`, `\bar{x}`, `\vec{v}`, `\dot{x}`, `\ddot{x}`, `\tilde{x}` | `x̂`, `x̄`, `v⃗`, `ẋ`, `ẍ`, `x̃` (combining characters) |
| overbar | `m:bar` `m:pos top` | `\overline{x}` | `¯(x)` |
| matrix | `m:m` (`m:mcs`, `m:mr`), in an `m:d` for brackets | `\begin{pmatrix}a&b\\c&d\end{pmatrix}`, `bmatrix`, `vmatrix`, `matrix` | `(■(a&b@c&d))`, `[■(…)]`, `\|■(…)\|`, `■(…)` |

**A.** LaTeX inside `$…$`:

```
이차방정식의 근은 $x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$ 이다.

$\sum_{i=1}^{n} x_i^2$
```

**B.** Word's linear format (UnicodeMath) inside `$…$`:

```
이차방정식의 근은 $x=(-b±√(b^2-4ac))/(2a)$ 이다.

$∑_(i=1)^n x_i^2$
```

A is the notation models and people write most; Word converts it only when its input format is switched to LaTeX
(P4, unprobed by script), and hwpx's Hancom script is neither. B is what Word itself types and linearizes (P4), so
an equation read from a file can be shown exactly as Word shows it in linear mode, and it reads close to the
rendered equation; its risks are precedence (a space ends an operand, `/` takes the run before it: `4π^2L/T^2`
puts `L` in the exponent's run, `lim_(x→0) sin⁡x/x` divides the limit, P3) and characters a keyboard lacks (`√`,
`∑`, `■`, combining accents). A's risks are commands outside the subset (`\tag`, `\begin{cases}`, `\color`) and
braces.

## Decisions (the same under A and B)

1. **Reading:** an `m:oMathPara` holding one `m:oMath`, or an `m:oMath` in a paragraph, whose content is all in
   the subset, is `$…$` in the candidate's notation, where it is in its paragraph. An equation alone in its
   paragraph is the display one (P2). Its run and control properties (Cambria Math, P1) stay in the remainder.
2. **Editing a term** rewrites the equation's OMML from the edited body, writing Word's properties (P1: `w:rFonts`
   Cambria Math on every run, `m:ctrlPr` with `w:i` on every structure, `m:sty p` on a function name, the elements
   of P3's table).
3. **Adding an inline equation:** `$…$` inside a sentence writes an `m:oMath` between the paragraph's runs, the run
   around it split (P1).
4. **Adding a display equation:** a paragraph holding only `$…$` writes `<w:p><m:oMathPara><m:oMath>…`, with no
   `m:oMathParaPr` (P1).
5. **Deleting** the body and its `$` removes the `m:oMath` (and its `m:oMathPara`); a paragraph left empty is
   deleted with it, as any paragraph.
6. **Inline to display:** moving an equation into a paragraph of its own makes it display (`m:oMathPara`), as Word
   does when the text around it goes (P2); moving a display equation into a sentence makes it a bare `m:oMath`.
7. **Canonical form:** `$…$` wherever it reads back, else `<math>…</math>` (§5.2); a `$` that is money and could
   open an equation is written `\$`. The kit's seeds hold money (`$12`, `$4,500`, `$15`) beside equations.
8. **Still `<keep kind="math"/>`:** OMML outside the subset: `m:eqArr` (aligned lines and cases), `m:groupChr`,
   `m:borderBox`, `m:box`, `m:phant`, `m:sPre`, `m:limUpp`, an equation number, run formatting other than the
   equation font (a colour, bold, a size), and literal text runs (`m:nor`).
9. **Refused, with the reason:** an equation body outside the subset (a brace with cases, aligned lines, an
   equation number, a colour, `\color` / `#(1)` / `█(…)`), a `$` inside an equation (money is text outside it),
   an unbalanced brace, bracket or parenthesis, `$$…$$`, and the other notation's syntax.

## Not decided here

- hwpx equations stay Hancom's script (§5.2, Equations (hwpx)); under either candidate a Document's math notation
  then depends on its format. Converting between Hancom's script and OMML is not part of this round.
- Word's LaTeX conversion (P4, unprobed): whether Word's own LaTeX input gives the OMML the table lists for every A
  form.
- Justification set by hand (`m:oMathParaPr` › `m:jc`) and line breaking inside an equation are kept in the
  remainder and not shown; whether to show them is open.
