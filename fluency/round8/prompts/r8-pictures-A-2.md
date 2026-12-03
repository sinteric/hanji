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
format: hwpx
schema: 1
---

| 보도자료 | <picture src="BinData/image1.jpg" width="112.5pt" height="29.7pt" alt="그림입니다.&#10;원본 그림의 이름: 해수부로고.jpg&#10;원본 그림의 크기: 가로 450pixel, 세로 119pixel"/> |
|---|---|
| 보도시점 | 2026. 5. 7.(목) 14:00 이후 |
| 배포 | 2026. 5. 7.(목) |

# 어업·해운 3개 법안 국회 본회의 통과

해양수산부(장관 황종우)는 「지속가능한 연근해어업 발전법안」 등 2개 제정법률안과 「해운법 일부개정법률안」이 5월 7일(목) 국회 본회의를 통과했다고 밝혔다.

연근해어업 법안은 어업인 지원과 자원 관리를 함께 담았다. 어업인 지원은 소득 보전과 안전 장비 보급이 중심이다.

<picture src="BinData/image3.png" width="255pt" height="170pt" alt="그림입니다.&#10;원본 그림의 이름: 현장사진.png&#10;원본 그림의 크기: 가로 1020pixel, 세로 680pixel"/> {align=center}

<div style="사진 설명">어업인 간담회 현장 (5월 4일, 통영)</div>

해운법 개정안은 연안 여객선 운항 안정성을 높이기 위한 것이다. 시행은 공포 후 6개월이다.

- 연근해어업 법안: 공포 후 1년 시행
- 북극항로 법안: 공포 후 6개월 시행

<keep id="k1" kind="shape" summary="사각형, 문의처 안내"/>

<picture src="BinData/image2.bmp" width="481.9pt" height="43.3pt"/>
=== FILE END ===

## Tasks

1. `press2-q1` (read): The photo in the middle of the release carries Hancom's automatic description. What original file name does that description give, and what are the photo's width and height in points? Answer as `ANSWER: <file name> | <width> x <height>`, the numbers without a unit.
2. `press2-w` (write): Write a new hwpx document (front matter as in this file, format hwpx) with exactly these blocks, in this order, and nothing else: a heading level 1 "현장 점검 결과"; a paragraph "5월 4일 통영 어업인 간담회에서 안전 장비 보급 현황을 점검했다."; a centered paragraph holding only the picture from the file 점검사진.jpg (the user hands it over), 240 pt wide and 180 pt high, whose alt text is two lines: "점검 현장" then "2026년 5월 4일"; a paragraph "후속 점검은 6월에 한다."
3. `press2-e1` (edit): At the very end of the paragraph that begins 연근해어업 법안은 어업인, right after its last period, add the picture from the file 체크.png (the user hands it over), 12 pt wide and 12 pt high, with no alt text.
4. `press2-e2` (edit): Move the strip picture at the bottom of the file (the last line) so it is the first thing in the paragraph that begins 해양수산부(장관 황종우)는, before that text. Its old line goes away.
5. `press2-e3` (edit): Make the 현장 photo 340 pt wide, keeping its proportions (height to one decimal).
6. `press2-e4` (edit): Replace the description of the logo in the header table with "해양수산부 로고".
7. `press2-e5` (edit): Delete the logo from the header table and leave its cell empty. Keep the rest of the table.
8. `press2-r` (edit): Make the 현장 photo float on the right of the page with the text wrapping around it (square wrap), 20 mm from the right margin.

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
