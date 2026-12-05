# Fluency test results, round 15

## Round 15 — 2026-12-05

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 6 units, 48 tasks × 3 models = 144 answers. Every call returned parsed JSON. **Two
answers were invalid on the first try** (142/144 valid), both under B; the fix round sent them back with the
validator's error, and both stayed invalid.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Results

| cand | landed, first try | after one fix round | invalid, first try | answer chars | syntax flags, first try |
|---|---|---|---|---|---|
| A | 72 / 72 | 72 / 72 | 0 | 5,913 | none |
| B | 69 / 72 | 69 / 72 | 2 | 4,811 | none |

B's answers are 18.6% shorter than A's (4,811 against 5,913 chars).

A landed every task on the first try. B missed three: two copies of a combining accent that did not match the file
(invalid, and still invalid after the fix round) and one equation written with a different shape (valid, not
landed). By model, B is 17.1% shorter for Sonnet 5.5 (1,434 against 1,730), 17.5% for Haiku 5.5 (1,577 against
1,912) and 20.7% for Sonnet 4.6 (1,800 against 2,271): `(a+b)/c` against `\frac{a+b}{c}`, `√` against `\sqrt{}`,
`■(…@…)` against `\begin{bmatrix}…\\…\end{bmatrix}`, `α` against `\alpha`.

No answer in either notation wrote the other notation, an unknown command, a construct outside the subset, an
unbalanced bracket, `$$` or a `$` inside an equation, and nothing doable was refused. Every refusal refused with the
right reason (an equation number, a brace with cases, a colour inside an equation, a `$` inside an equation). The
money task (`spec3-e2`: two inline equations added to a paragraph holding `$12` and `$4,500`) landed for all six
model–candidate pairs, each writing `\$12` and `\$4,500` as the shared guide says, the answer hanji's serializer
gives. Every inline-to-display and display-to-inline move landed (three tasks × three models × two candidates).

### Every miss

- **Haiku 5.5 and Sonnet 4.6, B seed 3, `spec3-e4` (the equation of motion made inline), invalid on the first try
  and after the fix round (`edit_no_match`).** The file writes the accents as B's guide says, a letter and a
  combining character: `Mx` U+0308 `+Cx` U+0307 `+Kx=F(t)`. Both models copied them into `old` as the precomposed
  letters `ẍ` (U+1E8D) and `ẋ` (U+1E8B), so `old` did not occur in the file. The fix round's error said only that
  `old` did not occur; both answers came back with the same precomposed letters. Sonnet 5.5 copied the combining
  characters and landed. The miss is B's own: A writes `\ddot{x}`, and the same task landed for all three models
  under A. Word keeps the two apart (P3: `ẋ` U+1E8B stays a letter, `x` + U+0307 is an accent), so reading a
  precomposed letter as the accent would not be what Word does; telling the writer that `old` matches once its
  letters are decomposed (as hanji's error names invisible characters, §5.1) is open.
- **Sonnet 4.6, B seed 2, `sheet2-e2` (두 근의 합은 X, 곱은 Y이다, X minus the fraction b over a), not landed.** The
  answer wrote `$(-b)/a$`, a fraction whose numerator is −b; the task and the gold (`$-b/a$`, the same tree as A's
  `-\frac{b}{a}`) put the minus before the fraction. The value is the same; Word shows the two differently. It
  reads as B's precedence: under B the reader must know that `/` takes only `b`, and the answer bracketed the minus
  to be sure. All three models under A wrote `-\frac{b}{a}`.

Neither candidate's syntax risks occurred otherwise. Under B, every operand that a space would have cut was written
with the space or the parentheses it needs: `g=(4π^2 L)/T^2` was left alone, `s^2=1/(n-1) ∑_(i=1)^n (T_i-T̄)^2`
(the variance, `report1-e5`) and `1/n ∑…` (`report1-e1`) landed for every model, as did `((n(n+1))/2)^2` with its
growing parentheses (`sheet2-e1`). Under A, every answer closed its braces and environments; the cubes were
`\left(\frac{n(n+1)}{2}\right)^2` for all three models.

### Per model

| model | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|
| sonnet55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 1,730 | 1,037,907 | 8,309 |
| sonnet55 | B | 24 / 24 | 24 / 24 | 0 | 0 | 1,434 | 1,037,744 | 9,464 |
| haiku55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 1,912 | 1,042,905 | 17,441 |
| haiku55 | B | 23 / 24 | 23 / 24 | 1 | 0 | 1,577 | 1,391,279 | 26,303 |
| sonnet46 | A | 24 / 24 | 24 / 24 | 0 | 0 | 2,271 | 805,284 | 22,205 |
| sonnet46 | B | 22 / 24 | 22 / 24 | 1 | 0 | 1,800 | 1,074,691 | 41,252 |

Tokens include the fix round (Haiku 5.5 and Sonnet 4.6, B). Output tokens under B are 1.1–1.9× A's for every
model.

### Per task (first try; L landed, x missed, i invalid, r wrong refusal)

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| report1-q1 | L | L | L | L | L | L |
| report1-w | L | L | L | L | L | L |
| report1-e1 | L | L | L | L | L | L |
| report1-e2 | L | L | L | L | L | L |
| report1-e3 | L | L | L | L | L | L |
| report1-e4 | L | L | L | L | L | L |
| report1-e5 | L | L | L | L | L | L |
| report1-r | L | L | L | L | L | L |
| sheet2-q1 | L | L | L | L | L | L |
| sheet2-w | L | L | L | L | L | L |
| sheet2-e1 | L | L | L | L | L | L |
| sheet2-e2 | L | L | L | L | L | x |
| sheet2-e3 | L | L | L | L | L | L |
| sheet2-e4 | L | L | L | L | L | L |
| sheet2-e5 | L | L | L | L | L | L |
| sheet2-r | L | L | L | L | L | L |
| spec3-q1 | L | L | L | L | L | L |
| spec3-w | L | L | L | L | L | L |
| spec3-e1 | L | L | L | L | L | L |
| spec3-e2 | L | L | L | L | L | L |
| spec3-e3 | L | L | L | L | L | L |
| spec3-e4 | L | L | L | i | L | i |
| spec3-r1 | L | L | L | L | L | L |
| spec3-r2 | L | L | L | L | L | L |

### Limits

- The round is near the ceiling, as rounds 7 and 11–14 were: 141 of 144 first answers landed. It separates the
  candidates on size and on the kind of miss, not on a rate.
- The guides list every construct with its form, so equations were looked up as much as recalled; the briefs
  describe each new equation in words. A brief written in one notation, or equations outside the subset that a
  person asks for by name, are not measured beyond the four refusals.
- The equations are the scorer's model of each notation (`mathtree.py`), compared as trees. B's grammar follows
  what Word built up in P3 (54 equations); A's follows LaTeX, and **what Word itself makes of LaTeX is unprobed**
  ([CANDIDATES.md](CANDIDATES.md), P4). hanji's engine, Word and the OMML writer are not exercised.
- Most edits change one equation or one line; the writes from nothing are three per candidate per model (a ratio
  with roots, a numbered question, a matrix).
- One run per prompt.

### Decision: A, LaTeX

The owner chose A on 2026-12-05: a Word equation is LaTeX inside `$…$` (or `<math>…</math>`), `$x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$`;
alone in its paragraph it is Word's display equation, inside text an inline one.

- **A landed every task on the first try**, 72 of 72, with no invalid answer.
- **B's misses were its own**: combining accents copied back precomposed (twice, not mended by the fix round) and a
  fraction over the wrong numerator.
- **B's answers were 18.6% shorter**, but A is the notation the models write by habit.
