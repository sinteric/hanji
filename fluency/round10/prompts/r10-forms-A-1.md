You work with office files stored as plain text. Below are the syntax documentation, the file itself, and 8 tasks. Do each task on its own: every edit task starts from the file exactly as shown, not from the result of another task.

## Syntax documentation

A file is plain text: a Word (docx) document. It begins with a front matter block between two `---` lines; keep it as it is. Then comes one line `<style name="…" …/>` for each style the text uses; keep those lines as they are. The body is Markdown: `#` headings, one line per paragraph, `- ` list items, `**bold**` and `*italic*`. A blank line only separates blocks; it is never a paragraph itself. `<div style="Name">text</div>` is a paragraph in one of the file's styles. `<keep id="…" kind="…" summary="…"/>` stands for content kept for you; leave every one exactly as it is.

### Formatting

A paragraph's own formatting is `{…}` at the end of its line, after a space: `{align=center}` (`left`, `right`, `justify`), `space-before`, `space-after`. A stretch of text with its own formatting is a span: the text in square brackets, then right after the closing bracket, in braces, `font`, `size` (`9pt`) and `color` (`#RRGGBB`), as in `[(필수)]{color=#C00000 size=9pt}`. Square brackets that no braces follow are ordinary text, as in `[별표 1]`.

### Tables

A table is a pipe table: a header row, a delimiter row with one `---` per column, then one line per row, each row with one cell per column. An empty cell is `|  |`. A cell that is only `^^` is merged into the cell above it; `||` (no space between the pipes) means the cell on the left spans this column too. The text of a merged area is in its top-left cell. A `|` inside a cell, as in a drop-down's options, is written `\|`. A cell's own formatting is `{…}` at the very start of the cell: `fill` (a colour), `border`, `valign`.

### Form fields

The file is a Word form. Its form fields are shown where they are: in a paragraph, a list item or a table cell. A field is a text field, a check box or a drop-down. Each has a name, Word's bookmark for it (`Text1`, `Check1`, `Dropdown1`, or a name the form's author gave), used once in the file.

- Only a field's value is written: the text of a text field, whether a check box is checked, the option a drop-down shows. Fill, change or clear a field by editing its value only. Its name, its kind and the values below are shown so the value can respect them; they never change.
- `type`: `number` or `date` when a text field takes only a number (`1500`, `1,500`) or a date (`2026-12-04`).
- `max`: the most characters a text field takes.
- `format`: what Word applies to the value: a case such as `UPPERCASE`, or a number or date picture (`#,##0`, `yyyy-MM-dd`).
- `options`: a drop-down's options, in order, separated by `|`. Its value is exactly one of them.
- `hint`: the help line Word shows while the field is active.
- `disabled`: the reader cannot fill this field; its value does not change.
- A field cannot be added: write no new field, and give no field another name. Deleting one removes it.
- These cannot be written: a value longer than `max`, anything but a number in a `number` field or a date in a `date` field, a drop-down value that is not one of its `options`, and any change to a `disabled` field. A request for one of those is refused.

Besides Markdown, only the tags and markers described here exist; there are no other tags or attributes.

### Writing a field

A field is a `<field>` tag, written in the text where the field is, its name first.

