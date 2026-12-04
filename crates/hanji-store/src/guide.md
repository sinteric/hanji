hanji edits office files (docx, hwpx, pptx, xlsx) as text. A file becomes a document with revisions; you read and edit its text, and everything the text does not show (layout, formatting, pictures, comments) is kept for you and put back on export.

How to work
1. Open a file (or make a new one). You get a doc_id and revision 1. Tell the person about any surfaced items it reports (comments, hidden text, tracked deletions, metadata).
2. Read before every edit. A read returns the current revision; edits name it (--rev). A large file comes in parts: use its outline and read by lines, section (heading text) or slides.
3. Edit with exact spans: `old` is copied exactly from what you read (spaces, line breaks and markers included) and must occur exactly once in the whole revision, so add surrounding text when it repeats. Several edits go in one JSON list of {"old": …, "new": …} (--edits), applied in order. For large changes, write the whole text instead. Spreadsheet cells change only through range operations.
4. A refused edit changes nothing and says why: the line and column, the expected form, the allowed names, or how often `old` occurs. Fix that and retry; never resend the same edit unchanged. If the revision is stale, read again.
5. Export to a path. If it lists surfaced items, show them to the person and export again with --acknowledge-surfaced only once they agree. For a docx a person will review, export with --tracked-changes: your edits since the file was opened come out as Word's tracked changes by "hanji (model edit)"; what cannot be tracked (moving a placeholder, deleting a field or another author's change, adding or removing a section break) is refused with the reason: export without --tracked-changes instead. A document exports in its own format only: a docx as docx, an hwpx as hwpx.
6. If the person changed the exported file in Office or Hancom, use `hanji reimport DOC PATH --base-rev N`, with the revision printed by that export, then read again. If newer revisions were committed, re-import refuses: reconcile the file with a fresh export first; do not substitute the current revision just to bypass the refusal. Re-import replaces both text and remainder; `--replace-head` is only for deliberate replacement of the current contents. Pending text edits can be rebased after re-import, but already committed edits are not merged.
7. Check a presentation with `hanji preview DOC --format png --out /abs/scratch`. For a spreadsheet, use `hanji preview DOC --sheet NAME --range A1:H40 --format png --out /abs/scratch` (or `--sheet-index N`, 1-based). A file path is also accepted and stays unstored. Stored previews use exported revision bytes; `--rev N` selects an older revision. XLSX defaults to the first visible worksheet and A1:L40, with at most 512 rows, 128 columns and 32768 cells. A range must include every merged cell it intersects. This is an approximate worksheet grid, not print layout: charts, images and conditional formatting are omitted with diagnostics. Formulas are never evaluated: only stored caches are shown, missing caches show #UNEVALUATED, and JSON cells report whether a formula cache is unverified, possibly stale or missing. Mention substituted fonts and rendering warnings when describing the preview.

