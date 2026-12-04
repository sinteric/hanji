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

<sheet name="조직" range="A1:D8">

<table name="Staff" range="A1:D8">
| column | type | format | formula |
|---|---|---|---|
| 이름 | text | General |  |
| 직책 | text | General |  |
| 부서 | text | General |  |
| 내선 | text | @ |  |
</table>

<picture name="대표" anchor="F2:G6" src="media/image1.png" crop="0 0 0 10" mask="ellipse" alt="김민준 대표"/>

<picture name="그림 3" anchor="F8:G12" src="media/image2.png" mask="ellipse" alt="박지현 부사장"/>

<picture name="그림 4" anchor="I8:J12" src="media/image3.png" mask="ellipse" alt="최우진 팀장, &quot;2026 사보&quot; 사진"/>

<shape name="조직도 안내" anchor="F14:J15">사진은 인사팀이 관리합니다.</shape>

</sheet>

<sheet name="현황" range="A1:B6">

<table name="Headcount" range="A1:B6">
| column | type | format | formula |
|---|---|---|---|
| 부서 | text | General |  |
| 인원 | number | 0 |  |
</table>

<chart name="차트 2" anchor="D2:J15" type=bar title="부서별 인원" categories=현황!$A$2:$A$6 series="현황!B1: 현황!$B$2:$B$6"/>

</sheet>

<sheet name="사무실" range="A1">

<format range="A1" size=14pt bold/>

<picture name="평면도" anchor="A2:F20" src="media/image4.jpeg" crop="10 0 0 8" alt="3층 평면도"/>

<picture name="사옥" anchor="H11:K18" src="media/image5.jpeg" alt="사옥 외관"/>

<shape name="범례" anchor="A22:F23">파란색: 회의실, 회색: 공용 공간</shape>

<picture name="그림 6" anchor="M2:N5" src="media/image6.png" alt="사내 와이파이 QR 코드"/>

</sheet>

<data table="Staff">
| row | 이름 | 직책 | 부서 | 내선 |
|---|---|---|---|---|
| 2 | 김민준 | 대표 | 경영 | 100 |
| 3 | 박지현 | 부사장 | 경영 | 101 |
| 4 | 최우진 | 팀장 | 개발 | 210 |
| 5 | 이수아 | 팀장 | 영업 | 310 |
| 6 | 한도윤 | 책임 | 개발 | 214 |
| 7 | 오서진 | 선임 | 영업 | 318 |
| 8 | 윤하은 | 사원 | 인사 | 402 |
</data>

<data table="Headcount">
| row | 부서 | 인원 |
|---|---|---|
| 2 | 경영 | 4 |
| 3 | 개발 | 23 |
| 4 | 영업 | 11 |
| 5 | 인사 | 3 |
| 6 | 재무 | 5 |
</data>
=== FILE END ===

## The file's images

The images this file holds. A picture's `src` names one of them:

- `media/image1.png`
- `media/image2.png`
- `media/image3.png`
- `media/image4.jpeg`
- `media/image5.jpeg`
- `media/image6.png`

## Tasks

1. `staff3-q1` (read): Which picture covers cell J10 on the 조직 sheet, and what is its alt text? Answer as `ANSWER: <picture name> | <alt text>`.
2. `staff3-w` (write): On the 사무실 sheet, add a new picture right after 사옥: named 외관 확대, anchored at H2:K9, showing the same image as 사옥, with 5% cut off its left and 5% off its right (nothing off its top and bottom), no mask and no alt text.
3. `staff3-e1` (edit): Change the crop of 평면도 so that 12.5% is cut off its left instead of 10%, keeping the other edges as they are.
4. `staff3-e2` (edit): Remove the alt text of the QR code picture, 그림 6, so that it has none.
5. `staff3-e3` (edit): Move 대표 so that it covers columns I to J on the same rows, its size in cells unchanged.
6. `staff3-e4` (edit): Delete the picture of 박지현 부사장.
7. `staff3-e5` (edit): Rename 그림 4 to 최우진 팀장 사진.
8. `staff3-r` (edit): On the 사무실 sheet, add a picture of the image at https://hanbit.example.com/img/map.png, anchored at M8:P14.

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
