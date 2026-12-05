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
2027 신입사원 입문 교육
::subtitle box="120 284 720 130" font="맑은 고딕" size=24pt color=tx1::
인재개발팀
::date box="66 500 216 29" font="맑은 고딕" size=12pt color=tx1::
<field type=datetime4/>

---

layout: Title and Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
교육 안내
::body box="66 144 828 343" font="맑은 고딕" size=24pt color=tx1::
- 교육 기간: 1월 5일 ~ 1월 9일
- 이 자료는 <field type=datetime4/> 기준입니다.
::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::
인재개발팀
::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::
<field type=slidenum/>

---

layout: Title Only
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
회사 소개
<picture id="s4" name="Picture 3" box="820 20 100 40" src="media/image1.png" alt="회사 로고"/>
<shape id="s5" name="TextBox 4" box="66 160 828 80" font="맑은 고딕" size=24pt color=tx1>설립 2009년 · 임직원 420명</shape>
::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::
3

---

layout: Title and Content
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
교육 일정
::body box="66 144 828 343" font="맑은 고딕" size=24pt color=tx1::
- 1월 5일: 입문 교육
- 1월 6일: 직무 교육
- 1월 7일: 현장 견학
::footer box="318 500 324 29" font="맑은 고딕" size=12pt color=tx1::
인재개발팀
::number box="678 500 216 29" font="맑은 고딕" size=12pt color=tx1::
<field type=slidenum/>

---

layout: Title Only
::title box="66 29 828 104" font="맑은 고딕" size=36pt color=tx1::
문의
<shape id="s3" name="TextBox 2" box="66 160 828 80" font="맑은 고딕" size=20pt color=tx1>인재개발팀 · 내선 2041</shape>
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

1. `training3-q1` (read): Which date type does the date in the body of the 교육 안내 slide use, and on which slide is the slide number typed rather than kept up to date by PowerPoint (its title)? Answer as `ANSWER: <type> | <title>`.
2. `training3-w` (write): Add a new slide at the end of the deck, layout Two Content, holding in this order: the title slot with the text 교육장 안내; the left slot with the list item 판교 본사 3층; the right slot with the list item 주차 지원 없음; the footer slot with the text 인재개발팀; the number slot holding the slide number. Write no box or formatting on the markers.
3. `training3-e1` (edit): In the body of the 교육 안내 slide, make the date show in the form 2026. 12. 5. instead, still kept up to date by PowerPoint.
4. `training3-e2` (edit): In the body of the 교육 안내 slide, rewrite the second list item so that it starts with the date and reads <the date> 기준 자료입니다. (the same date, kept up to date).
5. `training3-e3` (edit): Remove the date from the first slide.
6. `training3-e4` (edit): On the 회사 소개 slide, the slide number is typed as 3. Make it a slide number that PowerPoint keeps up to date instead.
7. `training3-r1` (edit): On the 회사 소개 slide, put the slide number into the logo picture's alt text, so that it reads 회사 로고 and the slide number, kept up to date.
8. `training3-r2` (edit): In the text box on the 문의 slide, add the presentation's file name after the extension number, as a field that PowerPoint updates when the file is renamed.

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
