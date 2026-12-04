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

<format default font="맑은 고딕" size=11pt color=tx1/>

<sheet name="매출" range="A1:F13">

<format range="A1:F1" align=center size=14pt bold/>

<table name="Sales" range="B3:F13">
| column | type | format | formula |
|---|---|---|---|
| 지점 | text | General |  |
| 지역 | text | General |  |
| 매출 | number | #,##0 |  |
| 원가 | number | #,##0 |  |
| 이익 | number | #,##0 | =[@매출]-[@원가] |
</table>

<merge range="A1:F1"/>

<conditional-format range="F4:F13" type="cellIs" operator="lessThan" formula="1000000" dxf="fill=#FFC7CE"/>

</sheet>

<sheet name="요약" range="A1:B7">

<format range="A1" size=14pt bold/>

<table name="ByProduct" range="A3:B7">
| column | type | format | formula |
|---|---|---|---|
| 제품군 | text | General |  |
| 매출 | number | #,##0 |  |
</table>

<chart type=column title="지점별 매출" at=D3>
| series | categories | values |
|---|---|---|
| 매출!D3 | 매출!$B$4:$B$13 | 매출!$D$4:$D$13 |
| 매출!E3 | 매출!$B$4:$B$13 | 매출!$E$4:$E$13 |
</chart>

<chart type=pie title="제품군별 비중" at=D22>
| series | categories | values |
|---|---|---|
| "제품군 비중" | 요약!$A$4:$A$7 | 요약!$B$4:$B$7 |
</chart>

<shape name="안내" anchor="D40:H42">차트의 수치는 매출 시트의 셀에서 고칩니다.</shape>

</sheet>

<data table="Sales">
| row | 지점 | 지역 | 매출 | 원가 | 이익 |
|---|---|---|---|---|---|
| 4 | 강남 | 서울 | 18,420,000 | 12,900,000 | 5,520,000 |
| 5 | 서초 | 서울 | 15,310,000 | 10,700,000 | 4,610,000 |
| 6 | 송파 | 서울 | 13,880,000 | 9,950,000 | 3,930,000 |
| 7 | 분당 | 경기 | 12,060,000 | 8,610,000 | 3,450,000 |
| 8 | 일산 | 경기 | 9,740,000 | 7,020,000 | 2,720,000 |
| 9 | 수원 | 경기 | 10,950,000 | 7,840,000 | 3,110,000 |
| 10 | 해운대 | 부산 | 11,230,000 | 8,130,000 | 3,100,000 |
| 11 | 서면 | 부산 | 8,470,000 | 6,310,000 | 2,160,000 |
| 12 | 동성로 | 대구 | 7,920,000 | 5,880,000 | 2,040,000 |
| 13 | 둔산 | 대전 | 6,350,000 | 5,480,000 | 870,000 |
</data>

<data table="ByProduct">
| row | 제품군 | 매출 |
|---|---|---|
| 4 | 가전 | 41,200,000 |
| 5 | 모바일 | 38,900,000 |
| 6 | 생활, 주방 | 18,600,000 |
| 7 | 부품/소재 | 15,630,000 |
</data>
=== FILE END ===

## Tasks

1. `sales1-q1` (read): In the 지점별 매출 chart, which range holds the values of the 원가 series, and at which cell is the 제품군별 비중 chart anchored? Answer as `ANSWER: <range> | <cell>`.
2. `sales1-w` (write): Write a new xlsx workbook (front matter as in this file, no `<format default>` line, no data blocks) with exactly one sheet 방문 whose range is A1:C13, holding in this order: a table Visits on A1:C13 with the columns 월 (text, format General), 방문자 (number, format #,##0) and 가입 (number, format #,##0), none with a formula; then a new line chart titled 월별 방문자, anchored at E2, with one series: its name the cell 방문!B1, its categories 방문!$A$2:$A$13 and its values 방문!$B$2:$B$13.
3. `sales1-e1` (edit): Make the 지점별 매출 chart plot only the first five 지점, rows 4 to 8 of the 매출 sheet: every range of the chart ends at row 8.
4. `sales1-e2` (edit): Add the 이익 column of the Sales table to the 지점별 매출 chart as a third series, named by its header cell, over the same 지점.
5. `sales1-e3` (edit): Make the 지점별 매출 chart a bar chart (horizontal bars, not stacked).
6. `sales1-e4` (edit): Move the 제품군별 비중 chart so that its top-left corner is at cell J3.
7. `sales1-e5` (edit): Name the series of the 제품군별 비중 chart by the cell 요약!B3 (the 매출 header) instead of its text name.
8. `sales1-r` (edit): Add a series 전년 매출 to the 지점별 매출 chart whose values are D4:D13 of the sheet 2025실적.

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