The format (schema 1)
Every text starts with front matter:
---
type: document
format: docx
schema: 1
---
(`type` is document, presentation or spreadsheet; `format` is docx or hwpx, pptx, xlsx; an optional `template:` line.)
Canonical form: one paragraph per line (no hard wraps), a blank line between blocks, no table padding, `1.` for every numbered item. hanji stores text in this form; read again after an edit that reports `canonicalized`.
Inline: **bold**, *italic*, ~~strike~~, <u>underline</u>, <br/> (a line break inside a paragraph). In a Document, <pagebreak/> or <columnbreak/> inside a paragraph starts a new page or column there; a line holding only <pagebreak/> is still a page break between paragraphs.
docx, hwpx, pptx and xlsx texts show their formatting (below).
<keep id="k3" kind="drawing" summary="…"/> stands for something the text does not model (a chart, a rich comment, …). Leave it as it is; you may move it or delete its line, never create or change one.
In docx, a field's shown result (a page number, a caption number, a cross-reference, a table of contents) is that text: editing it replaces the cached result and keeps the instruction; Word may compute it again when it updates fields. Fields with no shown result stay placeholders. In pptx, a text field (`a:fld`: a slide number, a date) whose cached result is not blank is the same: editing it keeps the field; an empty field stays a placeholder. A content control whose displayed value is text (rich/plain text, a combo/dropdown, a citation, a TOC or bibliography) is the same: editing the text keeps the control; dates, repeating sections, data-bound controls and placeholder (`showingPlcHdr`) controls stay placeholders.
In docx, a comment whose body is ordinary text is `<comment>body</comment>` at the balloon: edit the body to change the comment, edit the highlighted words as ordinary text, or delete the `<comment>` marker to remove the comment. Replies and comments that hold a table or image stay placeholders. A comment inside a content control is the same balloon.
In docx and hwpx, a footnote or endnote whose body is ordinary text in one paragraph is `[^1]` at the mark and `[^1]: body` after the paragraph that first uses it (endnotes are `[^e1]`, `[^e2]`, …): edit the definition to change the note; delete the `[^label]` to remove it. Notes that hold a table, image or several paragraphs stay placeholders. A footnote inside a drawing the text cannot show (a table, an image, several paragraphs in docx) stays inside that drawing's placeholder.
In docx, a tracked insertion or deletion whose text is one line is `<ins>body</ins>` or `<del>body</del>`: edit the body to change the text and keep it a tracked change of that author; delete the tag to drop the revision mark. Moves, revisions that wrap a paragraph or table, and inner content these tags cannot hold stay placeholders.
In hwpx, a Hancom equation whose script is ordinary text is `$script$` or `<math>script</math>`: edit the script to change the formula; size, baseline and font stay as the file has them. Delete the math to remove the equation. An equation whose script the math grammar cannot hold stays a placeholder. docx equations (OMML) stay placeholders.
In docx, a form field (Word's text box, check box or drop-down to fill in) is `<field …>`, empty or not: `<field name="Text1">value</field>`, `<field name="Check1" type=checkbox checked/>` (drop `checked` to untick), `<field name="Size" options="Small|Medium|Large">Medium</field>`. Change only the value between the tags, or `checked`; keep the name and every other attribute exactly as read. `max` is the most characters it takes, `type=number` or `type=date` what it takes, `format` the case or picture Word applies (an UPPERCASE field is written in capitals), `hint` the help Word shows, `options` a drop-down's choices (its value is one of them). A value the field does not take, a `disabled` field's value, a changed attribute and a new field are refused; deleting a field removes it. A field the file left unnamed has no `name`. In a table cell, a `|` inside `options` is written `\|`.

In docx and hwpx, a picture is `![alt](src){width=113.4pt height=56.7pt}` where it is anchored, in its line or floating: `src` is its image in the file (`media/image1.png`, `BinData/image1.png`), `alt` its alternative text (a line break is `&#10;`), and its size is in points with at most one decimal. Change the alt text, the size, or the image (another `src` the file shows), move it, or delete it; the rest of the picture (its place, wrap, crop) is kept, and deleting an image's last picture removes the image. A docx picture keeps its aspect ratio as Word does: a size that breaks it is refused with the size that keeps it, so scale both numbers by the same factor. An hwpx picture takes any size unless it is 크기 고정. Write `![alt](media/image1.png)` (no braces) to add a picture of one of the file's images in the line where it goes: it comes in at its image's own size, shrunk to the column or cell, and the text read back shows that size (and, in hwpx, Hancom's automatic 그림입니다. text when you give no alt); a size you give must keep the image's ratio. A picture from another file cannot be added here. A picture whose image is linked, or inside a text box or group, stays a placeholder.
In docx, a text box whose content is ordinary text in one paragraph is that text: editing it keeps the box; deleting all of it removes the object. In hwpx, the same, and several ordinary-text paragraphs join with `<br/>`; a shown footnote or endnote inside the box is `[^n]`. Pictures, charts, groups, OLE, empty shapes, and boxes that hold a table or nested objects stay placeholders.

