# hanji fluency test, round 15: Word equations (DESIGN.md §6)

A Word equation (OMML `m:oMath` inline, `m:oMathPara` display) is a `<keep kind="math"/>` today: 2 docx keeps in the
corpus, the display equations of `loadAndSave.docx` (a sum of binomial terms) and `testWORD_2006ml.docx` (3/4). The
owner approved the candidates on 2026-12-05; they, the corpus facts and the Word probes behind them are in
[CANDIDATES.md](CANDIDATES.md). Round 15 measures the two candidates for one decision. The results are in
[RESULTS.md](RESULTS.md); the owner decides.

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `doc-math` | LaTeX inside `$…$`: `$x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$` | Word's linear format (UnicodeMath) inside `$…$`: `$x=(-b±√(b^2-4ac))/(2a)$` | a pendulum lab report (inline symbols, display equations for the period, g, the mean and the standard deviation with a bar accent, a table, money `$15`, `$3`), a math worksheet (the quadratic formula inline, a numbered list of equations, series sums, sin²θ + cos²θ, a limit, a pmatrix and a determinant inline, a `<keep kind="math"/>` piecewise function), an engineering spec (an equation of motion with dot accents, a bmatrix, a determinant, an integral, a root, money `$12`, `$4,500` in a sentence and a table) | 8 each: a read (an exponent, a limit, a denominator), a write (a new display equation: a ratio with roots, a matrix; or a numbered item with an equation), an edit of a term (a fraction, a matrix entry, an integral limit, the sum of squares into the sum of cubes in growing parentheses), an inline equation added mid-sentence (beside money in seed 3, which then needs `\$`), a delete, inline to display and display to inline, refusals (an equation number, a brace with cases, a colour, a `$` inside an equation) |

The two guides are the same length and never mention each other. They share what a docx text holds, how `$…$`
works (pandoc's rule, `\$` for money that could open an equation, `<math>…</math>`), that an equation alone in its
paragraph is a display equation, the list of what an equation can hold, and what is refused. Each guide then shows
its own notation for every construct, with one example on the same content (an inline equation in a sentence that
also holds money, a sum, a rotation matrix).

## The kit

- `content.py`: the seed documents, the task wording and the intended results, written once in a form that belongs
  to neither notation: an equation is a token `⟦key⟧`, and `EQ` holds each equation in both notations. Each write
  and edit task is a small function that changes a copy of the seed.
- `mathtree.py`: a parser for each notation's subset into one shared tree, and the normal form the scorer compares:
  braces and grouping parentheses vanish, spaces do not count, a function's or an operator's operand is compared
  as the run after it (so `\sum_{i=1}^{n}x_i` and `∑_(i=1)^n▒〖x_i〗` agree), `{x_i}^2` is `x_i^2`, math italic
  letters are letters, `−` is `-`, `\bar` and `\overline` are one bar. Word's own linearized output (P4) parses
  under B.
- `guides.py`: the syntax guide for each candidate, the shared part identical for A and B, rendered into
  `guides/doc-math-<A|B>.md`.
- `build.py`: asserts that every equation in `EQ` parses to the same tree in both notations, renders every seed and
  every gold in both, asserts that the A and B renderings mean the same (seed and every gold), derives gold edits
  from a line diff, and writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. Money is
  rendered `\$` exactly where hanji's serializer writes it (a `$` that could open an equation).
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 14's). `summarize.py`: prints the tables for RESULTS.md, re-scored from
  `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round15 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`. Besides every gold answer and the broken answers each flag must catch, it checks equal and
unequal trees across the notations (Word's linearized corpus equation among them), each refusal's flag, and each
guide's example: it parses under its candidate, means the same as the other guide's example, and does not parse
under the other.

There are **6 units** (`r15-doc-math-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`. Write
tasks are answered with edits too (a whole new file in `text` is also accepted).

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses: every `$…$` (found by pandoc's
  rule, as hanji's parser finds it) and `<math>…</math>` parses in the candidate's notation, every `<keep/>` is one
  of the file's, unchanged, and there is no `$$` and no unknown tag.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes, quotes, `$`, braces and case are
    ignored.
  - A write or edit lands when it parses to the same model as the gold: the same non-blank lines in the same order,
    each a sequence of text and equations, text with its whitespace collapsed and trimmed next to an equation,
    `\$` read as `$`, an equation compared by its normal tree (above).
  - A refusal lands only on a refusal task. A refusal task done anyway is `not_refused`, and also carries the
    flags and the error of what hanji would refuse; with an error, it goes to the fix round like an invalid
    answer.
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–14.
- **syntax flags (invalid answers):** `wrong_syntax` (the other notation: a `\command` under B, `√`, `∑`, `■`, `¦`,
  `▒`, `〖〗` or a combining accent under A), `unknown_command`, `outside_subset` (`\begin{cases}`, `\tag`,
  `\color`, `#(1)`, `█(…)`, `┤` …), `unbalanced`, `bad_math` (a script or fraction with no operand, a double
  script), `dollar_in_math`, `display_dollars`, `unclosed_tag`, `unknown_tag`, `changed_keep`, `bad_front_matter`.
- **content flags (valid answers that miss):** `brief_unmet` marks a write that missed, `not_landed` an edit or
  read that missed; the detail names the first difference from the gold, equations shown in a neutral form.
- **other flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `no_change`, `wrong_refusal`, `not_refused`,
  `bad_refusal`, `missing_answer`, `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round15
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r15
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r15 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r15-doc-math-A-1 runs/r15-doc-math-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
