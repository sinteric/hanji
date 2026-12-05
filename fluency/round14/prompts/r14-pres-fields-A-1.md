You work with office files stored as plain text. Below are the syntax documentation, the file itself, the file's layouts and images, and 8 tasks. Do each task on its own: every task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`, one of the file's layouts (they are listed after the file, with their slots). Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot is a placeholder of the slide's layout: a marker line, `::title::`, `::body::`, `::date::`, `::footer::`, `::number::`, followed by its text, one line per paragraph (`- ` for a list item, `<p/>` for an empty paragraph, `<br/>` for a line break inside one). A marker shows the slot's box and the formatting its text shares (`::title box="66 29 828 104" size=36pt::`). `::notes::` is the slide's speaker notes and comes last. A slot that holds nothing is not written: leaving a slot out leaves it empty, and a marker with no text after it is an error.
- `<shape …>text</shape>` is a text box, its text on one line (`<p/>` starts its next paragraph). `<picture …/>` is a picture and `<keep …/>` stands for content kept for you. Leave their attributes as they are; you may move or delete one. A new text box is `<shape box="…">text</shape>`, with no `id` or `name`.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and a `name`; keep them. There are no other tags, markers or attributes.

### Slide numbers and dates

The `date`, `footer` and `number` slots sit at the foot of a slide. A slide number or a date there, or anywhere else in text, is a field: text PowerPoint fills in itself (the slide's own number, or today's date) and keeps up to date.

- A field PowerPoint has already filled in shows its text as ordinary text (`3`, `2026. 12. 5.`): change or delete it as any text. Typed over, it becomes plain text and no longer updates, as in PowerPoint.
- A field with no text yet is a tag, written as shown below. Writing the tag makes a new field; PowerPoint fills it in when it next saves the file. The tag goes wherever text goes: alone in a slot (the `::number::` marker, then the tag on the next line), in a slot's paragraph, in a text box or in the notes, also in the middle of a sentence, with the spaces around it that the text needs.
- Delete a field by deleting its tag; move it by moving its tag within the text. To empty a slot, delete its marker with its text.
- A date's type is the form it shows, PowerPoint's own name for it. In this file (Korean text), on 5 December 2026 at 9:10:05 in the morning, each type shows:

  - `datetime1`: 2026. 12. 5.
  - `datetime2`: 2026년 December 5일 토요일
  - `datetime3`: 단기 4359년 12월 5일
  - `datetime4`: 2026년 12월 5일
  - `datetime5`: 2026/12/5
  - `datetime6`: 2026년 12월
  - `datetime7`: 단기 4359년 12월
  - `datetime8`: 26년 12월 5일 9시 10분 5초
  - `datetime9`: 2026년 12월 5일 오전 9시 10분
  - `datetime10`: 09:10
  - `datetime11`: 09:10:05
  - `datetime12`: 오전 9시 10분
  - `datetime13`: 오전 9시 10분 5초

  Change a date's form by changing its type.
