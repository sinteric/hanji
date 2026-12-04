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

<format default font="맑은 고딕" size=10pt color=tx1/>

<sheet name="일정" range="A1:D9">

<format range="A1" size=14pt bold/>
<format range="A3:D3" fill=accent1+80% bold/>

<table name="Schedule" range="A3:D9">
| column | type | format | formula |
|---|---|---|---|
| 시간 | text | General |  |
| 세션 | text | General |  |
| 연사 | text | General |  |
| 장소 | text | General |  |
</table>

<picture name="약도" anchor="F3:K16" src="media/image1.png" crop="8 0 8 4" alt="행사장 약도, 2층 [B홀]"/>

<shape name="안내" anchor="F18:K19">장소는 변경될 수 있습니다.</shape>

</sheet>

<sheet name="참가자" range="A1:B6">

<table name="Attendees" range="A1:B6">
| column | type | format | formula |
|---|---|---|---|
| 소속 | text | General |  |
| 인원 | number | #,##0 |  |
</table>

<chart name="차트 1" anchor="D2:J16" type=pie title="소속별 참가자" categories=참가자!$A$2:$A$6 series="참가자!B1: 참가자!$B$2:$B$6"/>

</sheet>

<sheet name="홍보" range="A1">

<format range="A1" size=14pt bold/>

<picture name="포스터" anchor="A2:D18" src="media/image2.jpeg" alt="2026 개발자 행사 &quot;함께 짓다&quot; 포스터"/>

<picture name="연사 사진" anchor="F2:H8" src="media/image3.png" mask="ellipse" alt="기조연설 이서연 대표"/>

<picture name="그림 7" anchor="F10:L13" src="media/image4.png" alt="상단 배너"/>

<picture name="로고" anchor="J2:K4" src="media/image6.gif" alt="행사 로고"/>

<keep id="k1" kind="picture" summary="그룹: 새 약도와 안내 화살표"/>

<shape name="문구" anchor="A20:D21">포스터는 인쇄용 원본입니다.</shape>

</sheet>

<sheet name="예산" range="A1:C7">

<table name="Budget" range="A1:C7">
| column | type | format | formula |
|---|---|---|---|
| 항목 | text | General |  |
| 금액 | number | #,##0 |  |
| 비고 | text | General |  |
</table>

</sheet>

<data table="Schedule">
| row | 시간 | 세션 | 연사 | 장소 |
|---|---|---|---|---|
| 4 | 09:30 | 등록 |  | 로비 |
| 5 | 10:00 | 기조연설 | 이서연 | B홀 |
| 6 | 11:00 | 데이터 플랫폼 | 김도윤 | B홀 |
| 7 | 13:00 | 점심 |  | 라운지 |
| 8 | 14:00 | 보안 실무 | 정하린 | C홀 |
| 9 | 15:30 | 패널 토론 | 연사 전원 | B홀 |
</data>

<data table="Attendees">
| row | 소속 | 인원 |
|---|---|---|
| 2 | 기업 | 182 |
| 3 | 스타트업 | 96 |
| 4 | 학교 | 54 |
| 5 | 공공 | 31 |
| 6 | 개인 | 47 |
</data>

<data table="Budget">
| row | 항목 | 금액 | 비고 |
|---|---|---|---|
| 2 | 대관 | 12,000,000 |  |
| 3 | 케이터링 | 8,400,000 | 320인분 |
| 4 | 인쇄물 | 1,900,000 |  |
| 5 | 연사 사례비 | 4,500,000 |  |
| 6 | 홍보 | 3,200,000 | SNS 광고 |
| 7 | 예비비 | 2,000,000 |  |
</data>
=== FILE END ===

## The file's images

The images this file holds. A picture's `src` names one of them:

- `media/image1.png`
- `media/image2.jpeg`
- `media/image3.png`
- `media/image4.png`
- `media/image5.png`
- `media/image6.gif`

## Tasks

1. `event2-q1` (read): What is the alt text of the picture 연사 사진, and which image does it show? Answer as `ANSWER: <alt text> | <src>`.
2. `event2-w` (write): The 예산 sheet has no drawings yet. After its table, add in this order: a shape named 메모 anchored at F2:I4 with the text 예산은 이사회 승인 전입니다.; a shape named 승인 anchored at F6:I7 with the text 승인: 기획팀; then a picture named 행사 로고 anchored at F9:G12, showing the same image as the 로고 picture on the 홍보 sheet, with the alt text 행사 로고. No crop and no mask.
3. `event2-e1` (edit): Crop the picture 포스터: cut 10% off its top and 5% off its bottom, nothing off its sides.
4. `event2-e2` (edit): Rename the picture 그림 7 to 행사 배너.
5. `event2-e3` (edit): Remove the crop from 약도, so that the whole image shows.
6. `event2-e4` (edit): Cut 연사 사진 to a rounded rectangle (the preset roundRect) instead of an ellipse.
7. `event2-e5` (edit): Make 약도 show the image media/image5.png instead, keeping its crop and its alt text.
8. `event2-r` (edit): Put the 로고 image inside the 소속별 참가자 chart on the 참가자 sheet, as a picture in the chart's top-right corner that moves and resizes with the chart.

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
