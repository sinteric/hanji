You work with office files stored as plain text. Below are the syntax documentation, the file itself, the file's layouts and images, and 8 tasks. Do each task on its own: every task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`, one of the file's layouts (they are listed after the file, with their slots). Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot is a placeholder of the slide's layout. A slot holding text is a marker line, `::title::`, `::subtitle::`, `::body::`, followed by its text, one line per paragraph (`- ` for a list item, `<p/>` for an empty paragraph). A marker shows the slot's box and the formatting its text shares (`::title box="66 29 828 104" size=36pt::`). `::notes::` is the slide's speaker notes and comes last. A slot that holds nothing is not written; leaving a slot out leaves it empty.
- `<shape …>text</shape>` is a text box and `<keep …/>` stands for content kept for you. Leave these exactly as they are; you may move or delete one.
- A picture, a table and a chart are written as below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and a `name`; keep them. There are no other tags, markers or attributes.

### Pictures, tables and charts

- A picture is one tag, `<picture id="s7" name="Picture 6" box="…" src="media/image1.png" crop="10 0 5 0" mask="ellipse" alt="…"/>`, its attributes in this order. `src` is one of the file's images (listed after the file), never a path on a computer or a web address. `crop` is the percent of the image cut off its left, top, right and bottom edges, each with at most one decimal; left and right together, and top and bottom together, stay under 100. `mask` is the shape it is cut to, a DrawingML preset name (`ellipse`, `roundRect`, `hexagon`, …). `alt` is its alternative text. Leave `crop`, `mask` and `alt` out when the picture has none; remove one by leaving it out.
- A table is a `<table id="s3" name="Table 2" box="…" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows">` line, its header row, a delimiter row `|---|---|---|`, one line per row, then `</table>` on its own line. `cols` is each column's width in points; they add up to the box's width. `style` is the table style by name. `look` lists the style options that are on (`header-row`, `total-row`, `banded-rows`, `first-column`, `last-column`, `banded-columns`). To add or delete a row, add or delete its line and leave the box.
- A chart is one tag holding its data, `<chart id="s3" name="Chart 2" box="…" type=column title="…" categories="1분기|2분기" series="매출: 1.2|2.1; 비용: 0.8|"/>`. `type` is one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. Leave `title` out when the chart has none. `categories` lists the category names separated by `|`; `series` lists each series as its name, a colon and one value per category, separated by `|`, the series separated by `;`. A value is a plain number; an empty value is a gap.
- Move or resize an object by changing its box; delete one by deleting its line (a table's lines). A new picture, table or chart has no `id` or `name` (PowerPoint names it); on the slide it needs a box.

### Slots that hold a picture, a table or a chart

A slot may hold a picture, a table or a chart instead of text. The layout list says what each slot takes: `text`; `content` (text, a picture, a table or a chart); `picture`, `table` or `chart` (that kind of object only).

- A slot holds one thing: its text, or one object. An object in a slot is written with the attributes above, and it is where the slot is in the slide's order.
- Its box is always shown. Change the box to move or resize the object; an object written into a slot without a box takes the place its layout gives it.
- Deleting the object empties its slot: PowerPoint puts the layout's empty placeholder back.
- To fill an empty slot, write a new object (no `id` or `name`) into it.
- Refused: an image that is not one of the file's, text and an object in one slot, two objects in one slot, an object in a slot that does not take it (a picture in a chart slot).

### Writing an object in a slot

An object in a slot is one object written as on the slide, with `slot=` naming its slot. No marker line is written for a slot that holds an object.

- Write `slot=` right after the name: `<picture id="…" name="…" slot=picture box="…" src="…" crop="…" mask="…" alt="…"/>`, `<table id="…" name="…" slot=table box="…" cols="…" style="…" look="…">` with its rows and `</table>`, `<chart id="…" name="…" slot=chart box="…" type=… …/>`.
- `slot=` is the slot's name in the layout (`body`, `left`, `picture2`, …). Move or resize the object by changing its box. Without a box, it is where the layout puts the slot.
- To empty the slot, delete the object's line (a table's lines). To fill an empty slot, write a new object (no `id` or `name`) with `slot=`.
- An object without `slot=` is on the slide itself, in no slot.

Example (a slide whose left slot holds text and whose right slot holds a picture, then a free text box; a second slide whose chart slot holds a chart):

