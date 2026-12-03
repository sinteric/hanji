You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a Word (docx) or Hancom (hwpx) document. It begins with a front matter block between two `---` lines; keep it as it is. The body is Markdown: `#` headings, one line per paragraph, `- ` list items, `**bold**` and `*italic*`. A blank line only separates blocks; it is never a paragraph itself. A footnote is `[^1]` at its mark and a line `[^1]: text` after the paragraph. A line holding only `<pagebreak/>` is a page break between paragraphs. `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a chart, a shape); leave every one exactly as it is. Besides Markdown, only the tags and markers described here exist; there are no other tags or attributes.

### Paragraphs and tables

A paragraph in one of the file's styles is `<div style="Name">text</div>`, on one line. `{align=center}` at the end of a paragraph's line, after a space, centres that paragraph (`left`, `right`, `justify` also exist); a paragraph without it keeps its style's alignment.

A pipe table is a header row, a delimiter row with one `---` per column, then one line per row; every row has one cell per column. An empty cell is `|  |`.

### Pictures

A picture is a `<picture/>` tag, placed in the text where the picture is: alone on its line (a paragraph holding only the picture), in the middle of a paragraph's text, or in a table cell. A picture that floats over the page in Word or Hancom is shown where it is anchored, the same way.

- `src` is the image: one of the file's own (`media/image1.png` in a docx, `BinData/image1.png` in an hwpx), or a file the user hands over, by its name (`지도.png`). Two pictures may show the same image.
- `width` and `height` are its size in points (`200pt`, `56.7pt`, at most one decimal). Write both or neither: a new picture without them comes in at its image's own size. To keep a picture's proportions, scale both numbers by the same factor.
- `alt` is its alternative text (Word's alt text, Hancom's 개체 설명문), exactly as stored; a line break in it is `&#10;`, and `"` is `&quot;`. Leave it out when there is none.
- Write it as `<picture src="…" width="…" height="…" alt="…"/>`, in that order, a single tag closed by `/>`.
- Move a picture by moving its tag, delete it by deleting its tag, add one by writing a new tag. Change its image, size or alt text by editing that value only.
- Nothing else can be expressed: cropping, rotation, a border, a shadow or other effect, text wrapping, a position on the page. A request for one of those is refused.

Example (a centred chart, a small icon in the text, a logo in a table cell):

```
<picture src="media/image1.png" width="300pt" height="180pt" alt="지역별 매출, 막대 4개"/> {align=center}

수도권 매출은 <picture src="media/image2.png" width="9pt" height="9pt"/> 전년 대비 +12%입니다.

| 기관 | 로고 |
|---|---|
| 해양수산부 | <picture src="BinData/image1.jpg" width="112.5pt" height="29.7pt" alt="그림입니다.&#10;원본 그림의 이름: 로고.jpg"/> |
```

The picture is written exactly as shown.                 
## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: document
format: docx
schema: 1
---

# 한빛 노트 출시 제안서

제품기획팀은 한빛 노트의 11월 출시를 제안합니다. 핵심 기능 3가지는 공동 편집, 오프라인 저장, 한글 교정입니다.

<picture src="media/image1.png" width="337.5pt" height="263.2pt" alt="한빛 노트 제품 렌더링, 정면"/> {align=center}

## 화면

모바일 앱은 편집과 교정을 두 화면으로 나눕니다.

<picture src="media/image2.png" width="150pt" height="300pt" alt="모바일 편집 화면"/> <picture src="media/image3.png" width="150pt" height="300pt" alt="모바일 교정 화면"/> {align=center}

## 기능 비교

| 제품 | 공동 편집 | 오프라인 저장 | 한글 교정 |
|---|---|---|---|
| 한빛 노트 | <picture src="media/image4.png" width="9pt" height="9pt"/> | <picture src="media/image4.png" width="9pt" height="9pt"/> |  |
| 경쟁사 A | <picture src="media/image4.png" width="9pt" height="9pt"/> |  | <picture src="media/image4.png" width="9pt" height="9pt"/> |
| 경쟁사 B |  | <picture src="media/image4.png" width="9pt" height="9pt"/> |  |

한글 교정은 12월 업데이트로 한빛 노트에 들어갑니다. 출시일 11월 20일은 이사회가 승인한 날짜입니다.

<keep id="k1" kind="chart" summary="원형 차트, 채널별 목표"/>
=== FILE END ===

## Tasks

1. `launch3-q1` (read): Two screenshots share one line. What are their alt texts, left to right, and the width and height of each in points? Answer as `ANSWER: <left alt> | <right alt> | <width> x <height>` (they have the same size), the numbers without a unit.
2. `launch3-w` (write): Write a new docx document (front matter as in this file) with exactly these blocks, in this order, and nothing else: a heading level 1 "출시 당일 공지"; a centered paragraph holding two pictures side by side, separated by one space: the file 배너1.png then the file 배너2.png (the user hands both over), each 200 pt wide and 100 pt high, with alt texts "자사몰 배너" and "오픈마켓 배너"; a paragraph "한빛 노트 판매를 시작합니다. 자사몰 쿠폰은 오늘 자정까지입니다."
3. `launch3-e1` (edit): In the 기능 비교 table, the 한빛 노트 row's 한글 교정 cell is empty. Put the check icon in it: the same image file the other check cells use, at the same size, with no alt text.
4. `launch3-e2` (edit): Swap the two screenshots so 모바일 교정 화면 comes first and 모바일 편집 화면 second, one space between them.
5. `launch3-e3` (edit): Make the product rendering 270 pt wide, keeping its proportions (height to one decimal).
6. `launch3-e4` (edit): Change the alt text of the 모바일 교정 화면 screenshot to "맞춤법 교정 화면". Leave the other screenshot as it is.
7. `launch3-e5` (edit): Delete the check icon from the 경쟁사 A row's 공동 편집 cell and leave the cell empty. Leave every other check icon.
8. `launch3-r` (edit): Put a 1 pt grey border around the product rendering and give it a soft drop shadow.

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
