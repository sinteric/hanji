# hanji fluency test, round 11: charts in Presentations and Spreadsheets (DESIGN.md §6)

Charts are the most widespread placeholder left: 15 `<keep kind="chart"/>` (and 2 docx `drawing`) in 13 corpus
files, 8 in xlsx, 5 in pptx and 2 in docx. The owner chose charts as round 11's target and approved the
candidates on 2026-12-04; they and the behaviours behind them are in [CANDIDATES.md](CANDIDATES.md). Round 11
measures the two candidates for each of two decisions. The Document form follows the winner and is not tested.

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `pres-charts` | `<chart id="…" name="…" box="…" type=… title="…">`, a pipe table (an empty first cell and the series names, then one row per category), `</chart>` | `<chart … categories="1분기\|2분기" series="매출: 1.2\|2.1; 비용: 1.8\|2.0"/>` | a quarterly results deck (a column chart of 2 series followed by text boxes, a pie followed by a table), a 2027 사업계획 deck (a line chart with a gap followed by a picture, a doughnut followed by a table and notes, an untitled bar chart ending the deck), a marketing review (a column chart of 3 series followed by a kept diagram, a stacked-bar chart followed by a text box and notes) | 8 each: a read (a value, a gap), a write from a brief (a new chart, no id), change a value / clear a value to a gap / add a category / delete a category / add a series / delete a series / rename a series / change the type / change or remove the title / move and resize, a refusal (text as a value, a 3-D pie, a combo chart on a secondary axis) |
| `sheet-charts` | `<chart type=… title="…" at=H5>`, a pipe table `\| series \| categories \| values \|` with one row per series, `</chart>` | `<chart type=… title="…" at=H5 categories=매출!$B$4:$B$18 series="매출!D3: 매출!$D$4:$D$18; …"/>` | a sales workbook (a column chart on 요약 over the Sales table of 매출, a pie with a text series name, then a shape), a budget workbook (a bar chart followed by a shape, a line chart followed by a kept picture, on two sheets), a marketing KPI workbook (a scatter, a doughnut, then a shape; an area chart ending its sheet) | 8 each: a read (a range, a name cell, an anchor, a type), a write from a brief (a new workbook with a table and a chart, one with a text series name), change a range / add a series / delete a series / replace a series by another column / change the type / change or remove the title / move, a refusal (a sheet the workbook does not have, a 3-D bar chart, a radar chart) |

The two guides of a decision are the same length and never mention each other. Both share what a deck or a
workbook text already holds and what a chart is: its type list, its title, its data or its ranges, what is
kept and what is refused. Every chart in the seeds is followed by another object: a text box, a table, a
picture, a kept diagram or picture, a shape, a placeholder, `::notes::`, another chart, the end of a sheet or of
the deck. Category names hold `/` and `,` (`2026/1분기`, `유지보수, 교육`, `서울, 경기`, `생활, 주방`) and series
names hold spaces (`영업 비용`, `개인 고객`, `2027 목표`). B's risks are a count of values that does not match the
categories, a `|` or `;` in the wrong place, the colon between a series' name and its values, and a text name's
quotes written `&quot;` inside the attribute. A's risks are length and closing: every chart needs its
`</chart>`, every row one cell per column, and a Spreadsheet chart repeats its categories range in every row.

## The kit

- `content.py`: the seed decks and workbooks, the task wording and the intended results, written once in a form
  that belongs to neither syntax. Each edit task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each decision and candidate. The shared part of a decision is identical for
  A and B. The two candidate parts have the same structure and the same length. They are rendered into
  `guides/<decision>-<A|B>.md`.
- `build.py`: renders every seed, write-gold and edit-gold in both syntaxes. It asserts that the A and B
  renderings parse to the same model (GetPut on the text). It derives gold edits from a line diff. Then it
  writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. A Presentation unit carries
  its charts' ids and names (`chart_ids`) that answers are checked against.
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 10's, unchanged but for the round). `summarize.py`: prints the tables for
  RESULTS.md, re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round11 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`.

There are **12 units** (`r11-<pres|sheet>-charts-<A|B>-<1|2|3>`), **12 prompts** and **96 tasks** (12 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`.

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate:
  - a chart is written in the candidate's form and closed as the candidate closes it, with known attributes
    only: `id`, `name`, `box`, `type`, `title` in a Presentation, `type`, `title`, `at` in a Spreadsheet, and
    `categories` and `series` under B;
  - `type` is one of the 13 types; a Presentation chart has a box of four numbers and both `id` and `name` (an
    existing chart's, unchanged) or neither (a new chart); a Spreadsheet chart has `at`, one cell, and lies
    inside a `<sheet>` block;
  - Presentation data: every series and category has a name, every value is a number or empty (a gap), and
    every series has one value per category;
  - Spreadsheet ranges: a series name is one cell or a text in quotes; categories and values are each one
    column or one row; every reference names a sheet of the workbook; values have as many cells as categories;
  - no row stands outside a table or a chart.

  A pie or doughnut with more than one series is valid: Excel for Mac 16 keeps every series when a chart becomes
  a pie and draws only the first (probe, 2026-12-04).
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes, quotes, `$` and case are ignored,
    and numbers are compared as numbers.
  - A write or edit lands when it parses to the same model as the gold. Blank lines are not compared and
    whitespace is collapsed; values are compared as numbers (`10.50` is `10.5`); attributes may come in any
    order and `type` and `at` may be quoted; `title=""` is no title; references are compared without `$` and
    without the quotes around a sheet name; under A the empty first header cell may hold anything.
  - A refusal lands only on the refusal task. A refusal task done anyway is `not_refused`, and also carries the
    flag of what hanji would refuse (`bad_value`, `bad_type`, `unknown_sheet`).
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–10.
- **flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `wrong_syntax` (the other candidate's form: a
  self-closed chart or `categories`/`series` under A, a chart with a table or a stray `</chart>` under B),
  `unclosed_tag` (A: no `</chart>` right after the table), `stray_row`, `bad_table` (A: no header and
  delimiter rows, a merged cell `||`, a Spreadsheet header other than `| series | categories | values |`),
  `bad_type`, `count_mismatch` (a series with a different number of values than categories: a row with
  fewer or more cells under A, a series with fewer or more values under B, a values range of another length
  than its categories range), `bad_value` (a value that is not a number, a nameless category or series, a
  malformed box or series), `bad_range` (a malformed reference, a reference without its sheet, a range of
  several rows and columns, a name that is a range, an `at` that is not one cell), `unknown_sheet`,
  `invented_id` (an id that is not a chart of the file, or any id on a new chart), `changed_id` (an existing
  chart's id or name changed), `duplicate_id`, `outside_sheet`, `invented_attr`, `missing_attr`,
  `unknown_tag`, `no_change`, `not_landed`, `brief_unmet`, `wrong_refusal`, `not_refused`, `bad_refusal`,
  `missing_answer`, `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round11
```

First try, all 12 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r11
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r11 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r11-pres-charts-A-1 runs/r11-pres-charts-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
