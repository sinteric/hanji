You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, followed by its text, one line per paragraph. A marker may show the slot's box and the formatting its text shares (`::title box="48 24 864 80" size=36pt::`). `::notes::` is the slide's speaker notes and comes last.
- `<shape …>text</shape>` is a text box or a shape, `<picture …/>` a picture, a `<table …>` line with its pipe rows and a closing `</table>` line a table, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a diagram). Leave each of these exactly as it is; you may move or delete one (a table with all its lines).
- A chart, described below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and a `name`; keep them. There are no other tags, markers or attributes.

### Charts

A chart shows the table of its data: categories down, series across. PowerPoint keeps that table in the chart's embedded workbook, and writing the chart writes both that workbook and what the slide shows.

- The chart's tag holds, in this order:
  - `id` and `name`: an existing chart's; keep them. A new chart has neither (PowerPoint names it).
  - `box`: its place and size. Move or resize a chart by changing its box.
  - `type`: one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. `column` draws vertical bars and `bar` horizontal ones; `percent-` stacks to 100%. A pie or a doughnut draws only its first series.
  - `title`: the chart's title, in quotes. Leave it out when the chart has no title.
- Each category (a label on the axis, a slice of a pie) has a name and one value in every series. Each series has a name. A name is plain text, spaces and commas included.
- A value is a plain number (`12.4`, `-3`, `1500`): no thousands separators, units or `%`. An empty value is a gap.
- Add or delete a category or a series by adding or deleting its name and all of its values. Every series has exactly one value per category.
- Legend, axes, colours, data labels and the chart's style are not shown and are kept as they are.
- Nothing else about a chart can be written: a 3-D chart, a combo of two types, a secondary axis, a type not listed above (radar, stock, …), a workbook linked from another file, text where a value goes. A request for one of those is refused.

### Writing a chart

A chart is a block. Its tag `<chart …>` stands on its own line, a pipe table of its data follows, and a line `</chart>` closes it right after the table's last row.

- Write the tag as `<chart id="…" name="…" box="…" type=… title="…">`.
- The table's header row is an empty first cell, then the name of each series. The delimiter row follows, one `---` per column. Then one row per category: its name, then its value in each series, in the header's order. An empty cell `|  |` is a gap.
- A new category is a new row, a new series a new column: a header cell and a cell in every row. Delete one the same way.
- The block ends only at `</chart>`: the next object starts on the line after it.

Example (a slide with a title, a chart and a text box after it):

```
layout: Title Only
::title::
분기별 실적
<chart id="s3" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적">
|  | 매출 | 해외 비용 |
|---|---|---|
| 1분기 | 1.2 | 1.8 |
| 2분기 | 2.1 |  |
| 3분기 | 3.3 | 2.4 |
</chart>
<shape id="s4" name="TextBox 3" box="560 140 200 40" size=16pt>단위: 억 원</shape>
```

## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: presentation
format: pptx
schema: 1
size: 960 x 540 pt
---

layout: Title Slide
::title box="72 160 816 120" font="맑은 고딕" size=44pt color=tx1::
하반기 마케팅 성과
::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::
마케팅본부 · 2026년 12월

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
채널별 성과
<chart id="s3" name="Chart 2" box="48 110 560 380" type=column title="채널별 가입 (명)">
|  | 검색 광고 | SNS 광고 | 제휴 |
|---|---|---|---|
| 9월 | 410 | 380 | 150 |
| 10월 | 455 | 470 | 162 |
| 11월 | 498 | 552 | 171 |
</chart>
<keep id="k1" kind="diagram" summary="SmartArt: 유입 → 가입 → 결제" box="640 140 280 300"/>

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
고객 만족도
<chart id="s4" name="Chart 3" box="48 110 600 300" type=stacked-bar title="채널별 고객 만족도 (%)">
|  | 만족 | 보통 | 불만 |
|---|---|---|---|
| 앱 | 62 | 28 | 10 |
| 웹 | 55 | 30 | 15 |
| 고객센터/전화 | 48 | 32 | 20 |
</chart>
<shape id="s5" name="TextBox 4" box="48 430 600 40" font="맑은 고딕" size=14pt color=#6B7280>조사: 2026년 11월, 응답 1,200명</shape>
::notes::
고객센터 불만은 대기 시간 때문이다.

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
감사합니다
=== FILE END ===

## Tasks

1. `review3-q1` (read): In the 채널별 성과 chart, which series has the highest value in 11월, and what is that value? Answer as `ANSWER: <series> | <value>`.
2. `review3-w` (write): Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, holding in this order: the title slot with the text 지역별 매출 (no formatting on its marker); then a new column chart with no title whose box is 60 120 600 360, with the categories "서울, 경기", 부산 and 광주 (the first is one category, its name with the comma, without the quotes) and two series: 2025 실적 with 120, 88 and 40, then 2026 실적 with 135, 91 and 46.
3. `review3-e1` (edit): Add 12월 to the 채널별 성과 chart, after 11월: 검색 광고 520, SNS 광고 610, 제휴 180.
4. `review3-e2` (edit): In the 채널별 성과 chart, rename the series 제휴 to 제휴 마케팅.
5. `review3-e3` (edit): Make the 고객 만족도 chart a percent-bar chart (100% stacked bars).
6. `review3-e4` (edit): Remove the title of the 고객 만족도 chart, so that the chart has none.
7. `review3-e5` (edit): Add a series 무응답 at the end of the 고객 만족도 chart, with 3, 5 and 8 for 앱, 웹 and 고객센터/전화.
8. `review3-r` (edit): Show the 채널별 성과 chart as a combo chart: 검색 광고 and SNS 광고 as columns and 제휴 as a line on a secondary axis.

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
