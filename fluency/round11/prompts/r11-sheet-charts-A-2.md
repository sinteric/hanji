You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: an Excel (xlsx) workbook. It begins with a front matter block between two `---` lines; keep it as it is. The text is the workbook's structure; the cells' values are not part of it. Each sheet is a `<sheet name="…" range="A1:F13">` … `</sheet>` block, `range` its used range. Inside a sheet, one item after another with a blank line between them:

- `<format …/>` lines give cell formatting. `<merge …/>`, `<note …/>`, `<hyperlink …/>`, `<validation …/>` and `<conditional-format …/>` are one line each.
- A table is a `<table name="…" range="B3:F13">` block whose rows list its columns: column, type, format, formula. The columns fill the range left to right; its first row holds the column names (the headers) and the data rows follow.
- `<shape name="…" anchor="D40:H42">text</shape>` is a drawing shape, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a picture). Leave each of these exactly as it is; you may move or delete one.
- A chart, described below.

After the sheets, each `<data table="…">` block shows a table's cells as they are now, one row per sheet row, its row number first. It is for reading: cells are changed by range operations, never in this text. There are no other tags or attributes.

### Charts

A chart in a workbook plots cells of the workbook. It shows where its data is, not the values: when a cell changes, the chart follows.

- The chart's tag holds:
  - `type`: one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. `column` draws vertical bars and `bar` horizontal ones; `percent-` stacks to 100%. A pie or a doughnut draws only its first series. A scatter chart plots its values against its categories as numbers (the x values).
  - `title`: the chart's title, in quotes. Leave it out when the chart has no title.
  - `at`: the cell its top-left corner sits on (`H5`). Move a chart by changing `at`; its size is kept.
