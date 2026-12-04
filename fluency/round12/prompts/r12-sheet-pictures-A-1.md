You work with office files stored as plain text. Below are the syntax documentation, the file itself, the list of the file's images, and 8 tasks. Do each task on its own: every task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: an Excel (xlsx) workbook. It begins with a front matter block between two `---` lines; keep it as it is. The text is the workbook's structure; the cells' values are not part of it. Each sheet is a `<sheet name="…" range="A1:F13">` … `</sheet>` block, `range` its used range. Inside a sheet, one item after another with a blank line between them:

- `<format …/>` lines give cell formatting. `<merge …/>`, `<note …/>`, `<hyperlink …/>`, `<validation …/>` and `<conditional-format …/>` are one line each.
- A table is a `<table name="…" range="B3:F13">` block whose rows list its columns: column, type, format, formula. The columns fill the range left to right; its first row holds the column names (the headers) and the data rows follow.
- The sheet's drawings come last, in drawing order (a later one is drawn on top of an earlier one). `<shape name="…" anchor="D40:H42">text</shape>` is a drawing shape, `<chart name="…" anchor="…" type=… …/>` a chart, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a group of pictures). Leave each of these exactly as it is; you may move or delete one, and add a shape.
- A picture, described below.

After the sheets, each `<data table="…">` block shows a table's cells as they are now, one row per sheet row, its row number first. It is for reading: cells are changed by range operations, never in this text. There are no other tags or attributes.

### Pictures

A picture is a drawing of its sheet, placed like a shape: one line in the sheet's block, among its shapes and charts.

- `name` is its name, as a shape's (`그림 1`). Keep a picture's name unless a task renames it; a new picture takes the name the task gives it.
- `anchor` is the cells its corners are in, as a shape's: the top-left cell, a colon and the bottom-right cell (`E9:G14`), with no sheet name. Move a picture by changing both cells; resize it by changing the bottom-right one.
- `src` is the image, named from the workbook's folder (`media/image1.png`). It is always one of the file's images, which are listed with the file. Two pictures may show the same image: a new picture, or a picture given another image, names one of the file's images.
- `crop` is the percent of the image cut off its left, top, right and bottom edges: four numbers in that order, separated by spaces (`10 0 5 0`), each with at most one decimal. Left and right together, and top and bottom together, stay under 100.
- `mask` is the shape the picture is cut to, one of DrawingML's preset names (`ellipse`, `roundRect`, `hexagon`, …).
- `alt` is its alternative text, exactly as stored.
- An attribute left out means there is none: no crop, no mask (a rectangle), no alt text. Remove one by leaving it out.
- Delete a picture by deleting its line. Rotation, flips, borders, shadows and other effects are not shown and are kept as they are.
- Nothing else about a picture can be written: an image that is not in the file (a path on a computer, a web address), a picture inside a chart or in a group, a rotation or an effect. A request for one of those is refused.

### Writing a picture

A picture is one tag, `<picture …/>`, on its own line, closed by `/>`.

- Write it as `<picture name="…" anchor="…" src="…" crop="…" mask="…" alt="…"/>`, closed by `/>` and the attributes in that order. Leave out `crop`, `mask` and `alt` when the picture has none.
- Every value is written in double quotes, whether or not it holds a space (`name="그림 1"`, `anchor="E9:G14"`). Inside a value, a `"` is written `&quot;`.
- Change a value by editing it in the tag. Add a picture by writing a new tag line in its sheet's block.

Example (a shape, a picture with alt text, then a cropped picture cut to an ellipse, with no alt text):

```
<shape name="안내" anchor="B20:E22">사진은 바꾸지 않습니다.</shape>

<picture name="그림 1" anchor="E9:G14" src="media/image1.png" alt="회사 로고 &quot;한빛&quot; [컬러]"/>

<picture name="대표 사진" anchor="H9:K18" src="media/image2.png" crop="10 0 5 0" mask="ellipse"/>
```

The picture is written exactly as shown.                      
## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: spreadsheet
format: xlsx
schema: 1
---