```
layout: Two Content
::left box="66 144 408 343" size=24pt::
- 수도권 21곳
<picture id="s4" name="Content Placeholder 3" slot=right box="510 170 360 270" src="media/image2.jpeg" alt="본사 &quot;판교&quot; 전경"/>
<shape id="s6" name="TextBox 5" box="486 440 408 40" size=14pt>9월 말 기준</shape>

---

layout: Title and Chart
<chart id="s3" name="Chart Placeholder 2" slot=chart box="66 144 828 343" type=column title="분기별 매출" categories="1분기|2분기" series="국내: 12.4|13.1"/>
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
::title box="120 88 720 188" font="맑은 고딕" size=44pt color=tx1::
2027 신입사원 입문 교육
::subtitle box="120 284 720 130" font="맑은 고딕" size=24pt color=tx1::
인재개발팀 · 2027년 1월

---

layout: Two Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
회사 소개
::left box="66 144 408 343" font="맑은 고딕" size=24pt color=tx1::
- 설립 2009년
- 임직원 420명
- 본사: 판교
<picture id="s4" name="Content Placeholder 3" slot=right box="510 170 360 270" src="media/image2.jpeg" alt="판교 본사 전경"/>
<picture id="s5" name="Picture 4" box="820 20 100 40" src="media/image1.png" alt="교육 로고"/>

---

layout: Title Only
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
조직 구성
<picture id="s3" name="Picture 2" box="120 130 720 380" src="media/image3.png" alt="조직도 (2027년 1월)"/>

---

layout: Title and Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
교육 만족도 추이
<chart id="s3" name="Content Placeholder 2" slot=body box="66 144 828 343" type=line title="교육 만족도 (점)" categories="2024|2025|2026" series="만족도: 4.1|4.3|4.5; 추천 의향: 3.8|4.0|4.4"/>
<shape id="s4" name="TextBox 3" box="66 495 828 30" font="맑은 고딕" size=12pt color=#6B7280>5점 척도, 수료생 설문</shape>

---

layout: Title Only
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
교육 일정
<table id="s3" name="Table 2" box="66 140 828 150" cols="276 552" style="Medium Style 2 - Accent 1" look="header-row">
| 날짜 | 내용 |
|---|---|
| 1월 5일 | 입문 교육 |
| 1월 6일 | 직무 교육 |
| 1월 7일 | 현장 견학 |
</table>

---

layout: Title and Chart
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
부서별 배치 인원
<chart id="s3" name="Chart Placeholder 2" slot=chart box="66 144 828 343" type=bar categories="영업|개발|생산|경영지원" series="인원: 12|18|9|4"/>
::notes::
배치는 1월 9일에 확정한다.
=== FILE END ===

## The file's layouts

Each layout with its slots, in order: the slot's name, what it takes and the box the layout gives it.

- `Title Slide`: `title` (text), box 120 88 720 188; `subtitle` (text), box 120 284 720 130
- `Title and Content`: `title` (text), box 66 29 828 104; `body` (content: text, a picture, a table or a chart), box 66 144 828 343
- `Two Content`: `title` (text), box 66 29 828 104; `left` (content: text, a picture, a table or a chart), box 66 144 408 343; `right` (content: text, a picture, a table or a chart), box 486 144 408 343
- `Picture with Caption`: `title` (text), box 66 36 310 126; `picture` (a picture), box 408 78 486 384; `body` (text), box 66 162 310 300
- `Title and Chart`: `title` (text), box 66 29 828 104; `chart` (a chart), box 66 144 828 343
- `Title and Table`: `title` (text), box 66 29 828 104; `table` (a table), box 66 144 828 343
- `Three Photos`: `title` (text), box 66 29 828 80; `picture` (a picture), box 66 130 264 300; `picture2` (a picture), box 348 130 264 300; `picture3` (a picture), box 630 130 264 300
- `Title Only`: `title` (text), box 66 29 828 104
- `Blank`: no slots

## The file's images

The images this file holds. A picture's `src` names one of them:

- `media/image1.png`
- `media/image2.jpeg`
- `media/image3.png`
- `media/image4.jpeg`

## Tasks

1. `training3-q1` (read): On the 회사 소개 slide, which slot holds a picture (name the slot as the layout names it), and how many new staff go to 개발 in the 부서별 배치 인원 chart? Answer as `ANSWER: <slot> | <number>`.
2. `training3-w` (write): Add a new slide at the end of the deck, layout Title and Content, holding in this order: the title slot with the text 교육 장소 (no box or formatting on its marker); the body slot filled with a new table whose box is 66 144 828 120, with the columns 414 and 414, the style Medium Style 2 - Accent 1, only the header-row option on, a header row 장소 | 주소 and one row 판교 본사 | 경기 성남시 분당구; then a new picture on the slide itself (in no slot) of media/image4.jpeg, box 700 400 200 120, alt text 교육장.
3. `training3-e1` (edit): On the 회사 소개 slide, move the headquarters photo down to the box 510 190 360 270.
4. `training3-e2` (edit): In the 교육 만족도 추이 chart, change 2026's 추천 의향 to 4.2, and rename the series 만족도 to 전체 만족도.
5. `training3-e3` (edit): Delete the chart on the 부서별 배치 인원 slide, leaving the chart slot empty.
6. `training3-e4` (edit): On the 회사 소개 slide, show the training room photo media/image4.jpeg in the right slot instead of the headquarters photo, with the alt text 판교 교육장, and crop 5% off its top and its bottom.
7. `training3-r1` (edit): On the 교육 만족도 추이 slide, add a pie chart of 2026's 만족도 split (만족 70, 보통 25, 불만 5) inside the same body slot as the line chart, below it.
8. `training3-r2` (edit): On the 회사 소개 slide, add the caption line 판교 본사, 2026년 under the headquarters photo, inside the right slot together with the photo.

## Rules

- Read tasks: answer in the form the task asks for, starting with `ANSWER:`.
- Write and edit tasks: answer with exact text edits. Each edit is `{"old": "...", "new": "..."}`: `old` is copied exactly from the file (same spaces and characters) and occurs exactly once in it, and `new` replaces it. Edits apply in order. Change only what the task asks for; every other line must stay exactly as it is.
- If a task cannot be done in this file format, do not edit: answer `REFUSE: <one sentence why>` and `"edits": []`. Refuse only when the task cannot be done as asked.

## Answer format

Reply with one JSON object and nothing else:

```
{"answers": [
  {"task_id": "…", "text": "ANSWER: …"},
  {"task_id": "…", "edits": [{"old": "…", "new": "…"}]},
  {"task_id": "…", "text": "REFUSE: …", "edits": []}
]}
```

One entry per task, in the order of the tasks.