Document (docx, hwpx)
- `#` … `######`: the file's Heading 1–6.
- <div style="Name">text</div>: a paragraph in style Name (one style name exactly as the file lists it, spaces included).
- <p/> on its own line: an empty paragraph; <p style="Name"/>: an empty one in style Name.
- `- item` bullets, `1. item` numbered. Nest by indenting to the parent's text: 2 spaces under `- `, 3 under `1. `. A blank line ends a list; so does an item at the margin of the other kind.
- Tables are pipe tables, one line per row, one cell per column in every row:
  | 지역 | 지점 | 매출 |
  |---|---|---|
  | 서울 | 강남 | 120 |
  | ^^ | 종로 | 95 |
  | 합계 || 215 |
  `^^` as the whole cell: merged into the cell above. `||` (no space between the pipes): the cell to the left extends into this column; `|||` spans three. Text goes in the top-left cell of a merge only. In a cell, <p/> starts another paragraph. A line {style="Name"} right before the header row sets the table style (docx; hwpx has none); without it a table has the file's default.
- <pagebreak/> on its own line: a page break between paragraphs. Inside a paragraph, <pagebreak/> and <columnbreak/> are a page or column break at that point; <br/> is only a line break.

Formatting (docx, hwpx)
Formatting comes from named styles, listed once at the top; each paragraph, cell and stretch of text shows only what differs from its style.
- Style lines: after the front matter, one line `<style name="Name" …/>` per style the text uses. The first is the default style: its line is complete, and a property it leaves out is 0pt, none or off (`align` left). Every other line holds only what differs from the default style. A heading's style is its level's, a `<div>` names its style, a list item without `style="Name"` in its `{…}` is in the file's list style (List Paragraph), any other paragraph is in the default style. Change a style line to change every paragraph in that style that does not set the property itself.
- Paragraph: `{…}` at the end of its line (after `</div>`, or `- item {style="Name" first-line=10pt}`) holds what differs from its style.
- Text: `[text]{…}` gives that stretch the text properties written (font, size, color); the rest of the paragraph has the paragraph's. Bold, italic, underline and strike are the marks `**`, `*`, `<u>`, `~~`. A literal `{` in text is `\{`; in `[text]`, `[` and `]` are `\[`, `\]`.
- Cell: `{…}` at the very start of a cell holds its fill, borders and valign; each cell paragraph ends in its own `{…}`. `{…}` after a row's last `|` applies to every cell of the row; the line `{…}` just before the header row applies to every cell and cell paragraph of the table (it may hold `style="Name"`, and in docx `table-align` (left, center, right) and `table-indent` (`12pt`; negative reaches into the margin), which place the table itself between the margins: `align` there is its paragraphs'). A cell's own value wins over its row's, a row's over the table line's.
- Vocabulary: `key=value` pairs separated by spaces, a value with a space quoted; lengths in points (`12pt`); colours `#RRGGBB` or a theme colour by name (accent1, tx1, …, with `+N%` lighter or `-N%` darker). Paragraph: align (left, center, right, justify, distribute), indent-left, indent-right, first-line (negative: a hanging indent), space-before, space-after, line-spacing (`115%`, `14pt` exact, `"at-least 14pt"`), fill, border-top/-right/-bottom/-left. Text: font, size, color. Cell: fill, border (all four sides) or border-top/…, valign (top, middle, bottom). A border is `"<width>pt <style> <colour>"` (solid, dashed, dotted, double) or none.
- `fill=gradient`, `fill=pattern`, `fill=picture` and other border styles are kept while left as written; they can be replaced, not written. What the vocabulary cannot say (a gradient, a pattern, a shadow, a diagonal line) is refused with the reason.
- A new style is a new style line with a name no style has (a name that is already a style is refused); it holds what differs from the default style. A paragraph takes it like any style: `<div style="Name">…</div>`, a list item's `style="Name"`, `<p style="Name"/>` in a cell. The line of a style the text does not use is not shown: give a paragraph that style first to change it.
- hwpx: the default style is the file's first (바탕글), a heading is in the file's outline style for its level (개요 1 …), and a list item without `style="Name"` is in the default style. Colours are `#RRGGBB` only: a theme colour, `/NN%` opacity or a table style (`style=` on a table's line) is refused. A border width snaps to Hancom's (0.1–5 mm) and a percent line spacing to a whole percent; a font the file lacks is added.
A docx text:
<style name="Normal" line-spacing=115% font=Calibri size=11pt color=#000000/>
<style name="Heading 1" space-before=12pt size=16pt color=accent1 bold/>
<style name="Callout" fill=#FFF2CC border-left="2.25pt solid #C00000" indent-left=10pt/>

# 개요

본문 문단입니다. [강조]{color=#C00000} 부분이 있습니다. {first-line=10pt}

<div style="Callout">잠정치입니다.</div>

{border="0.5pt solid #000000"}
| 구분 {align=center} | 내용 {align=center} | {fill=#D9D9D9}
|---|---|
| {fill=#FFF2CC} 서울 | 120 |
| 합계 | 215 | {border-top="1.5pt double #000000"}

Presentation (pptx)
Slides are separated by a line `---`. Each slide's first line is `layout: Name` (a layout of the file). Then slot markers on their own lines, each followed by its text: ::title::, ::subtitle::, ::body::, ::left:: and ::right:: (two content areas), ::notes:: (last), and the others the layout has. Only the layout's slots; leave an unfilled slot out; an empty marker is an error. Slots hold paragraphs, - / 1. items and <p/>; no headings, styles or tables.
<shape id="s4" name="출처">text<p/>more</shape> is an existing text shape: edit its text, delete its line to delete it; never create one.
Text shows its font, size and color: what an object's text shares on its marker or tag (::title font=Calibri size=44pt color=tx1::), a paragraph's own at its end (- 매출 증가 {size=28pt}), a run's as [text]{size=24pt color=#FF7F50}. Change a value to restyle; leave one out to take what the layout gives. Colours: #RRGGBB, a theme name (tx1, accent1…), accent1+40% lighter, accent1-25% darker, /50% opacity; a value with * (accent1*) or gradient is kept as the file has it.
<picture id="s7" name="Picture 6" box="x y w h" src="media/image1.png" crop="10 0 5 0" mask="ellipse" alt="…"/> is a picture (box in points from the slide's top-left corner): change its box, crop (percent cut off the left, top, right and bottom), mask (a preset shape such as ellipse or roundRect; none is a rectangle) or alt (its alternative text); src may name another picture's image. Keep its id and name.
A slot or shape shows its fill after its box (<shape id="s9" name="Oval 8" box="…" kind="ellipse" fill=accent1/>, ::title box="…" fill=accent2::); write fill=colour to fill it, fill="linear 90 accent1 #FFFFFF" for a two-colour gradient (its angle clockwise from left-to-right, then its start and end colours), leave fill out for none. Its outline follows as border="<width>pt <style> <colour>" (style solid, dashed, dotted, double, dash-dot or dash-dot-dot); a line shows its outline and its arrowheads, start= and end= (triangle, stealth, diamond, oval, arrow): <line id="s8" name="…" from="x y" to="x y" border="1pt solid tx1" end=triangle/>. Leave border out for no outline, start or end for no arrowhead. A shape's preset shape follows its box as kind="…" (a DrawingML name: roundRect, ellipse, chevron, rightArrow; a line bentConnector3 or curvedConnector3), with its adjustments as adj="16667" or adj="adj1=50000 adj2=50000" when the file sets them; leave kind out for a rectangle or a straight line, adj out for the preset's own. kind="custom" is a freeform drawn as the file has it: keep it, or write a preset in its place. A connector's end attached to an object shows as that object's id and connection site, to="s2.1" (a rectangle's sites: 0 top, 1 left, 2 bottom, 3 right; an ellipse's eight go round from the top): move or resize the object and its connectors follow; write another site to re-attach the end, or a point to detach it. An object's effects end its tag as a summary, effects="shadow" or effects="shadow glow": leave effects out to remove them, or write effects="shadow" to give an object PowerPoint's preset shadow; other effects are kept as the file has them.
A <group> line holds its objects: edit its shapes' text and formatting as a slide shape's; never add, remove, reorder or rename them. A group with rot= or flip= shows its objects as they are before its turn: move, resize or turn the group as a whole, and move its objects only within the group's box.
A table is a <table> line, its rows as a pipe table, then </table>: <table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt>, a header row, |---|…, one line per row, then </table> on its own line. Keep an existing table's id and name; a new table has neither. cols is each column's width in points and they add up to the box's width: when you add, remove or resize a column, write every width and make the box's width their sum. style is a table style of the file by name; look lists the style options that are on (header-row, total-row, banded-rows, first-column, last-column, banded-columns), left out when none is. Rows and cells are as in a Document table (^^ and || merges, <p/> in a cell, a cell's own {fill= border-top= … valign=} at its start, a row's after its last |) and cell text shows its formatting as a shape's. To add or delete a row, add or delete its line and leave the box's height: the table grows or shrinks by that row, as in PowerPoint. Move a table by moving all its lines, delete it by deleting them. Rotation, diagonal borders, text direction and pictures in cells cannot be written.
A chart is one line holding its data: <chart id="s3" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적" categories="1분기|2분기|3분기" series="매출: 1.2|2.1|3.3; 해외 비용: 1.8||2.4"/>. Keep an existing chart's id and name; a new chart has neither, and needs its box. type is one of column, stacked-column, percent-column, bar, stacked-bar, percent-bar, line, stacked-line, area, stacked-area, pie, doughnut, scatter (a pie or doughnut draws its first series); leave title out when the chart has none. categories lists the category names separated by |; series lists each series as its name, a colon and one value per category in that order, separated by |, the series separated by ;. A value is a plain number (12.4, -3, 1500: no thousands separators, units or %); an empty value is a gap. Write \| \; \: in a name for those characters. To add a category, add its name and a value in every series; to add a series, add its name and values. The chart's embedded workbook is written with it. A 3-D, combo, radar or stock chart, a linked workbook or text where a value goes cannot be written.
layout: Title and Content
::title::
핵심 지표
::body::
- 매출 **12%** 증가
  - 수도권 21곳
::notes::
전년 대비 강조

Spreadsheet (xlsx)
The text is the workbook's structure; cells are not in it.
`hanji diff DOC FROM TO` and re-import reports include both the structure's unified diff and cell changes with sheet/cell addresses, old/new values, formulas and stored formula caches. Cell changes are ordered by sheet name, row and column; at most 100 are shown, with the remaining count reported. Long cell states are truncated after 256 bytes and carry their full-state length and fingerprint. Read the affected ranges or inspect exported revisions for full content. A diff does not recalculate formulas. If only other preserved workbook data or its representation differs, the report says so; no detected structure/cell changes does not establish that the files are identical.
<sheet name="매출" range="A1:G1201">

<table name="Sales" range="A1:D1201">
| column | type | format | formula |
|---|---|---|---|
| 월 | date | yyyy-mm |  |
| 매출 | number | #,##0 |  |
| 원가 | number | #,##0 |  |
| 이익 | number | #,##0 | =[@매출]-[@원가] |
</table>

<chart name="차트 1" anchor="I3:O18" type=bar title="월별 이익" categories=매출!$A$2:$A$1201 series="매출!D1: 매출!$D$2:$D$1201"/>

<merge range="A1:G1"/>

<hyperlink range="H4" target="https://example.com/sales"/>

<note range="A3" author="작성자" text="월은 매월 1일로 적습니다."/>

<validation range="B2:B1201" type="list" formula1="&quot;강남,서초,송파&quot;"/>

<conditional-format range="F4:F48" type="cellIs" operator="lessThan" formula="3000000" dxf="fill=#FFC7CE"/>
<conditional-format range="E4:E15" type="dataBar" min="num:0" max="max" fill="#638EC6"/>

<shape name="입력 안내" anchor="B25:D27">아래에 입력하면 표가 늘어납니다.</shape>
<group name="신호등">
<shape name="매출 배지" anchor="F2:G5">매출 +12%</shape>
<shape name="이익 배지" anchor="F2:G5">이익 +8%</shape>
</group>
</sheet>
A sheet's `range` is its used range. A column's type is text, number, date or mixed. Editing the structure text can add sheets (at the end), tables and columns (at the end), change a column's type, format or formula, and add, remove or change merged ranges (`<merge range="A1:B2"/>`, one line per range; overlapping or out-of-grid ranges are refused), hyperlinks (`<hyperlink range="A1" target="https://example.com"/>`, optional location/display/tooltip), notes (`<note range="B2" author="John" text="Some text"/>`; a newline in the text is `&#10;`), data validations (`<validation range="B2:B1201" type="list" formula1="&quot;강남,서초,송파&quot;"/>`; range and type required, optional operator/formula2/allowBlank/showInputMessage/promptTitle/prompt/showErrorMessage/errorTitle/error/errorStyle; formula1/formula2 are Excel's formula text: a quoted list keeps its quotes, a range or name stays unquoted; showInputMessage/showErrorMessage omitted when on, the default, and `"false"` when off), conditional formats (`<conditional-format range="F4:F48" type="cellIs" operator="lessThan" formula="3000000" dxf="fill=#FFC7CE"/>`; cellIs, expression and dataBar; dxf uses the cell-format vocabulary, e.g. fill=#FFC7CE; a dataBar has min/max as one token (`min`, `max`, `num:0`, `percent:50`, `percentile:90`, `formula:=A1`) and fill `#RRGGBB` or a theme colour; line order is the sheet-wide priority order, lower winning when formats conflict) and drawing shapes (`<shape name="Tip" anchor="B25:D27">text</shape>`; a newline in the text is `&#10;`; grouped shapes wrap in `<group name="…">` … `</group>`; members share the group's cells). A sheet with more than 1024 of one of those kinds, overlapping hyperlinks or notes, a hyperlink whose relationship is not a unique external Target, a threaded comment, a conditional format that is not cellIs, expression or dataBar (a color scale or icon set), a dataBar whose x14 extension cannot be carried, or a connector, chart, picture, cell-linked shape or grouped object the text cannot represent faithfully keeps that kind as a placeholder. It cannot rename, reorder or delete sheets, tables or columns, or change a `range` (those follow the cells).
Cells are read as a row window: a table and its sheet rows (rows "2:101"), or a sheet and a range ("A1:F50"). The window's first column is the sheet row number (read-only); values are as displayed.
Cells are written by range operations, a JSON list applied in order, all or nothing: set {range, values}, append_rows {table, rows}, insert_rows {table, before, rows}, delete_rows {table, rows: "6:7"}, fill_formula {table, column, formula}, set_type {table, column, type, format?}, add_column {table, column: {name, type, format?, formula?}}, sort {table, keys: [{column, order: "asc"|"desc"}]}, add_table {sheet, name, anchor, columns, rows?}, add_sheet {name}.
[{"op": "set", "range": "매출!B73", "values": [[18420000]]},
 {"op": "append_rows", "table": "Sales", "rows": [{"월": "2026-08", "매출": 12400000}]}]
Numbers are JSON numbers; dates are "YYYY-MM-DD" text (read as dates in date columns); IDs with leading zeros are text. A value that starts with = is stored as text: formulas are written only as a column's formula or with fill_formula, using structured references ([@매출], Sales[매출]). At most 50 new rows per call.
Formatting (xlsx) is shown as read-only lines. `<format default font=Calibri size=11pt color=tx1/>` after the front matter is the Normal style: every cell has it unless a range line says otherwise, and a key it leaves out is none, off, general alignment, bottom or indent 0. In a sheet, `<format range="B4:C7" fill=#D9D9D9 bold/>` gives every cell of that rectangle what it writes beyond the default (style="Name": the cells' named cell style); a cell is in at most one line. Keys: fill (a colour or none), border-top/-right/-bottom/-left (`"<width>pt <style> <colour>"`, style solid, dashed, dotted, double, dash-dot or dash-dot-dot, or none), align (general, left, center, right, justify, distribute), valign (top, middle, bottom), indent (levels), font, size, color, bold, italic, underline, strike. Colours are #RRGGBB or a theme colour by name (tx1, bg1, tx2, bg2, accent1 … accent6, hlink), `+N%` lighter, `-N%` darker. Excel's border widths are hair 0.25pt (dotted), thin 0.75pt, medium 1.5pt, thick 2.25pt; double is 2.25pt; a written width snaps to the nearest.
Formatting is written by format {range, set}: every cell of the range takes the keys `set` writes (flags true/false, size and indent as numbers) and keeps the rest; `border` sets all four sides of every cell, `outline` the outer edges of the range; at most 100000 cells.
[{"op": "format", "range": "매출!A1:D1", "set": {"fill": "accent2+80%", "bold": true, "border-bottom": "0.75pt solid #000000"}}]
fill=gradient and fill=pattern are shown but cannot be written, and nothing else can be said: no gradient, pattern, diagonal line, shadow or conditional format.
