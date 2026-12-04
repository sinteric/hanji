You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, followed by its text, one line per paragraph. A marker may show the slot's box and the formatting its text shares (`::title box="36 22 648 90" size=44pt::`). `::notes::` is the slide's speaker notes and comes last.
- `<shape …>text</shape>` is a text box, `<picture …/>` a picture, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a chart, a diagram). Leave each of these lines exactly as it is; you may move or delete one.
- A table, described below.

A box is `x y width height` in points from the slide's top-left corner. Text formatting is `font`, `size` (`18pt`) and `color` (`#RRGGBB` or a theme colour such as `tx1`, `accent1`, `accent1+40%` lighter, `accent1-25%` darker). `**bold**` marks bold text and `[text]{color=#C00000}` formats a stretch of text. There are no other tags, markers or attributes.

### Tables

A table is a pipe table: a header row, a delimiter row with one `---` per column, then one line per row, each row with one cell per column. An empty cell is `|  |`. In a cell, `<p/>` starts another paragraph.

- Merged cells: a cell that is only `^^` is merged into the cell above it. `||` (no space between the pipes) means the cell on the left spans this column too; `|||` spans three. The text of a merged area is in its top-left cell.
- A cell's own formatting is `{…}` at the very start of the cell: `fill` (a colour), `border` or `border-top`, `border-right`, `border-bottom`, `border-left` (`"2pt solid #C00000"`; solid, dashed, dotted or double; or `none`), and `valign` (top, middle, bottom). `{…}` after a row's last `|` applies to every cell of that row.
- The table's tag holds its values, in this order:
  - `id` and `name`: an existing table's; keep them. A new table has neither (PowerPoint names it).
  - `box`: its place and size.
  - `cols`: the width of each column in points, left to right. The widths add up to the box's width: when you add, remove or resize a column, write every width and change the box's width to their sum.
  - `style`: its table style by name, such as `Medium Style 2 - Accent 1`, `Medium Style 4`, `Light Style 1 - Accent 1`, `No Style, Table Grid`. The style gives the header and banded fills and the borders.
  - `look`: the style options that are on, from `header-row`, `total-row`, `banded-rows`, `first-column`, `last-column`, `banded-columns`, separated by spaces. Leave `look` out when none is on.
  - `font`, `size`, `color`: the formatting all of its text shares.
- Rows take the height their text needs. To add or delete a row, add or delete its line and leave the box's height as it is; PowerPoint sets it.
- Nothing else about a table can be written: rotation, diagonal borders, text direction, a picture in a cell. A request for one of those is refused.

### Writing a table

A table is a block. Its tag `<table …>` stands on its own line, the rows follow it, and a line `</table>` closes it right after the last row.

- Write the tag as `<table id="…" name="…" box="…" cols="…" style="…" look="…">` with the formatting after `look`.
- The block ends only at `</table>`: the next object starts on the line after it.
- Move a table by moving the whole block, from its tag to `</table>`; delete it by deleting all those lines; add one by writing a new block where it goes in the slide's order.

Example (a slide with a title, a table and a picture after it):

```
layout: Title Only
::title::
분기별 매출
<table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt>
| 분기 | 매출 | 증감 |
|---|---|---|
| 1분기 | 1,120 | +3% |
| {fill=#FFF2CC} 합계 || +8% |
</table>
<picture id="s4" name="Picture 3" box="576 396 72 36" src="media/image1.png"/>
```

The table is written exactly as shown.             
## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: presentation
format: pptx
schema: 1
size: 720 x 540 pt
---

layout: Title Slide
::title box="54 168 612 116" font="맑은 고딕" size=44pt color=tx1::
3분기 영업 보고
::subtitle box="108 306 504 138" font="맑은 고딕" size=32pt color=tx1*::
영업본부 · 2026년 10월

---

layout: Title Only
::title box="36 22 648 90" font="맑은 고딕" size=44pt color=tx1::
분기별 매출
<table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt>
| 분기 | 매출 | 증감 |
|---|---|---|
| 1분기 | 1,120 | +3% |
| 2분기 | 1,180 | +5% |
| 3분기 | 1,204 | +12% |
</table>
<picture id="s4" name="Picture 3" box="576 396 72 36" src="media/image1.png" alt="회사 로고"/>
::notes::
표는 잠정치이며 10월 말 확정된다.

---

layout: Title Only
::title box="36 22 648 90" font="맑은 고딕" size=44pt color=tx1::
지역별 매출
<table id="s5" name="Table 4" box="72 144 576 180" cols="144 144 144 144" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=16pt>
| 지역 | 지점 | 매출 | 증감 |
|---|---|---|---|
| 서울 | 강남 | 120 | +12% |
| ^^ | 종로 | 95 | +8% |
| 부산 | 해운대 | 88 | +4% |
| {fill=#FFF2CC} 합계 || 303 | +9% |
</table>
::notes::
합계는 세 지점의 합이다.

---

layout: Title and Content
::title box="36 22 648 90" font="맑은 고딕" size=44pt color=tx1::
다음 분기 계획
::body box="36 126 648 356" font="맑은 고딕" size=28pt color=tx1::
1. 신규 지점 3곳 개설
1. 온라인 채널 확대
=== FILE END ===

## Tasks

1. `sales1-q1` (read): Which table style does the 분기별 매출 table use, and how wide is its 증감 column in points? Answer as `ANSWER: <style name> | <width>`, the width without a unit.
2. `sales1-w` (write): Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, holding in this order: the title slot with the text 주간 실적 (no formatting on its marker); a new table whose box is 72 144 480 120, two columns of 240 pt, style Medium Style 2 - Accent 1 with the header row and banded rows on, header row 지점 | 실적 and the rows 강남 | 120 and 종로 | 95; then notes with the text 주간 수치는 잠정치이다.
3. `sales1-e1` (edit): In the 분기별 매출 table, add a last row 4분기 | 1,300 | +8%.
4. `sales1-e2` (edit): Add a column at the right of the 분기별 매출 table, headed 비고, empty in every row but 3분기, where it says 최고. The table keeps its width: four columns of 144 pt.
5. `sales1-e3` (edit): Delete the 증감 column of the 지역별 매출 table; the table gets narrower by that column's width.
6. `sales1-e4` (edit): In the 지역별 매출 table, merge the 증감 cells of the two 서울 rows (강남 and 종로) into one cell reading +10%.
7. `sales1-e5` (edit): Give the 분기별 매출 table the style Medium Style 4, with banded rows off and the first column on (the header row stays on).
8. `sales1-r` (edit): Rotate the 분기별 매출 table by 90 degrees and give its top-left cell a diagonal border.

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
