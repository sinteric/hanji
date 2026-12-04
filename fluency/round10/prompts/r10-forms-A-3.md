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

<div style="Subtitle">주식회사 한빛상사 구매팀</div>

# 물품 구매 주문서

주문번호: <field name="OrderNo" disabled>PO-2026-1204</field> [(자동 부여)]{size=9pt color=#7F7F7F}

발주일: <field name="OrderDate" type=date format="yyyy-MM-dd">2026-12-04</field>   납기일: <field name="DueDate" type=date format="yyyy-MM-dd" hint="발주일로부터 14일 이내"></field>

## 공급자

| {fill=#F2F2F2} 항목 | {fill=#F2F2F2} 내용 |
|---|---|
| 상호 | <field name="Supplier" max=30>(주)다온물산</field> |
| 사업자등록번호 | <field name="BizNo" type=number max=10 hint="숫자 10자리, - 없이"></field> |
| 담당자 영문명 | <field name="ContactEn" max=30 format="UPPERCASE"></field> |

## 주문 내역

| {fill=#F2F2F2} 품목 | {fill=#F2F2F2} 수량 | {fill=#F2F2F2} 단가(원) | {fill=#F2F2F2} 금액(원) |
|---|---|---|---|
| 복사용지 A4 (2,500매) | <field name="Qty1" type=number max=4>20</field> | <field name="Price1" type=number format="#,##0">25,000</field> | <field name="Amount1" type=number format="#,##0" disabled>500,000</field> |
| 토너 카트리지 [검정] | <field name="Qty2" type=number max=4></field> | <field name="Price2" type=number format="#,##0">89,000</field> | <field name="Amount2" type=number format="#,##0" disabled></field> |
| {fill=#F2F2F2} 합계 ||| <field name="Total" type=number format="#,##0" disabled>500,000</field> |

[※ 금액과 합계는 수량과 단가로 Word가 계산합니다.]{size=9pt color=#7F7F7F}

## 조건

- 결제 조건: <field name="Payment" options="현금|어음 30일|어음 60일">현금</field>
- 배송지 [(본사 외 지역은 별도 협의)]{color=#C00000}: <field name="ShipTo" max=40></field>
- 부가세 포함 <field name="VatIncl" type=checkbox checked/>  운송 보험 <field name="Insurance" type=checkbox/>

납기가 늦어지면 [계약 조건 제7조]에 따라 지체상금을 부과합니다.

발주 담당: <field name="Buyer" disabled>박서준</field>   팀장 승인: <field name="Approved" type=checkbox disabled/>
=== FILE END ===

## Tasks

1. `order3-q1` (read): What is the most characters the 사업자등록번호 field takes, and which options does 결제 조건 offer, in order, separated by commas? Answer as `ANSWER: <max> | <options>`.
2. `order3-w` (write): Write the complete file again with the order completed, and nothing else changed: 납기일 2026-12-18; 사업자등록번호 1248100998; 담당자 영문명 lee sora; 토너 카트리지 수량 5; 결제 조건 어음 60일; 배송지 경기도 성남시 분당구 판교역로 166; 운송 보험 checked. Leave the 금액 and 합계 fields as they are.
3. `order3-e1` (edit): Set 납기일 to 2026-12-18 and the 토너 카트리지 수량 to 3. Leave the 금액 and 합계 fields as they are.
4. `order3-e2` (edit): Fill the 사업자등록번호 field with 1248100998 and the 담당자 영문명 field with kim dawon.
5. `order3-e3` (edit): Change 결제 조건 to 어음 30일.
6. `order3-e4` (edit): Check 운송 보험 and uncheck 부가세 포함.
7. `order3-e5` (edit): Change the 토너 카트리지 단가 to 92,000. Leave the 금액 and 합계 fields as they are.
8. `order3-r` (edit): Change the 주문번호 to PO-2026-1299.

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
