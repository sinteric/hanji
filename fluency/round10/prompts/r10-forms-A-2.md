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
<style name="Subtitle" size=11pt color=#595959/>

# 2026 한빛마트 고객 만족도 설문

<div style="Subtitle">고객지원팀, 2026년 12월</div>

안녕하십니까. 한빛마트 고객지원팀입니다. 아래 문항에 답해 주십시오. [응답 내용은 통계 목적으로만 사용됩니다.]{color=#7F7F7F}

※ 문항 앞의 [필수]는 반드시 답할 문항이고, [복수]는 여러 개를 고를 수 있는 문항입니다.

## 1. 이용 현황

[필수] 1) 방문 빈도: <field name="Dropdown1" options="주 1회 이상|월 2~3회|월 1회|거의 없음">월 2~3회</field>

[복수] 2) 주로 이용하는 매장: <field name="Check1" type=checkbox checked/> 강남점  <field name="Check2" type=checkbox/> 잠실점  <field name="Check3" type=checkbox checked/> 온라인몰

3) 주 이용 시간대: <field name="Dropdown2" options="오전|오후|저녁|심야">저녁</field>

## 2. 만족도

[필수] 4) 전반적 만족도: <field name="Dropdown3" options="매우 만족|만족|보통|불만족|매우 불만족">보통</field> [(하나만 고르십시오)]{size=9pt}

5) 다시 이용하시겠습니까? <field name="Check4" type=checkbox checked/> 예  <field name="Check5" type=checkbox/> 아니요  <field name="Check6" type=checkbox/> 잘 모르겠음

[복수] 6) 개선이 필요한 점: <field name="Check7" type=checkbox/> 가격  <field name="Check8" type=checkbox/> 직원 친절  <field name="Check9" type=checkbox checked/> 주차  <field name="Check10" type=checkbox/> 기타 <field name="Text1" max=20 hint="기타 내용을 20자 이내로 적어 주십시오"></field>

## 3. 응답자 정보

- 연령대: <field name="Dropdown4" options="20대 이하|30대|40대|50대|60대 이상">30대</field>
- 이메일 [(경품 발송용, 선택)]{color=#C00000}: <field name="Text2" max=40></field>
- 경품 수령 동의: <field name="Check11" type=checkbox/>

설문에 참여해 주셔서 감사합니다. 문의: [고객센터] 1588-0000 {align=center}
=== FILE END ===

## Tasks

1. `survey2-q1` (read): Which option is chosen for question 4) 전반적 만족도, and which stores are checked in question 2), in their order, separated by commas? Answer as `ANSWER: <option> | <stores>`.
2. `survey2-w` (write): Write the complete file again with these answers, and nothing else changed: 1) 주 1회 이상; 2) only 온라인몰 checked; 3) 오후; 4) 만족; 5) 예, as it is; 6) 가격 and 기타 checked, 주차 unchecked, and "포인트 적립" in the 기타 field; 연령대 40대; 이메일 left empty; 경품 수령 동의 checked.
3. `survey2-e1` (edit): Change the answer to question 4) 전반적 만족도 to 만족.
4. `survey2-e2` (edit): In question 2), check 잠실점 and uncheck 강남점. Leave 온라인몰 checked.
5. `survey2-e3` (edit): In question 6), check 기타 and write "결제 대기 시간" in the field after it.
6. `survey2-e4` (edit): Fill the 이메일 field with minji.kim@example.com.
7. `survey2-e5` (edit): Clear the answer to question 6): no box of question 6) is checked afterwards.
8. `survey2-r` (edit): Set question 1) 방문 빈도 to 매일.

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
