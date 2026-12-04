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
2026년 3분기 실적 보고
::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::
재무팀 · 2026년 10월

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
분기별 실적
<chart id="s3" name="Chart 2" box="64 120 560 360" type=column title="분기별 매출과 비용">
|  | 매출 | 영업 비용 |
|---|---|---|
| 1분기 | 12.4 | 9.8 |
| 2분기 | 13.1 | 10.2 |
| 3분기 | 14.6 | 10.9 |
</chart>
<shape id="s4" name="TextBox 3" box="660 140 260 40" font="맑은 고딕" size=16pt color=#6B7280>단위: 억 원</shape>
<shape id="s5" name="TextBox 4" box="660 200 260 120" font="맑은 고딕" size=18pt color=tx1>3분기 매출 **14.6억**, 전년 대비 +12%</shape>
::notes::
4분기 수치는 11월 말에 확정한다.

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
매출 구성
<chart id="s4" name="Chart 3" box="64 120 400 360" type=pie title="3분기 매출 구성">
|  | 비중 |
|---|---|
| 구독 | 55 |
| 라이선스 | 30 |
| 유지보수, 교육 | 15 |
</chart>
<table id="s5" name="Table 4" box="520 160 380 160" cols="190 190" style="Medium Style 2 - Accent 1" look="header-row banded-rows">
| 부문 | 3분기 매출 |
|---|---|
| 구독 | 8.0억 |
| 라이선스 | 4.4억 |
| 유지보수, 교육 | 2.2억 |
</table>

---

layout: Title and Content
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
4분기 계획
::body box="48 120 864 380" font="맑은 고딕" size=24pt color=tx1::
- 신규 요금제 출시
- 해외 판매 확대
=== FILE END ===

## Tasks

1. `results1-q1` (read): What was 3분기's 매출 in the 분기별 실적 chart, and what share does 유지보수, 교육 have in the 매출 구성 chart? Answer as `ANSWER: <매출> | <share>`, the numbers as the charts hold them.
2. `results1-w` (write): Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, holding in this order: the title slot with the text 월별 방문자 (no formatting on its marker); a new line chart whose box is 80 120 640 360, titled 월별 방문자 수, with the categories 7월, 8월 and 9월 and one series 방문자 with the values 3200, 4100 and 3900; then notes with the text 출처: 웹 로그.
3. `results1-e1` (edit): In the 분기별 실적 chart, change 2분기's 영업 비용 to 10.5.
4. `results1-e2` (edit): Add 4분기 to the 분기별 실적 chart, after 3분기: 매출 15.2 and 영업 비용 11.3.
5. `results1-e3` (edit): Add a series 영업 이익 to the 분기별 실적 chart, after 영업 비용, with 2.6, 2.9 and 3.7 for 1분기, 2분기 and 3분기.
6. `results1-e4` (edit): Make the 매출 구성 chart a doughnut chart.
7. `results1-e5` (edit): Change the title of the 분기별 실적 chart to 분기별 매출과 영업 비용 (억 원).
8. `results1-r` (edit): Add 4분기 to the 분기별 실적 chart with 매출 written as the text 집계 중 and 영업 비용 11.3.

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
