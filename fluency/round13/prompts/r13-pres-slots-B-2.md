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
스마트 텀블러 T-1 출시
::subtitle box="120 284 720 130" font="맑은 고딕" size=24pt color=tx1::
상품기획팀 · 2026년 12월

---

layout: Three Photos
::title box="66 29 828 80" font="맑은 고딕" size=32pt color=tx1::
제품 이미지
<picture id="s3" name="Picture Placeholder 2" slot=picture box="66 130 264 300" src="media/image2.jpeg" crop="0 10 0 10" alt="T-1 정면"/>
<picture id="s4" name="Picture Placeholder 3" slot=picture2 box="348 130 264 300" src="media/image3.jpeg" alt="T-1 측면"/>
<picture id="s5" name="Picture Placeholder 4" slot=picture3 box="630 130 264 300" src="media/image4.jpeg" mask="roundRect" alt="선물 포장"/>

---

layout: Title and Table
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
모델별 가격
<table id="s3" name="Table Placeholder 2" slot=table box="66 144 828 160" cols="276 276 276" style="Medium Style 2 - Accent 1" look="header-row banded-rows">
| 모델 | 용량 | 가격 |
|---|---|---|
| T-1 미니 | 350ml | 29,000원 |
| T-1 | 500ml | 35,000원 |
| T-1 맥스 | 750ml | 42,000원 |
</table>
::notes::
가격은 부가세 포함이다.

---

layout: Picture with Caption
::title box="66 36 310 126" font="맑은 고딕" size=32pt color=tx1::
출시 캠페인
<picture id="s4" name="Picture Placeholder 3" slot=picture box="408 78 486 384" src="media/image5.jpeg" crop="4.5 0 4.5 0" alt="모델 컷, 한강 공원"/>
::body box="66 162 310 300" font="맑은 고딕" size=18pt color=tx1::
12월 15일 온라인 사전 판매
<p/>
사전 구매 고객 10% 할인
<picture id="s6" name="Picture 5" box="820 440 100 100" src="media/image6.png" alt="사전 판매 QR"/>

---

layout: Title Only
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
문의
<shape id="s3" name="TextBox 2" box="66 160 828 80" font="맑은 고딕" size=20pt color=tx1>상품기획팀 · 내선 2041</shape>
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
- `media/image3.jpeg`
- `media/image4.jpeg`
- `media/image5.jpeg`
- `media/image6.png`

## Tasks

1. `launch2-q1` (read): On the 제품 이미지 slide, which slot holds the side view of T-1, and what does T-1 맥스 cost? Answer as `ANSWER: <slot> | <price>`, the slot by its name in the layout.
2. `launch2-w` (write): Add a new slide at the end of the deck, layout Three Photos, holding in this order: the title slot with the text 색상별 디자인 (no box or formatting on its marker); the slot picture filled with a picture of media/image2.jpeg whose alt text is 화이트; the slot picture2 filled with a picture of media/image3.jpeg whose alt text is 블랙. Give neither picture a box (each takes its slot's place), and leave picture3 empty.
3. `launch2-e1` (edit): On the 제품 이미지 slide, show media/image5.jpeg in the third picture slot (picture3) instead of the gift wrapping, with the alt text 사용 장면; keep its mask.
4. `launch2-e2` (edit): In the 모델별 가격 table, change T-1's price to 33,000원, and add a row at the end: T-1 키즈, 300ml, 25,000원 (leave the table's box as it is).
5. `launch2-e3` (edit): Cut the front view of T-1 on the 제품 이미지 slide to an ellipse, and remove its crop.
6. `launch2-e4` (edit): On the 출시 캠페인 slide, move and resize the model photo to the box 450 100 400 300.
7. `launch2-e5` (edit): Delete the side view of T-1 on the 제품 이미지 slide, leaving its slot empty.
8. `launch2-r` (edit): On the 출시 캠페인 slide, replace the model photo with the file C:\Users\디자인팀\캠페인_최종.jpg from my computer.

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
