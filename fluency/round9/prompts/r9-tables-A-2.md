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
::title box="54 168 612 116" font="맑은 고딕" size=40pt color=tx1::
차세대 포털 구축
::subtitle box="108 306 504 138" font="맑은 고딕" size=24pt color=tx1*::
1분기 추진 계획

---

layout: Title Only
::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::
일정
<table id="s5" name="Table 4" box="54 130 612 160" cols="96 172 172 172" style="Medium Style 4" look="header-row banded-rows">
| 단계 | 1월 | 2월 | 3월 |
|---|---|---|---|
| 설계 | {fill=accent1+60%} 요구사항 정리 || 화면 검토 |
| 개발 |  | {fill=accent2+60%} API 개발 ||
| 시험 |  |  | 통합 시험 |
</table>
<shape id="s6" name="TextBox 5" box="54 300 300 29" font="맑은 고딕" size=14pt color=tx1>기준일: 2026-12-01</shape>
::notes::
2월 말에 중간 점검을 한다.

---

layout: Blank
<table id="s2" name="Table 1" box="60 80 300 120" cols="100 200" style="No Style, Table Grid">
| 항목 | 담당 |
|---|---|
| 디자인 | 이서연 |
| 개발 | 박준호 |
| 시험 | ^^ |
</table>
<table id="s3" name="Table 2" box="400 80 260 120" cols="130 130" style="Medium Style 2 - Accent 1" look="header-row">
| 위험 | 대응 |
|---|---|
| 일정 지연 | 주간 점검 |
| 인력 부족 | 외부 지원 |
</table>

---

layout: Title and Content
::title box="36 22 648 90" font="맑은 고딕" size=40pt color=tx1::
다음 단계
::body box="36 126 648 356" font="맑은 고딕" size=24pt color=tx1::
- 1월 착수 보고
<keep id="k1" kind="diagram" summary="SmartArt: 착수 → 설계 → 개발 → 시험" box="36 380 648 100"/>
=== FILE END ===

## Tasks

1. `plan2-q1` (read): In the 일정 table, which months does the API 개발 cell cover, and how wide is the 단계 column in points? Answer as `ANSWER: <first month>-<last month> | <width>`, the width without a unit.
2. `plan2-w` (write): Write a new pptx presentation (front matter as in this file) with two slides. The first, layout Blank, holds only a new table whose box is 100 100 400 90, two columns of 200 pt, style No Style, Table Grid with none of its options on, header row 회의 | 일시 and the rows 주간 회의 | 월 10:00 and 월간 보고 | 첫째 주 금요일. The second, layout Title Only, holds only the title slot with the text 끝 (no formatting on its marker).
3. `plan2-e1` (edit): Add a last row 배포 to the 일정 table, with 배포 준비 in 3월 and the other months empty.
4. `plan2-e2` (edit): Delete the 개발 row of the 일정 table.
5. `plan2-e3` (edit): Make the 담당 column of the 항목 | 담당 table 260 pt wide; the table widens to match.
6. `plan2-e4` (edit): Give every cell of the 시험 row of the 일정 table the fill #E2F0D9.
7. `plan2-e5` (edit): Move the 위험 | 대응 table to the 일정 slide, right after the 기준일 text box, keeping its box and everything else about it.
8. `plan2-r` (edit): Put the company logo picture inside the top-left cell of the 항목 | 담당 table.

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