- Each series has a name, categories and values. The name is one cell (`매출!D3`, usually its column's header) or a text in double quotes (`"제품군 비중"`). The categories and the values are each a range of one column or one row, with the same number of cells: categories `매출!$B$4:$B$13`, values `매출!$D$4:$D$13`. All series of a chart share its categories.
- A reference names its sheet (`매출!$B$4:$B$13`; `'2026 매출'!$B$4` when the name has a space), and that sheet is one of the workbook's. The `$` signs are optional.
- A chart here has no id or name. A new chart is written in the sheet it is drawn on, where its line goes.
- Legend, axes, colours, data labels and the chart's style are not shown and are kept as they are.
- Nothing else about a chart can be written: a 3-D chart, a combo of two types, a secondary axis, a type not listed above (radar, stock, …), a range on a sheet the workbook does not have, values typed into the chart. A request for one of those is refused.

### Writing a chart

A chart is a block. Its tag `<chart …>` stands on its own line, a pipe table of its series follows, and a line `</chart>` closes it right after the table's last row.

- Write the tag as `<chart type=… title="…" at=…>`.
- The table's header row is `| series | categories | values |`, then the delimiter row `|---|---|---|`, then one row per series in order: its name, its categories range and its values range. Every row holds the same categories range.
- A new series is a new row; delete one by deleting its row.
- The block ends only at `</chart>`: the next item starts after it.

Example (a chart of two series, the second named by a text, then a shape):

```
<chart type=column title="지점별 매출" at=H5>
| series | categories | values |
|---|---|---|
| 매출!D3 | 매출!$B$4:$B$18 | 매출!$D$4:$D$18 |
| "목표" | 매출!$B$4:$B$18 | 매출!$G$4:$G$18 |
</chart>

<shape name="안내" anchor="H22:K24">수치는 매출 시트에서 고칩니다.</shape>
```

## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: spreadsheet
format: xlsx
schema: 1
---

<format default font="맑은 고딕" size=10pt color=tx1/>

<sheet name="예산" range="A1:E9">

<format range="A1:E1" size=14pt bold/>
<format range="A3:E3" fill=accent1+80% bold/>

<table name="Budget" range="A3:E9">
| column | type | format | formula |
|---|---|---|---|
| 부서 | text | General |  |
| 상반기 | number | #,##0 |  |
| 하반기 | number | #,##0 |  |
| 연간 | number | #,##0 | =[@상반기]+[@하반기] |
| 비고 | text | General |  |
</table>

<merge range="A1:E1"/>

<note range="E3" author="예산팀" text="비고는 증액 사유를 적습니다."/>

<chart type=bar title="부서별 예산" at=G3>
| series | categories | values |
|---|---|---|
| 예산!B3 | 예산!$A$4:$A$9 | 예산!$B$4:$B$9 |
| 예산!C3 | 예산!$A$4:$A$9 | 예산!$C$4:$C$9 |
</chart>

<shape name="단위" anchor="G20:I21">단위: 백만 원</shape>

</sheet>

<sheet name="집행" range="A1:D14">

<table name="Spend" range="A2:D14">
| column | type | format | formula |
|---|---|---|---|
| 월 | text | General |  |
| 예산 | number | #,##0 |  |
| 집행 | number | #,##0 |  |
| 집행률 | number | 0.0% | =[@집행]/[@예산] |
</table>

<conditional-format range="D3:D14" type="cellIs" operator="greaterThan" formula="1" dxf="fill=#FFC7CE"/>

<chart type=line title="월별 집행" at=F2>
| series | categories | values |
|---|---|---|
| 집행!B2 | 집행!$A$3:$A$14 | 집행!$B$3:$B$14 |
| 집행!C2 | 집행!$A$3:$A$14 | 집행!$C$3:$C$14 |
</chart>

<keep id="k1" kind="picture" summary="결재란"/>

</sheet>

<data table="Budget">
| row | 부서 | 상반기 | 하반기 | 연간 | 비고 |
|---|---|---|---|---|---|
| 4 | 경영지원 | 120 | 130 | 250 |  |
| 5 | 영업/마케팅 | 340 | 360 | 700 |  |
| 6 | 연구개발 | 410 | 450 | 860 | 증원 |
| 7 | 생산, 물류 | 280 | 300 | 580 |  |
| 8 | 품질 | 90 | 95 | 185 |  |
| 9 | 정보보안 | 60 | 70 | 130 |  |
</data>

<data table="Spend">
| row | 월 | 예산 | 집행 | 집행률 |
|---|---|---|---|---|
| 3 | 1월 | 220 | 198 | 90.0% |
| 4 | 2월 | 220 | 214 | 97.3% |
| 5 | 3월 | 230 | 236 | 102.6% |
| 6 | 4월 | 230 | 221 | 96.1% |
| 7 | 5월 | 230 | 219 | 95.2% |
| 8 | 6월 | 220 | 240 | 109.1% |
| 9 | 7월 | 220 | 205 | 93.2% |
| 10 | 8월 | 230 | 228 | 99.1% |
| 11 | 9월 | 230 | 231 | 100.4% |
| 12 | 10월 | 230 | 210 | 91.3% |
| 13 | 11월 | 220 |  |  |
| 14 | 12월 | 225 |  |  |
</data>
=== FILE END ===

## Tasks

1. `budget2-q1` (read): Which cell holds the name of the second series of the 월별 집행 chart, and which range holds that chart's categories? Answer as `ANSWER: <cell> | <range>`.
2. `budget2-w` (write): Write a new xlsx workbook (front matter as in this file, no `<format default>` line, no data blocks) with exactly one sheet 점유율 whose range is A1:B5, holding in this order: a table Share on A1:B5 with the columns 회사 (text, format General) and 점유율 (number, format 0.0%), neither with a formula; then a new pie chart titled 시장 점유율, anchored at D2, with one series whose name is the text 2026 점유율 (not a cell), its categories 점유율!$A$2:$A$5 and its values 점유율!$B$2:$B$5.
3. `budget2-e1` (edit): Delete the 하반기 series from the 부서별 예산 chart.
4. `budget2-e2` (edit): Change the title of the 월별 집행 chart to 2026년 월별 예산 집행.
5. `budget2-e3` (edit): Make the 월별 집행 chart an area chart (not stacked).
6. `budget2-e4` (edit): In the 부서별 예산 chart, make the 상반기 series plot the 연간 column instead: its name the 연간 header cell and its values the 연간 cells.
7. `budget2-e5` (edit): Add the 집행률 column of the Spend table to the 월별 집행 chart as a third series, named by its header cell, over the same months.
8. `budget2-r` (edit): Make the 부서별 예산 chart a 3-D clustered bar chart.

## Rules

- Read tasks: answer in the form the task asks for, starting with `ANSWER:`.
- Write tasks: answer with `text`: the complete new file, including its front matter.
- Edit tasks: answer with exact text edits. Each edit is `{"old": "...", "new": "..."}`: `old` is copied exactly from the file (same spaces and characters) and occurs exactly once in it, and `new` replaces it. Edits apply in order. Change only what the task asks for; every other line must stay exactly as it is.
- If a task cannot be done in this file format, do not edit: answer `REFUSE: <one sentence why>` and `"edits": []`. Refuse only when the task cannot be done as asked.

## Answer format

Reply with one JSON object and nothing else:

```
{"answers": [
  {"task_id": "…", "text": "ANSWER: …"},
  {"task_id": "…", "text": "<the complete new file>"},
  {"task_id": "…", "edits": [{"old": "…", "new": "…"}]},
  {"task_id": "…", "text": "REFUSE: …", "edits": []}
]}
```

One entry per task, in the order of the tasks.
