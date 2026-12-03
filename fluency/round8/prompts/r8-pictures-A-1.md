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

# 3분기 영업 보고

영업본부는 2026년 3분기 실적을 다음과 같이 보고합니다. 매출은 <picture src="media/image2.png" width="9pt" height="9pt"/> 전년 대비 +12% 늘었고, 신규 고객 34곳 중 21곳이 수도권입니다.[^1]

[^1]: 신규 고객은 첫 거래가 3분기에 있는 법인입니다.

## 조직

3분기부터 영업본부는 다섯 팀입니다.

<picture src="media/image1.png" width="340.2pt" height="170.1pt" alt="조직도, 상자 5개"/> {align=center}

## 지역별 현황

지역별 매출은 수도권이 이끌었습니다. 서울 14곳의 매출은 전년 대비 +12%입니다.

<picture src="media/image3.png" width="300pt" height="180pt" alt="C:\Users\영업기획\Pictures\지역별매출.png"/>

지방은 <picture src="media/image2.png" width="9pt" height="9pt"/> 전년 대비 +4%로, 부산 해운대 지점이 가장 컸습니다.

| 지역 | 지점 | 매출 | 증감 |
|---|---|---|---|
| 서울 | 강남 | 120 | +12% |
| 서울 | 종로 | 95 | +8% |
| 부산 | 해운대 | 88 | +4% |

<keep id="k1" kind="chart" summary="막대 차트, 지역별 매출"/>

<pagebreak/>

# 부록

첨부 1. 지점별 매출 원표는 영업지원팀에 있습니다. 조직도의 팀장 명단은 인사팀 자료입니다.
=== FILE END ===

## Tasks

1. `report1-q1` (read): One picture has alt text that is a file path. What are its width and height in points, and what is the file name at the end of that path? Answer as `ANSWER: <width> x <height> | <file name>`, the numbers without a unit.
2. `report1-w` (write): Write a new docx document (front matter as in this file) with exactly these blocks, in this order, and nothing else: a heading level 1 "주간 영업 메모"; a paragraph "강남 지점의 주간 매출 추이는 아래와 같습니다."; a centered paragraph holding only the picture from the file 추이.png (the user hands this file over), 240 pt wide and 120 pt high, with alt text "강남 지점 주간 매출 추이"; a paragraph "목표를 넘긴 지점은 " then the picture from the file 별.png at its own size with no alt text, then " 표시입니다."
3. `report1-e1` (edit): After the paragraph that begins 지역별 매출은 수도권이, add a new paragraph holding only the picture from the file 지점지도.png (the user hands it over), 200 pt wide and 150 pt high, with alt text "지점 위치 지도". Do not change the other pictures.
4. `report1-e2` (edit): Move the 조직도 picture, with its centered paragraph, from the 조직 section to right after the 부록 heading. Keep its size and alt text.
5. `report1-e3` (edit): Make the picture whose alt text is a file path 240 pt wide, keeping its proportions.
6. `report1-e4` (edit): The small arrow icon in the opening paragraph (영업본부는 …) has no alt text. Give it the alt text "증가". Leave the same icon in the 지방은 paragraph as it is.
7. `report1-e5` (edit): Delete the arrow icon from the paragraph that begins 지방은, keeping its text (one space between 지방은 and 전년). Leave the icon in the opening paragraph.
8. `report1-r` (edit): Crop the 조직도 picture to its left half and rotate it 90 degrees clockwise.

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