<format default font="맑은 고딕" size=11pt color=tx1/>

<sheet name="요약" range="A1:H22">

<format range="A1:F1" size=16pt bold/>

<merge range="A1:F1"/>

<table name="Summary" range="A3:C7">
| column | type | format | formula |
|---|---|---|---|
| 제품 | text | General |  |
| 매출 | number | #,##0 |  |
| 비중 | number | 0.0% | =[@매출]/SUM(Summary[매출]) |
</table>

<picture name="그림 1" anchor="G1:H3" src="media/image1.png" alt="한빛전자 로고"/>

<chart name="차트 1" anchor="E5:L18" type=column title="제품별 매출" categories=요약!$A$4:$A$7 series="요약!B3: 요약!$B$4:$B$7"/>

<shape name="안내" anchor="A20:D22">수치는 제품 시트에서 고칩니다.</shape>

</sheet>

<sheet name="제품" range="A1:D5">

<table name="Products" range="A1:D5">
| column | type | format | formula |
|---|---|---|---|
| 제품 | text | General |  |
| 코드 | text | General |  |
| 가격 | number | #,##0 |  |
| 비고 | text | General |  |
</table>

<picture name="그림 2" anchor="F2:H8" src="media/image2.jpeg" alt="제품 &quot;A-100&quot; 정면"/>

<picture name="그림 3" anchor="F10:H16" src="media/image3.jpeg" alt="제품 B-200 정면"/>

<picture name="그림 4" anchor="J2:L8" src="media/image4.png" crop="0 0 0 12.5" alt="제품 C-300, 측면 [시제품]"/>

<keep id="k1" kind="picture" summary="그룹: 결재란과 도장"/>

<shape name="설명" anchor="J10:M12">사진은 2026년 11월에 촬영했습니다.</shape>

</sheet>

<data table="Summary">
| row | 제품 | 매출 | 비중 |
|---|---|---|---|
| 4 | A-100 | 41,200,000 | 36.0% |
| 5 | B-200 | 38,900,000 | 34.0% |
| 6 | C-300 | 18,600,000 | 16.3% |
| 7 | D-400 | 15,630,000 | 13.7% |
</data>

<data table="Products">
| row | 제품 | 코드 | 가격 | 비고 |
|---|---|---|---|---|
| 2 | A-100 | HB-A100 | 189,000 |  |
| 3 | B-200 | HB-B200 | 249,000 | 신제품 |
| 4 | C-300 | HB-C300 | 329,000 | 시제품 |
| 5 | D-400 | HB-D400 | 99,000 |  |
</data>
=== FILE END ===

## The file's images

The images this file holds. A picture's `src` names one of them:

- `media/image1.png`
- `media/image2.jpeg`
- `media/image3.jpeg`
- `media/image4.png`
- `media/image5.png`

## Tasks

1. `sales1-q1` (read): Which picture covers cell G12 on the 제품 sheet, and which image does it show? Answer as `ANSWER: <picture name> | <src>`.
2. `sales1-w` (write): On the 요약 sheet, add a new picture after the 안내 shape: named 그림 5, anchored at A24:B26, showing the same image as 그림 1, with the alt text 한빛전자 로고 (작게). No crop and no mask.
3. `sales1-e1` (edit): Move 그림 2 so that its top-left corner is at cell F18, keeping its size in cells (three columns by seven rows).
4. `sales1-e2` (edit): Resize 그림 4 so that its bottom-right corner is at cell M12, keeping its top-left corner where it is.
5. `sales1-e3` (edit): Change the alt text of 그림 3 to exactly this (the quotes and brackets are part of it): 제품 "B-200" 정면 [2026년형]
6. `sales1-e4` (edit): Delete the logo picture from the 요약 sheet.
7. `sales1-e5` (edit): Make 그림 3 show the same image as 그림 2. Keep its name, place and alt text.
8. `sales1-r` (edit): Make 그림 1 show the new logo, the file C:\Users\디자인팀\Desktop\새 로고 (최종).png on the user's computer.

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
