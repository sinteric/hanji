# Fluency test results, round 9

## Round 9 — 2026-12-04

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5 (`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`). Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file). Re-score with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

| model | decision | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|---|
| sonnet55 | tables | A | 24 / 24 | 24 / 24 | 0 | 0 | 4,037 | 1,031,561 | 10,073 |
| sonnet55 | tables | B | 24 / 24 | 24 / 24 | 0 | 0 | 4,188 | 1,031,523 | 10,128 |
| haiku55 | tables | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,753 | 1,036,559 | 16,823 |
| haiku55 | tables | B | 24 / 24 | 24 / 24 | 0 | 0 | 3,763 | 1,036,521 | 17,635 |
| sonnet46 | tables | A | 23 / 24 | 24 / 24 | 1 | 0 | 4,268 | 1,069,067 | 44,867 |
| sonnet46 | tables | B | 24 / 24 | 24 / 24 | 0 | 0 | 4,010 | 800,762 | 29,651 |

Per-task landed (first try, three seeds; L landed, x missed, r wrong refusal):

### tables

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| q1 | LLL | LLL | LLL | LLL | LLL | LLL |
| w | LLL | LLL | LLL | LLL | LLL | LLL |
| e1 | LLL | LLL | LLL | LLL | LLL | LLL |
| e2 | LLL | LLL | LLL | LLL | xLL | LLL |
| e3 | LLL | LLL | LLL | LLL | LLL | LLL |
| e4 | LLL | LLL | LLL | LLL | LLL | LLL |
| e5 | LLL | LLL | LLL | LLL | LLL | LLL |
| r | LLL | LLL | LLL | LLL | LLL | LLL |

6 units, 48 tasks × 3 models = 144 answers. One first answer was invalid (Sonnet 4.6, A, `sales1-e2`: its third
edit's `old`, `|---|---|---|`, also occurs inside the 4-column table's delimiter row); the fix round made it land.

### A kit fix, re-run

The first brief of `pitch3-w` ended "then notes with the text 끝." and five of six answers wrote the notes as `끝`
where the gold had `끝.`: the sentence's full stop and the text's could not be told apart. That is the brief, not
the syntax. The brief now asks for notes whose only text is "발표 끝" (without the quotes), and units
`r9-tables-A-3` and `r9-tables-B-3` were run again for all three models. The first answers are kept in
`runs-first-brief/`; every other task in them landed as in the re-run.

### Decision: A, `<table …>`, the rows, `</table>`

Both candidates landed every task but one, and that one was an edit span, not the table form: correctness does
not separate them. Size does not either: B's answers are 0.8% shorter over the three models (11,961 against
12,058 characters), and the models split (Sonnet 5.5 and Haiku 5.5 wrote less under A, Sonnet 4.6 under B). No
answer under B wrote a row outside its table, and no answer under A left a table unclosed, so neither risk showed.

The owner chose A on 2026-12-04, for what the test cannot measure:

- **One shape for a block of lines.** A Presentation's group is already `<group …>`, its objects, `</group>`; a
  table is the same kind of thing, a tag holding lines, and reads the same way.
- **An explicit end.** With `</table>` the parser knows where a table ends without looking at the next line, so a
  missing row and a row written after the next object get errors that name the table.
