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
한지 문서 서비스
::subtitle box="108 306 504 138" font="맑은 고딕" size=28pt color=tx1*::
투자 설명 자료

---

layout: Title Only
::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::
가격
<table id="s4" name="Table 3" box="60 140 600 200" cols="200 200 200" style="Medium Style 2 - Accent 1" look="header-row banded-rows" font="맑은 고딕" size=16pt>
| 요금제 | 월 요금 | 사용자 |
|---|---|---|
| 기본 | 9,900원 | 5명 |
| **프로** | [19,900원]{color=#C00000} | 20명 |
| 기업 | 문의 | 무제한 |
</table>
<keep id="k2" kind="chart" summary="막대 차트: 요금제별 가입자" box="60 360 600 150"/>

---

layout: Title Only
::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::
비교
<table id="s3" name="Table 2" box="40 130 640 220" cols="240 200 200" style="No Style, Table Grid" look="header-row" size=14pt>
| 기능 | 우리 | 경쟁사 A |
|---|---|---|
| 실시간 편집 | {fill=#E2F0D9} 지원 | 미지원 |
| 한글 문서 | {fill=#E2F0D9} 지원 | {fill=#FCE4D6} 일부 |
| 가격 | {valign=middle} 낮음<p/>연 단위 할인 | 높음 |
</table>
::notes::
경쟁사 자료는 2026년 11월 기준이다.
=== FILE END ===

## Tasks

1. `pitch3-q1` (read): In the 가격 table, what colour is the 프로 plan's monthly price, and what size is the table's text in points? Answer as `ANSWER: <colour> | <size>`, the size without a unit.
2. `pitch3-w` (write): Write a new pptx presentation (front matter as in this file) with exactly one slide, layout Title Only, holding in this order: the title slot with the text 요약 (no formatting on its marker); a new table whose box is 80 150 560 100, two columns of 280 pt, style Medium Style 2 - Accent 1 with only the header row on, all its text 20 pt, header row 항목 | 값 and the rows 매출 | 1,204 (the number in bold) and 고객 | 34곳; then notes whose only text is "발표 끝" (without the quotes).
3. `pitch3-e1` (edit): In the 가격 table, make the 기업 plan's 문의 bold.
4. `pitch3-e2` (edit): Add a column at the left of the 비교 table, 80 pt wide, headed 순위, with 1, 2 and 3 in its rows from the top. The table keeps its box: the 기능 column narrows by 80 pt.
5. `pitch3-e3` (edit): Make all the text of the 가격 table 18 pt.
6. `pitch3-e4` (edit): Give the 우리 header cell of the 비교 table a bottom border of 2 pt, solid, colour #C00000.
7. `pitch3-e5` (edit): Delete the 비교 table, keeping the rest of its slide.
8. `pitch3-r` (edit): Make the header row of the 가격 table read vertically, its text turned 90 degrees.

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
