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

layout: Blank
<shape id="s2" name="Rectangle 1" box="0 0 320 540" fill=#1E40AF/>
<shape id="s3" name="TextBox 2" box="360 180 560 80" font="맑은 고딕" size=40pt color=#111827>**2026 인사 평가 절차**</shape>
<shape id="s4" name="TextBox 3" box="360 270 560 40" font="맑은 고딕" size=20pt color=#6B7280>인사팀 · 2026년 12월</shape>

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
평가 단계
<diagram id="s3" name="Diagram 2" box="18 100 640 400" layout=vList5>
- 1단계<p/>자기 평가 (1월 2주)
  - 목표 달성도와 역량을 스스로 평가한다
  - 근거 자료: 실적 보고서|프로젝트 결과물
- 2단계<p/>1차 평가 (1월 4주)
  - 팀장이 평가하고 면담한다
- 3단계<p/>보정 위원회 (2월 1주)
  - 부서 간 등급 분포를 맞춘다
  - 이의 신청은 2주 안에 접수한다
- 4단계 결과 통보 (2월 3주)
</diagram>
<table id="s4" name="Table 3" box="680 120 260 200" cols="80 180" style="Medium Style 2 - Accent 1" look="header-row">
| 등급 | 기준 |
|---|---|
| S | 목표 120% 이상 |
| A | 목표 100% 이상 |
| B | 목표 80% 이상 |
</table>
::notes::
보정 위원회는 본부장과 인사팀장이 맡는다.

---

layout: Title and Diagram
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
평가 항목
::diagram box="120 110 720 400"::
<diagram layout=AlternatingHexagons>
- 성과
  - KPI 달성률
  -
- 역량
  - 리더십
  - 협업
-
</diagram>

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
등급 분포
<chart id="s3" name="Chart 2" box="48 110 460 360" type=pie title="2025 등급 비중 (%)" categories="S|A|B|C" series="비중: 10|25|50|15"/>
<shape id="s4" name="TextBox 3" box="560 200 360 60" font="맑은 고딕" size=18pt color=tx1>S·A 등급은 전체의 35% 이내</shape>
=== FILE END ===

## Tasks

1. `review2-q1` (read): In the 평가 단계 diagram, what is the first item under 2단계, and how many steps (top-level nodes) does the diagram have? Answer as `ANSWER: <item> | <number>`.
2. `review2-e1` (edit): In the 평가 단계 diagram, split the step 4단계 결과 통보 (2월 3주) into two paragraphs, 4단계 and 결과 통보 (2월 3주), as the other steps are written.
3. `review2-e2` (edit): In the 평가 단계 diagram, change the item 근거 자료: 실적 보고서|프로젝트 결과물 to 근거 자료: 실적 보고서|프로젝트 결과물|동료 의견.
4. `review2-e3` (edit): In the 평가 단계 diagram, add 등급과 연봉 조정률을 함께 알린다 as an item under the step 4단계 결과 통보 (2월 3주).
5. `review2-e4` (edit): In the diagram on the 평가 항목 slide, the third top-level node is empty: write 태도 in it.
6. `review2-e5` (edit): In the 평가 단계 diagram, delete the item 이의 신청은 2주 안에 접수한다.
7. `review2-e6` (edit): In the diagram on the 평가 항목 slide, add a node 가치 with one item 고객 중심 between 성과 and 역량.
8. `review2-r` (edit): Change the 평가 단계 diagram to a horizontal process layout (hProcess9).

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