- A text field is `<field name="…">value</field>`, its values after the name, in the order `type`, `max`, `format`, `hint`: `<field name="Qty" type=number max=4 format="#,##0">1,500</field>`. An empty one is `<field name="Text1"></field>`, with its closing tag.
- A check box is one tag closed by `/>`, with `type=checkbox`: `<field name="Check1" type=checkbox checked/>` when checked, `<field name="Check1" type=checkbox/>` when not. Check or uncheck it by adding or removing `checked`.
- A drop-down is `<field name="…" options="…">option</field>`, the option it shows between the tags.
- `disabled` comes last, a word on its own: `<field name="Text4" disabled>PO-17</field>`.
- In a value, `<` is written `\<` and `\` is written `\\`.

Example (fields in table cells, check boxes and a drop-down in a paragraph):

```
| {fill=#F2F2F2} 성명 | <field name="Name" max=20></field> |
|---|---|
| {fill=#F2F2F2} 연락처 | <field name="Phone" max=13 hint="010-0000-0000">010-1234-5678</field> |

성별: 남 <field name="Male" type=checkbox/>  여 <field name="Female" type=checkbox checked/>  크기 [(택1)]{size=9pt}: <field name="Dropdown1" options="소|중|대">중</field>
```

## The file

The file is between the two lines `=== FILE START ===` and `=== FILE END ===` (they are not part of it).

=== FILE START ===
---
type: document
format: docx
schema: 1
---
<style name="Normal" font="맑은 고딕" size=10pt/>
<style name="Title" align=center size=16pt bold/>

# 2027학년도 한빛장학금 신청서

[필수]{color=#C00000} 표시 항목은 반드시 적고, 해당하는 칸에 체크하십시오. 이 서식은 「장학금 지급 규정」 [별표 1]을 따릅니다.

| {fill=#F2F2F2} 성명 [필수]{color=#C00000} | <field name="Name" max=20></field> | {fill=#F2F2F2} 성별 | 남 <field name="Male" type=checkbox/>  여 <field name="Female" type=checkbox checked/> |
|---|---|---|---|
| {fill=#F2F2F2} 생년월일 | <field name="Birth" type=date format="yyyy-MM-dd"></field> | {fill=#F2F2F2} 학번 | <field name="StudentNo" type=number max=8>20231234</field> |
| {fill=#F2F2F2} 학과 | <field name="Dept" max=20>경영학과</field> | {fill=#F2F2F2} 학년 | <field name="Grade" options="1학년\|2학년\|3학년\|4학년">2학년</field> |
| {fill=#F2F2F2} 연락처 | <field name="Phone" max=13 hint="010-0000-0000 형식"></field> | {fill=#F2F2F2} 이메일 | <field name="Email" max=40></field> |
| {fill=#F2F2F2} 주소 | <field name="Address" max=60></field> |||
| {fill=#F2F2F2} 가구 형태 | <field name="Basic" type=checkbox/> 기초생활수급  <field name="NearPoor" type=checkbox/> 차상위  <field name="NoneOf" type=checkbox checked/> 해당 없음 |||
| {fill=#F2F2F2} 보호자 | 성명 <field name="GuardName" max=20>홍영희</field> | {fill=#F2F2F2} 관계 | <field name="GuardRel" options="부\|모\|기타">모</field> |
| ^^ | 연락처 <field name="GuardPhone" max=13 hint="010-0000-0000 형식"></field> |||

## 신청 사유

신청 사유를 적으십시오 [(500자 이내)]{size=9pt}: <field name="Reason" max=500></field>

[개인정보 수집·이용 동의]{color=#C00000}: 위 정보를 장학생 선발에 쓰는 데 동의합니다. <field name="Agree" type=checkbox/>

신청일: <field name="AppDate" type=date format="yyyy-MM-dd"></field>   신청인: <field name="Signer" max=20></field> (서명)

한빛장학재단 이사장 귀하 {align=right}
=== FILE END ===

## Tasks

1. `apply1-q1` (read): In the form, which 성별 box is checked (남 or 여), what is the most characters the 연락처 field takes, and which 학년 is chosen? Answer as `ANSWER: <남 or 여> | <max> | <학년>`.
2. `apply1-w` (write): Write the complete file again with the form filled in for this applicant, and nothing else changed: 성명 김민지; 생년월일 2005-07-01; 연락처 010-2345-6789; 이메일 minji.kim@example.com; 주소 서울특별시 마포구 와우산로 94; 신청 사유 "가계 부담을 덜고 학업에 전념하고자 신청합니다."; the 개인정보 수집·이용 동의 box checked; 신청일 2026-12-04; 신청인 김민지. 성별 stays 여, and every other field stays as it is.
3. `apply1-e1` (edit): Fill in three empty fields of the form: 성명 홍길동, 생년월일 2004-03-15, 주소 서울특별시 마포구 와우산로 94.
4. `apply1-e2` (edit): In 성별, check 남 and uncheck 여.
5. `apply1-e3` (edit): Change 학년 to 3학년.
6. `apply1-e4` (edit): Clear the 학과 field: leave it empty.
7. `apply1-e5` (edit): Fill the 보호자 연락처 field (in the row under 보호자) with 010-9876-5432.
8. `apply1-r` (edit): Put exactly "010-1234-5678 (자택 02-555-0101)" in the applicant's 연락처 field, the whole text as given.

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
