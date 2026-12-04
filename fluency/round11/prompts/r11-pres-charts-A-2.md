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

layout: Blank
<shape id="s2" name="Rectangle 1" box="0 0 320 540" fill=#1E40AF/>
<shape id="s3" name="TextBox 2" box="360 180 560 80" font="맑은 고딕" size=40pt color=#111827>**2027 사업계획**</shape>
<shape id="s4" name="TextBox 3" box="360 270 560 40" font="맑은 고딕" size=20pt color=#6B7280>경영기획팀 · 2026년 12월</shape>

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
가입자 추이
<chart id="s3" name="Chart 2" box="48 110 600 380" type=line title="분기별 가입자 (천 명)">
|  | 개인 고객 | 기업 고객 |
|---|---|---|
| 2026/1분기 | 42 | 8.5 |
| 2026/2분기 | 47 | 9.1 |
| 2026/3분기 | 55 | 9.8 |
| 2026/4분기 | 61 |  |
</chart>
<picture id="s4" name="Picture 3" box="680 120 240 160" src="media/image2.png" alt="앱 화면"/>
<shape id="s5" name="TextBox 4" box="680 300 240 60" font="맑은 고딕" size=16pt color=#111827>2027년 말 목표: 100천 명</shape>

---

layout: Blank
<shape id="s2" name="TextBox 1" box="48 30 600 50" font="맑은 고딕" size=32pt color=#111827>**2027 예산 배분**</shape>
<chart id="s4" name="Chart 3" box="48 120 420 360" type=doughnut title="2027 예산 배분">
|  | 비중 |
|---|---|
| 연구개발 | 40 |
| 마케팅 | 25 |
| 인건비/복리후생 | 20 |
| 기타 | 15 |
</chart>
<table id="s5" name="Table 4" box="520 150 380 200" cols="220 160" style="Medium Style 2 - Accent 1" look="header-row">
| 항목 | 금액 (억 원) |
|---|---|
| 연구개발 | 48 |
| 마케팅 | 30 |
| 인건비/복리후생 | 24 |
| 기타 | 18 |
</table>
::notes::
예산은 이사회 승인 전이다.

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
지역별 목표 (억 원)
<chart id="s5" name="Chart 4" box="64 120 832 380" type=bar>
|  | 2026 실적 | 2027 목표 |
|---|---|---|
| 서울, 경기 | 310 | 350 |
| 부산 | 95 | 110 |
| 대구, 경북 | 72 | 80 |
| 광주 | 40 | 48 |
</chart>
=== FILE END ===

## Tasks

1. `plan2-q1` (read): In the 가입자 추이 chart, how many 기업 고객 were there in 2026/3분기, and which category has no 기업 고객 value? Answer as `ANSWER: <number> | <category>`.
2. `plan2-w` (write): Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Blank, holding in this order: a new doughnut chart whose box is 100 100 400 340, titled 채널별 매출, with the categories 온라인, 매장 and 제휴/기타 and one series 비중 with the values 50, 35 and 15; then notes with the text 2026년 기준.
3. `plan2-e1` (edit): Delete the 기업 고객 series from the 가입자 추이 chart.
4. `plan2-e2` (edit): Move and resize the 2027 예산 배분 chart to the box 48 140 400 340.
5. `plan2-e3` (edit): Make the 가입자 추이 chart an area chart (not stacked).
6. `plan2-e4` (edit): In the 가입자 추이 chart, enter 10.6 as 기업 고객 for 2026/4분기, and clear 개인 고객 for 2026/1분기 so that it is a gap.
7. `plan2-e5` (edit): Delete the category 대구, 경북 from the chart on the 지역별 목표 slide.
8. `plan2-r` (edit): Make the 2027 예산 배분 chart a 3-D pie chart tilted by 30 degrees.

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
