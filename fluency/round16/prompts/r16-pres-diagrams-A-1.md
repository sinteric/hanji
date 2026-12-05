You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, `::diagram::`, followed by its text, one line per paragraph. A marker may show the slot's box and the formatting its text shares (`::title box="48 24 864 80" size=36pt::`). A slot may hold one object instead of text: the object's line comes right after the marker, without id, name or box, and the marker's box is the object's. `::notes::` is the slide's speaker notes and comes last.
- `<shape …>text</shape>` is a text box or a shape (`<p/>` starts its next paragraph), `<picture …/>` a picture, `<chart …/>` a chart, a `<table …>` line with its pipe rows and a closing `</table>` line a table, a `<group …>` line with its objects and a closing `</group>` line a group, and `<keep id="…" kind="…" summary="…" box="…"/>` stands for content kept for you (an image, a video). Leave each of these exactly as it is; you may move or delete one (a table or a group with all its lines).
- A diagram, described below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and a `name`; keep them. There are no other tags, markers or attributes.

### Diagrams

A diagram is a SmartArt graphic: boxes, arrows or shapes that PowerPoint draws from a list of nodes. The text shows that list. PowerPoint lays the graphic out again from it when the file opens, so its boxes grow, shrink and are added or removed to fit the nodes.

- The diagram's tag holds, in this order:
  - `id` and `name`: keep them.
  - `box`: its place and size. Move or resize a diagram by changing its box. A diagram that fills a slot has no id, name or box: its slot's marker holds its box.
  - `layout`: the name of its SmartArt layout (`hProcess9`, `vList5`, `process1`, …). It is shown, never changed.
- The nodes are in order, at one or two levels: a top-level node (a step of a process, an item of a list) may have children, and a child has none.
- A node's text is one or more plain paragraphs. A node with no text is an empty box; it stays a node until it is deleted.
- You may change a node's text, add a node before or after another at the same level, add a child to a top-level node, delete a node (its children go with it), reorder nodes, move or resize the diagram, or delete it.
- Nothing else about a diagram can be written: a new diagram, another layout, a third level (a child of a child), formatting inside a node (bold, colour, size). A request for one of those is refused.

### Writing a diagram

A diagram is a block. Its tag `<diagram …>` stands on its own line, a list of its nodes follows, and a line `</diagram>` closes it right after the last node.

- Write the tag as `<diagram id="…" name="…" box="…" layout=…>`; in a slot, `<diagram layout=…>`.
- Each node is a list item, `- ` and its text, on its own line, in order. A child is indented by two spaces under its parent: `  - text`. An empty node is a `-` alone.
- `<p/>` separates a node's paragraphs. Every other character of a node's text, `:`, `;`, `|` and `/` included, is written as it is.
- The block ends only at `</diagram>`: the next object starts on the line after it.

Example (a slide with a title, a diagram of two steps whose last child is empty, and a text box after it):

```
layout: Title Only
::title::
채용 절차
<diagram id="s3" name="Diagram 2" box="48 110 600 360" layout=vList5>
- 1단계<p/>서류 심사
  - 지원서: 경력|자격 확인
  - 결과는 2주 안에 알린다
- 2단계<p/>면접
  - 실무 면접; 임원 면접
  -
</diagram>
<shape id="s4" name="TextBox 3" box="680 140 240 40" size=16pt>채용팀 · 2026년</shape>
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
신규 서비스 출시 계획
::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::
서비스기획팀 · 2026년 12월

---

layout: Title and Content
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
출시 일정
::body box="48 120 864 360"::
<diagram layout=hProcess9>
- 1월: 시장 조사
- 2월: 베타 테스트
- 3월: 정식 출시
- 4월: 해외 진출
</diagram>
::notes::
일정은 베타 결과에 따라 2주까지 늦출 수 있다.

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
출시 준비 항목
<diagram id="s3" name="Diagram 2" box="48 110 600 380" layout=lProcess2>
- 제품
  - 앱 v2.0 개발 완료
  - 결제/정산 연동
  - QA 및 보안 점검
- 마케팅
  - 사전 예약 캠페인
  - 인플루언서 협업
- 운영
  - 고객센터 교육
  - FAQ; 이용 약관 개정
</diagram>
<picture id="s4" name="Picture 3" box="680 120 240 160" src="media/image2.png" alt="앱 화면"/>
<shape id="s5" name="TextBox 4" box="680 300 240 80" font="맑은 고딕" size=16pt color=#111827>담당: 서비스기획팀<p/>점검일: 매주 월요일</shape>

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
예산과 승인 절차
<chart id="s3" name="Chart 2" box="48 110 520 340" type=column title="분기별 예산 (억 원)" categories="1분기|2분기" series="개발: 4.2|3.1; 마케팅: 1.5|3.8"/>
<diagram id="s4" name="Diagram 3" box="600 130 320 300" layout=process1>
- 예산 수립
- 내부 검토
- 승인
- 집행/정산
</diagram>
<keep id="k1" kind="picture" summary="결재 도장 이미지" box="820 450 100 60"/>
=== FILE END ===

## Tasks

1. `launch1-q1` (read): In the 출시 준비 항목 diagram, what is the second item under 마케팅, and how many steps does the diagram on the 출시 일정 slide have? Answer as `ANSWER: <item> | <number>`.
2. `launch1-e1` (edit): In the diagram on the 출시 일정 slide, change the step 3월: 정식 출시 to 3월: 정식 출시 (iOS/Android).
3. `launch1-e2` (edit): In the diagram on the 출시 일정 slide, add a step 2월 말: 가격 확정 between 2월: 베타 테스트 and 3월: 정식 출시.
4. `launch1-e3` (edit): In the 출시 준비 항목 diagram, add 보도자료 배포 as the last item under 마케팅.
5. `launch1-e4` (edit): Delete 운영 and its items from the 출시 준비 항목 diagram.
6. `launch1-e5` (edit): In the 출시 준비 항목 diagram, move 마케팅 with its items to the top, before 제품.
7. `launch1-e6` (edit): Move and resize the diagram on the 예산과 승인 절차 slide to the box 600 110 320 340, and rename its step 내부 검토 to 재무팀 검토.
8. `launch1-r` (edit): In the 출시 준비 항목 diagram, add two items 카드 결제 and 계좌 이체 under 결제/정산 연동.

## Rules

- Read tasks: answer in the form the task asks for, starting with `ANSWER:`.
- Edit tasks: answer with exact text edits. Each edit is `{"old": "...", "new": "..."}`: `old` is copied exactly from the file (same spaces and characters) and occurs exactly once in it, and `new` replaces it. Edits apply in order. Change only what the task asks for; every other line must stay exactly as it is.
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