- Refused: a field PowerPoint does not have (it has the slide number and the dates above only: not the number of slides, a file name or an author), a date in a form the list does not have, and a field inside an attribute (a picture's alt text, a name): a field is text.

### Writing a field

A field with no text is one tag, `<field type=…/>`, its `type` the kind of field: `slidenum` for the slide's number, or a date type from the list above.

- The slide number is `<field type=slidenum/>`; a date is `<field type=datetime1/>` (or another date type).
- Change a date's form by changing its `type`. The tag has no other attribute, and it closes with `/>`.

Example (a body paragraph holding a date mid-sentence, then a date slot and a number slot, then a text box holding the slide number):

```
layout: Title and Content
::body box="66 144 828 343" size=24pt::
- 이 자료는 <field type=datetime4/> 기준입니다.
::date box="66 500 216 29"::
<field type=datetime1/>
::number box="678 500 216 29"::
<field type=slidenum/>
<shape id="s6" name="TextBox 5" box="780 470 150 29">페이지 <field type=slidenum/> / 12</shape>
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
2026년 3분기 실적 보고
::subtitle box="120 284 720 130" font="맑은 고딕" size=24pt color=tx1::
재무팀
::date box="66 500 216 29" font="맑은 고딕" size=12pt color=tx1::
2026. 10. 15.
<picture id="s5" name="Picture 4" box="828 20 112 40" src="media/image1.png" alt="회사 로고"/>

---

layout: Title and Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
매출 요약
::body box="66 144 828 343" font="맑은 고딕" size=24pt color=tx1::
- 매출 1,240억 원 (전년 대비 8% 증가)
- 영업이익 162억 원
::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::
사내 한정
::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::
<field type=slidenum/>
::notes::
지난 분기와 비교해 설명한다.

---

layout: Two Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
지역별 실적
::left box="66 144 408 343" font="맑은 고딕" size=24pt color=tx1::
- 국내 820억 원
::right box="486 144 408 343" font="맑은 고딕" size=24pt color=tx1::
- 해외 420억 원
::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::
사내 한정
::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::
<field type=slidenum/>

---

layout: Title and Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
4분기 계획
::body box="66 144 828 343" font="맑은 고딕" size=24pt color=tx1::
- 신규 거래처 12곳 확보
- 원가 3% 절감
::date box="66 500 216 29" font="맑은 고딕" size=12pt color=tx1::
<field type=datetime4/>
::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::
4

---

layout: Title Only
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
문의
<shape id="s3" name="TextBox 2" box="66 160 828 80" font="맑은 고딕" size=20pt color=tx1>재무팀 · 내선 3120</shape>
=== FILE END ===

## The file's layouts

Each layout with its slots, in order: the slot's name and the box the layout gives it. Every slot holds text.

- `Title Slide`: `title`, box 120 88 720 188; `subtitle`, box 120 284 720 130; `date`, box 66 500 216 29; `footer`, box 318 500 324 29; `number`, box 678 500 216 29
- `Title and Content`: `title`, box 66 29 828 104; `body`, box 66 144 828 343; `date`, box 66 500 216 29; `footer`, box 318 500 324 29; `number`, box 678 500 216 29
- `Two Content`: `title`, box 66 29 828 104; `left`, box 66 144 408 343; `right`, box 486 144 408 343; `date`, box 66 500 216 29; `footer`, box 318 500 324 29; `number`, box 678 500 216 29
- `Title Only`: `title`, box 66 29 828 104; `date`, box 66 500 216 29; `footer`, box 318 500 324 29; `number`, box 678 500 216 29
- `Blank`: `date`, box 66 500 216 29; `footer`, box 318 500 324 29; `number`, box 678 500 216 29

## The file's images

The images this file holds. A picture's `src` names one of them:

- `media/image1.png`

## Tasks

1. `report1-q1` (read): On the 지역별 실적 slide, which slot holds the slide number, and which date type does the date on the 4분기 계획 slide use? Answer as `ANSWER: <slot> | <type>`.
2. `report1-w` (write): Add a new slide at the end of the deck, layout Title and Content, holding in this order: the title slot with the text 감사합니다; the body slot with the text 문의: 재무팀; the date slot holding a date that PowerPoint keeps up to date, in the form 2026. 12. 5.; the number slot holding the slide number. Write no box or formatting on the markers.
3. `report1-e1` (edit): On the 4분기 계획 slide, the slide number is typed as 4. Make it a slide number that PowerPoint keeps up to date instead.
4. `report1-e2` (edit): On the first slide, change the date to 2026. 10. 20.
5. `report1-e3` (edit): On the 4분기 계획 slide, make the date show in the form 2026/12/5 instead, still kept up to date by PowerPoint.
6. `report1-e4` (edit): Remove the slide number from the 지역별 실적 slide.
7. `report1-e5` (edit): In the text box on the 문의 slide, add ` · 페이지 ` and then the slide number (kept up to date by PowerPoint) at the end of its text, so it reads 재무팀 · 내선 3120 · 페이지 <the slide number>.
8. `report1-r` (edit): On the 매출 요약 slide, make the footer show the total number of slides in the deck, updated automatically when slides are added.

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
