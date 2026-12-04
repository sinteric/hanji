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

<sheet name="채널" range="A1:D9">

<format range="A1:D1" size=14pt bold/>

<table name="Channels" range="A3:D9">
| column | type | format | formula |
|---|---|---|---|
| 채널 | text | General |  |
| 광고비 | number | #,##0 |  |
| 전환 | number | #,##0 |  |
| CPA | number | #,##0.0 | =[@광고비]/[@전환] |
</table>

<merge range="A1:D1"/>

<chart type=scatter title="광고비 대비 전환" at=F3>
| series | categories | values |
|---|---|---|
| 채널!C3 | 채널!$B$4:$B$9 | 채널!$C$4:$C$9 |
</chart>

<chart type=doughnut title="채널별 광고비" at=F20>
| series | categories | values |
|---|---|---|
| 채널!B3 | 채널!$A$4:$A$9 | 채널!$B$4:$B$9 |
</chart>

<shape name="메모" anchor="F37:J39">CPA가 가장 낮은 채널은 이메일이다.</shape>

</sheet>

<sheet name="월별" range="A1:C13">

<table name="Monthly" range="A1:C13">
| column | type | format | formula |
|---|---|---|---|
| 월 | text | General |  |
| 방문자 | number | #,##0 |  |
| 가입자 | number | #,##0 |  |
</table>

<chart type=area title="월별 방문자" at=E2>
| series | categories | values |
|---|---|---|
| 월별!B1 | 월별!$A$2:$A$13 | 월별!$B$2:$B$13 |
</chart>

</sheet>

<data table="Channels">
| row | 채널 | 광고비 | 전환 | CPA |
|---|---|---|---|---|
| 4 | 검색 광고 | 4,200 | 610 | 6.9 |
| 5 | SNS 광고 | 3,800 | 702 | 5.4 |
| 6 | 디스플레이 | 2,100 | 180 | 11.7 |
| 7 | 동영상 | 2,900 | 245 | 11.8 |
| 8 | 제휴/리워드 | 1,500 | 330 | 4.5 |
| 9 | 이메일 | 400 | 152 | 2.6 |
</data>

<data table="Monthly">
| row | 월 | 방문자 | 가입자 |
|---|---|---|---|
| 2 | 1월 | 52,000 | 1,820 |
| 3 | 2월 | 48,500 | 1,710 |
| 4 | 3월 | 55,200 | 1,990 |
| 5 | 4월 | 57,100 | 2,050 |
| 6 | 5월 | 60,300 | 2,210 |
| 7 | 6월 | 58,800 | 2,140 |
| 8 | 7월 | 61,900 | 2,300 |
| 9 | 8월 | 64,500 | 2,410 |
| 10 | 9월 | 63,000 | 2,380 |
| 11 | 10월 | 66,800 | 2,520 |
| 12 | 11월 | 70,100 | 2,690 |
| 13 | 12월 | 72,400 | 2,800 |
</data>
=== FILE END ===

## Tasks

1. `kpi3-q1` (read): What type is the chart anchored at F20, and which range holds the x values (the categories) of the 광고비 대비 전환 chart? Answer as `ANSWER: <type> | <range>`.
2. `kpi3-w` (write): Write a new xlsx workbook (front matter as in this file, no `<format default>` line, no data blocks) with exactly one sheet 설문 whose range is A1:C6, holding in this order: a table Survey on A1:C6 with the columns 항목 (text, format General), 만족 (number, format General) and 불만 (number, format General), none with a formula; then a new percent-column chart titled 항목별 만족도, anchored at E1, with two series, 만족 then 불만, each named by its header cell (설문!B1, 설문!C1), with the categories 설문!$A$2:$A$6 and as values its column's cells in rows 2 to 6.
3. `kpi3-e1` (edit): Move the 월별 방문자 chart so that its top-left corner is at cell E16.
4. `kpi3-e2` (edit): Change the title of the 광고비 대비 전환 chart to 광고비와 전환 (2026년 11월).
5. `kpi3-e3` (edit): Add the 가입자 column of the Monthly table to the 월별 방문자 chart as a second series, named by its header cell, over the same months.
6. `kpi3-e4` (edit): Make the 채널별 광고비 chart plot 전환 instead of 광고비 (its series named by the 전환 header cell, its values the 전환 cells), and title it 채널별 전환.
7. `kpi3-e5` (edit): Remove the title of the 월별 방문자 chart, so that the chart has none.
8. `kpi3-r` (edit): Make the 월별 방문자 chart a radar chart.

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
