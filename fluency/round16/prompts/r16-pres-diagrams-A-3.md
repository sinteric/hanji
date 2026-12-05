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
2027 사업 전략
::subtitle box="144 300 672 80" font="맑은 고딕" size=24pt color=tx1::
경영기획팀 · 2026년 12월

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
3대 전략 과제
<diagram id="s3" name="Diagram 2" box="48 110 560 380" layout=lProcess2>
- 성장
  - 동남아 3개국 진출 (베트남/태국/인도네시아)
  - 기업 고객 매출 비중 40% 달성
- 효율
  - 물류 자동화; 재고 회전일 20% 단축
  - 공통 비용 10% 절감
- 기반
  - AI 플랫폼 구축
  - 핵심 인재 50명 확보
</diagram>
<group id="s4" name="Group 3" box="640 120 280 160">
<shape id="s5" name="Rectangle 4" box="640 120 280 70" fill=accent1 font="맑은 고딕" size=18pt color=#FFFFFF>매출 목표<p/>1,200억 원</shape>
<shape id="s6" name="Rectangle 5" box="640 210 280 70" fill=accent2 font="맑은 고딕" size=18pt color=#FFFFFF>영업이익률 목표<p/>12%</shape>
</group>

---

layout: Title and Content
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
비전
::body box="48 120 864 380"::
<diagram layout=pyramid1>
- 비전<p/>아시아 1위 B2B 플랫폼
- 3대 전략 과제
- 12개 실행 과제
</diagram>
::notes::
비전 문구는 이사회 확정 전이다.

---

layout: Title Only
::title box="48 24 864 80" font="맑은 고딕" size=36pt color=tx1::
실행 로드맵
<diagram id="s3" name="Diagram 2" box="48 110 864 200" layout=hProcess9>
- 1분기: 조직 개편
- 2분기: AI 플랫폼 베타
- 하반기: 동남아 법인 설립과 현지 파트너 계약을 마무리하고, 기업 고객용 AI 플랫폼을 정식으로 출시한다
</diagram>
<table id="s4" name="Table 3" box="48 340 864 120" cols="288 288 288" style="Medium Style 2 - Accent 1" look="header-row">
| 구분 | 2026 | 2027 목표 |
|---|---|---|
| 매출 | 980억 원 | 1,200억 원 |
| 영업이익률 | 9% | 12% |
</table>
<keep id="k1" kind="video" summary="CEO 메시지 영상" box="760 20 160 80"/>
=== FILE END ===

## Tasks

1. `strategy3-q1` (read): In the 3대 전략 과제 diagram, what is the first item under 효율, and how many steps does the 실행 로드맵 diagram have? Answer as `ANSWER: <item> | <number>`.
2. `strategy3-e1` (edit): In the diagram on the 비전 slide, join the two paragraphs of the top node into one paragraph: 비전: 아시아 1위 B2B 플랫폼.
3. `strategy3-e2` (edit): In the 3대 전략 과제 diagram, put 기업 고객 매출 비중 40% 달성 first under 성장, before 동남아 3개국 진출 (베트남/태국/인도네시아).
4. `strategy3-e3` (edit): In the 실행 로드맵 diagram, shorten the last step to 하반기: 동남아 법인 설립, AI 플랫폼 출시.
5. `strategy3-e4` (edit): Move and resize the 실행 로드맵 diagram to the box 48 100 864 220, and add a last step 2028: 상장 준비.
6. `strategy3-e5` (edit): In the 3대 전략 과제 diagram, add a node 고객 with the items 고객 만족도 90점 and 해지율 5% 이하, before 성장.
7. `strategy3-r1` (edit): Add a new SmartArt diagram (layout process1) to the 실행 로드맵 slide, listing 착수, 점검 and 완료.
8. `strategy3-r2` (edit): In the 3대 전략 과제 diagram, make AI 플랫폼 구축 bold.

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
