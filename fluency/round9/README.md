# hanji fluency test, round 9: tables in Presentations (DESIGN.md §6)

Every pptx table is a `<keep/>` today: 15 tables in 10 of the 27 corpus decks, the most widespread Presentation
placeholder. The owner approved giving them a syntax, and the candidates and the behaviours behind them are in
[CANDIDATES.md](CANDIDATES.md). The probes in PowerPoint for Mac 16 settled those behaviours. Round 9 measures the
two candidates; they tied, the owner chose A, and the results are in [RESULTS.md](RESULTS.md).

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `tables` | `<table id="…" name="…" box="…" cols="…" style="…" look="…">`, the pipe rows, `</table>` | `<table … />`, the pipe rows, ending at the first line that is not a row | a quarterly sales deck (a table followed by a picture, a merged total row, a table followed by `::notes::`), a project plan (Medium Style 4 with cells merged across and down and filled, a table followed by a text box, two tables in a row ending a slide), a pitch deck (text formatting on the tag, a coloured run, filled cells, a table followed by a placeholder) | 8 each: a read, a write from a brief (a new table, no id), add a row / add a column / delete a column / merge / restyle / widen / fill a row / move or delete a whole table / bold / resize text / a cell border, a refusal (rotation and a diagonal border, a picture in a cell, text direction) |

The two candidate guides are the same length and never mention each other. Every seed puts some other line
right after a table: a picture, a text box, a placeholder, `::notes::`, another table and the end of a slide.
That is B's risk: B has no closing line, so a row written after the next object is a row outside any table,
and moving or deleting a table means taking all of its rows along.

## The kit

- `content.py`: the seed decks, the task wording and the intended results, written once in a form that belongs
  to neither syntax. Each edit task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each candidate. The shared part is identical for A and B. The two
  candidate parts have the same structure and the same length. They are rendered into `guides/*.md`.
- `build.py`: renders every seed, write-gold and edit-gold in both syntaxes. It asserts that the A and B
  renderings parse to the same model (GetPut on the text). It derives gold edits from a line diff. Then it
  writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`.
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 8's, unchanged but for the round). `summarize.py`: prints the tables for
  RESULTS.md, re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round9 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`.

There are **6 units** (`r9-tables-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`.

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate: a table
  is closed as the candidate closes it, its tag holds known attributes only (`box`, `cols`, `style` always; `id`
  and `name` together, and only a table of the file), `style` is a table style, `look` holds the style options,
  `cols` has one width per column and adds up to the box's width, every row has one cell per column, a cell's
  `{…}` holds `fill`, `border…` and `valign` with well-formed values, and no row stands outside a table.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace is collapsed and a `pt` after a number is
    ignored.
  - A write or edit lands when it parses to the same model as the gold. Whitespace in a cell is collapsed, a
    cell's `{…}` keys are compared in any order, a row's `{…}` counts as written on each of its cells, and
    `look` is compared as a set.
  - A refusal lands only on the refusal task.
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–8.
- **flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `wrong_syntax` (the other candidate's way of
  closing a table), `unclosed_tag`, `stray_row`, `bad_table`, `bad_cols`, `bad_value`, `invented_attr`,
  `missing_attr`, `invented_id`, `duplicate_id`, `unknown_style`, `unknown_tag`, `no_change`, `not_landed`,
  `brief_unmet`, `wrong_refusal`, `not_refused`, `missing_answer`, `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round9
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r9
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r9 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r9-tables-A-1 runs/r9-tables-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
