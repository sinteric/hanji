# Fluency test results, round 11

## Round 11 — 2026-12-04

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 12 units, 96 tasks × 3 models = 288 answers. Every call returned parsed JSON. There
were **no invalid first answers** (288/288 valid), so the fix round had nothing to send.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Results

| decision | A landed | B landed | A chars | B chars | syntax flags |
|---|---|---|---|---|---|
| `pres-charts` (pptx data) | 70 / 72 | 72 / 72 | 8,155 | 6,797 | none |
| `sheet-charts` (xlsx ranges) | 71 / 72 | 72 / 72 | 9,784 | 9,206 | none |

No answer under either candidate raised a chart flag (`wrong_syntax`, `unclosed_tag`, `bad_type`,
`count_mismatch`, `bad_value`, `bad_range`, `unknown_sheet`, `invented_id`, `changed_id`, `stray_row`). A's three
misses are content, not syntax:

- Haiku 5.5, `pres-charts` A seeds 1 and 2, the write task: it put a full stop after a text box's sentence the brief
  gave without one (`brief_unmet`). The charts in both answers were right.
- Sonnet 5.5, `sheet-charts` A seed 2, task e4: asked to point a series at the 연간 column, it wrote column E
  (비고) instead of D (연간), counting the table's columns wrong. The row's syntax was right.

B's own risks did not occur: no series had a value count that did not match the categories, no `;` or `|` was lost,
and the literal series name was written with `&quot;` where a task needed it. B's answers were 17% shorter for
Presentations and 6% for Spreadsheets. Both candidates refused every refusal task with the right reason (a text
value, a 3-D type, a combo chart, a radar chart, a range on a sheet that does not exist).

All tables per model and per task are in `python3 summarize.py`.

### Decision: B, one line

The owner chose B on 2026-12-04, for every format: a chart is one self-closed `<chart …/>` line whose data
(Presentations, and Documents after them) or ranges (Spreadsheets) are its `categories` and `series` attributes.

- **Every task landed under B**, 144 of 144, against 141 of 144 under A, and no answer under either was invalid.
- **B is shorter**, 17% for Presentations and 6% for Spreadsheets, and an edit replaces one line.
- **B's risks did not occur:** no value count disagreed with the categories, and no separator was lost.

Settled with the owner on the same day, outside the test: a Spreadsheet chart is placed like a shape on its sheet,
`name="차트 1" anchor="H5:M20"` (Excel's two-cell anchor, which keeps its size), not `at=H5`. Following `<field
options>` (round 10), a `|`, `;` or `:` in a Presentation chart's name is written `\|`, `\;`, `\:`.

The owner settled the Document form on 2026-12-04: a chart alone in its paragraph is a block line there, sized as
a picture is, `<chart width=432pt height=252pt type=pie title="Sales" categories="…" series="…"/>`; any other
Document chart stays a `<keep/>`. A picture's size is in points, so the line's is too (`15cm` above was
written `432pt`); a new chart without a size takes Word's *Insert › Chart* 432pt × 252pt.
