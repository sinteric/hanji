"""Round 10 syntax guides: a shared part, identical for A and B, and one candidate part each.

The shared part is the Document basics a docx text already has (front matter, style lines, headings, paragraphs,
lists, `[text]{…}` formatting spans, pipe tables with `^^` and `||`) and what a form field is, what never changes
and what is refused. The candidate parts have the same structure (how each kind of field is written, `disabled`,
escapes, an example on the same content) and never mention each other. build.py asserts they are the same length.
"""

DOC_BASICS = """\
A file is plain text: a Word (docx) document. It begins with a front matter block between two `---` lines; keep \
it as it is. Then comes one line `<style name="…" …/>` for each style the text uses; keep those lines as they are. \
The body is Markdown: `#` headings, one line per paragraph, `- ` list items, `**bold**` and `*italic*`. A blank \
line only separates blocks; it is never a paragraph itself. `<div style="Name">text</div>` is a paragraph in one \
of the file's styles. `<keep id="…" kind="…" summary="…"/>` stands for content kept for you; leave every one \
exactly as it is.

### Formatting

A paragraph's own formatting is `{…}` at the end of its line, after a space: `{align=center}` (`left`, `right`, \
`justify`), `space-before`, `space-after`. A stretch of text with its own formatting is a span: the text in square \
brackets, then right after the closing bracket, in braces, `font`, `size` (`9pt`) and `color` (`#RRGGBB`), as in \
`[(필수)]{color=#C00000 size=9pt}`. Square brackets that no braces follow are ordinary text, as in `[별표 1]`.

### Tables

A table is a pipe table: a header row, a delimiter row with one `---` per column, then one line per row, each row \
with one cell per column. An empty cell is `|  |`. A cell that is only `^^` is merged into the cell above it; `||` \
(no space between the pipes) means the cell on the left spans this column too. The text of a merged area is in its \
top-left cell. A `|` inside a cell, as in a drop-down's options, is written `\\|`. A cell's own formatting is \
`{…}` at the very start of the cell: `fill` (a colour), `border`, `valign`.

### Form fields

The file is a Word form. Its form fields are shown where they are: in a paragraph, a list item or a table cell. A \
field is a text field, a check box or a drop-down. Each has a name, Word's bookmark for it (`Text1`, `Check1`, \
`Dropdown1`, or a name the form's author gave), used once in the file.

- Only a field's value is written: the text of a text field, whether a check box is checked, the option a \
drop-down shows. Fill, change or clear a field by editing its value only. Its name, its kind and the values below \
are shown so the value can respect them; they never change.
- `type`: `number` or `date` when a text field takes only a number (`1500`, `1,500`) or a date (`2026-12-04`).
- `max`: the most characters a text field takes.
- `format`: what Word applies to the value: a case such as `UPPERCASE`, or a number or date picture (`#,##0`, \
`yyyy-MM-dd`).
- `options`: a drop-down's options, in order, separated by `|`. Its value is exactly one of them.
- `hint`: the help line Word shows while the field is active.
- `disabled`: the reader cannot fill this field; its value does not change.
- A field cannot be added: write no new field, and give no field another name. Deleting one removes it.
- These cannot be written: a value longer than `max`, anything but a number in a `number` field or a date in a \
`date` field, a drop-down value that is not one of its `options`, and any change to a `disabled` field. A request \
for one of those is refused.

Besides Markdown, only the tags and markers described here exist; there are no other tags or attributes.
"""

FIELDS_A = """
### Writing a field

A field is a `<field>` tag, written in the text where the field is, its name first.

- A text field is `<field name="…">value</field>`, its values after the name, in the order `type`, `max`, \
`format`, `hint`: `<field name="Qty" type=number max=4 format="#,##0">1,500</field>`. An empty one is \
`<field name="Text1"></field>`, with its closing tag.
- A check box is one tag closed by `/>`, with `type=checkbox`: `<field name="Check1" type=checkbox checked/>` \
when checked, `<field name="Check1" type=checkbox/>` when not. Check or uncheck it by adding or removing `checked`.
- A drop-down is `<field name="…" options="…">option</field>`, the option it shows between the tags.
- `disabled` comes last, a word on its own: `<field name="Text4" disabled>PO-17</field>`.
- In a value, `<` is written `\\<` and `\\` is written `\\\\`.

Example (fields in table cells, check boxes and a drop-down in a paragraph):

```
| {fill=#F2F2F2} 성명 | <field name="Name" max=20></field> |
|---|---|
| {fill=#F2F2F2} 연락처 | <field name="Phone" max=13 hint="010-0000-0000">010-1234-5678</field> |

성별: 남 <field name="Male" type=checkbox/>  여 <field name="Female" type=checkbox checked/>  크기 [(택1)]{size=9pt}: <field name="Dropdown1" options="소|중|대">중</field>
```
"""

FIELDS_B = """
### Writing a field

A field is a span with `field=` in its braces, written in the text where the field is, its name first.

- A text field is `[value]{field=…}`, its values after the name, in the order `type`, `max`, `format`, \
`hint`: `[1,500]{field=Qty type=number max=4 format="#,##0"}`. An empty one is `[]{field=Text1}`, with nothing \
between the brackets.
- A check box holds `x` or one space: `[x]{field=Check1}` when checked, `[ ]{field=Check1}` when not. Check or \
uncheck it by writing `x` or a space between the brackets.
- A drop-down is `[option]{field=… options="…"}`, the option it shows between the brackets.
- `disabled` comes last, a word on its own: `[PO-17]{field=Text4 disabled}`.
- In a value, `[` is written `\\[` and `]` is written `\\]`.

Example (fields in table cells, check boxes and a drop-down in a paragraph):

```
| {fill=#F2F2F2} 성명 | []{field=Name max=20} |
|---|---|
| {fill=#F2F2F2} 연락처 | [010-1234-5678]{field=Phone max=13 hint="010-0000-0000"} |

성별: 남 [ ]{field=Male}  여 [x]{field=Female}  크기 [(택1)]{size=9pt}: [중]{field=Dropdown1 options="소|중|대"}
```
"""

GUIDES = {
    'A': DOC_BASICS + FIELDS_A,
    'B': DOC_BASICS + FIELDS_B,
}


def _balance():
    """Pad the shorter candidate with a trailing sentence and spaces so A and B are the same length."""
    a, b = GUIDES['A'], GUIDES['B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nA field is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[key] = GUIDES[key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES['A']) == len(GUIDES['B'])


_balance()
