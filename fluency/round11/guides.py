"""Round 11 syntax guides: per decision, a shared part identical for A and B, and one candidate part each.

The candidate parts have the same structure (how a chart is written, where it ends, how to add and delete, an
example on the same content) and never mention each other. build.py asserts the two guides of a decision are the
same length.
"""

PRES_BASICS = """\
A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` \
lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then \
its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, followed by its text, one line \
per paragraph. A marker may show the slot's box and the formatting its text shares \
(`::title box="48 24 864 80" size=36pt::`). `::notes::` is the slide's speaker notes and comes last.
- `<shape …>text</shape>` is a text box or a shape, `<picture …/>` a picture, a `<table …>` line with its pipe \
rows and a closing `</table>` line a table, and `<keep id="…" kind="…" summary="…"/>` stands for content kept \
for you (a diagram). Leave each of these exactly as it is; you may move or delete one (a table with all its lines).
- A chart, described below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and \
a `name`; keep them. There are no other tags, markers or attributes.

### Charts

A chart shows the table of its data: categories down, series across. PowerPoint keeps that table in the chart's \
embedded workbook, and writing the chart writes both that workbook and what the slide shows.

- The chart's tag holds, in this order:
  - `id` and `name`: an existing chart's; keep them. A new chart has neither (PowerPoint names it).
  - `box`: its place and size. Move or resize a chart by changing its box.
  - `type`: one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, \
`stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. `column` draws vertical bars and `bar` \
horizontal ones; `percent-` stacks to 100%. A pie or a doughnut draws only its first series.
  - `title`: the chart's title, in quotes. Leave it out when the chart has no title.
- Each category (a label on the axis, a slice of a pie) has a name and one value in every series. Each series has \
a name. A name is plain text, spaces and commas included.
- A value is a plain number (`12.4`, `-3`, `1500`): no thousands separators, units or `%`. An empty value is a gap.
- Add or delete a category or a series by adding or deleting its name and all of its values. Every series has \
exactly one value per category.
- Legend, axes, colours, data labels and the chart's style are not shown and are kept as they are.
- Nothing else about a chart can be written: a 3-D chart, a combo of two types, a secondary axis, a type not \
listed above (radar, stock, …), a workbook linked from another file, text where a value goes. A request for one \
of those is refused.
"""

PRES_A = """
### Writing a chart

A chart is a block. Its tag `<chart …>` stands on its own line, a pipe table of its data follows, and a line \
`</chart>` closes it right after the table's last row.

- Write the tag as `<chart id="…" name="…" box="…" type=… title="…">`.
- The table's header row is an empty first cell, then the name of each series. The delimiter row follows, one \
`---` per column. Then one row per category: its name, then its value in each series, in the header's order. An \
empty cell `|  |` is a gap.
- A new category is a new row, a new series a new column: a header cell and a cell in every row. Delete one the \
same way.
- The block ends only at `</chart>`: the next object starts on the line after it.

Example (a slide with a title, a chart and a text box after it):

```
layout: Title Only
::title::
분기별 실적
<chart id="s3" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적">
|  | 매출 | 해외 비용 |
|---|---|---|
| 1분기 | 1.2 | 1.8 |
| 2분기 | 2.1 |  |
| 3분기 | 3.3 | 2.4 |
</chart>
<shape id="s4" name="TextBox 3" box="560 140 200 40" size=16pt>단위: 억 원</shape>
```
"""

PRES_B = """
### Writing a chart

A chart is one line. Its tag `<chart …/>` stands on its own line, closed by `/>`, and holds its data in two \
attributes.

- Write the tag as `<chart id="…" name="…" box="…" type=… title="…" categories="…" series="…"/>`.
- `categories` holds the category names in order, separated by `|`. `series` holds the series separated by `;`, \
each its name, a colon and its values in the order of the categories, separated by `|`. An empty value between \
two `|` is a gap.
- A new category is a name in `categories` and a value in every series; a new series is a name and its values in \
`series`. Delete one the same way.
- The line is the whole chart: the next object starts on the line after it.

Example (a slide with a title, a chart and a text box after it):

```
layout: Title Only
::title::
분기별 실적
<chart id="s3" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적" categories="1분기|2분기|3분기" series="매출: 1.2|2.1|3.3; 해외 비용: 1.8||2.4"/>
<shape id="s4" name="TextBox 3" box="560 140 200 40" size=16pt>단위: 억 원</shape>
```
"""

SHEET_BASICS = """\
A file is plain text: an Excel (xlsx) workbook. It begins with a front matter block between two `---` lines; \
keep it as it is. The text is the workbook's structure; the cells' values are not part of it. Each sheet is a \
`<sheet name="…" range="A1:F13">` … `</sheet>` block, `range` its used range. Inside a sheet, one item after \
another with a blank line between them:

- `<format …/>` lines give cell formatting. `<merge …/>`, `<note …/>`, `<hyperlink …/>`, `<validation …/>` and \
`<conditional-format …/>` are one line each.
- A table is a `<table name="…" range="B3:F13">` block whose rows list its columns: column, type, format, \
formula. The columns fill the range left to right; its first row holds the column names (the headers) and the \
data rows follow.
- `<shape name="…" anchor="D40:H42">text</shape>` is a drawing shape, and `<keep id="…" kind="…" summary="…"/>` \
stands for content kept for you (a picture). Leave each of these exactly as it is; you may move or delete one.
- A chart, described below.

After the sheets, each `<data table="…">` block shows a table's cells as they are now, one row per sheet row, \
its row number first. It is for reading: cells are changed by range operations, never in this text. There are \
no other tags or attributes.

### Charts

A chart in a workbook plots cells of the workbook. It shows where its data is, not the values: when a cell \
changes, the chart follows.

- The chart's tag holds:
  - `type`: one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, \
`stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. `column` draws vertical bars and `bar` \
horizontal ones; `percent-` stacks to 100%. A pie or a doughnut draws only its first series. A scatter chart \
plots its values against its categories as numbers (the x values).
  - `title`: the chart's title, in quotes. Leave it out when the chart has no title.
  - `at`: the cell its top-left corner sits on (`H5`). Move a chart by changing `at`; its size is kept.
- Each series has a name, categories and values. The name is one cell (`매출!D3`, usually its column's header) \
or a text in double quotes (`"제품군 비중"`). The categories and the values are each a range of one column or \
one row, with the same number of cells: categories `매출!$B$4:$B$13`, values `매출!$D$4:$D$13`. All series of a \
chart share its categories.
- A reference names its sheet (`매출!$B$4:$B$13`; `'2026 매출'!$B$4` when the name has a space), and that sheet \
is one of the workbook's. The `$` signs are optional.
- A chart here has no id or name. A new chart is written in the sheet it is drawn on, where its line goes.
- Legend, axes, colours, data labels and the chart's style are not shown and are kept as they are.
- Nothing else about a chart can be written: a 3-D chart, a combo of two types, a secondary axis, a type not \
listed above (radar, stock, …), a range on a sheet the workbook does not have, values typed into the chart. A \
request for one of those is refused.
"""

SHEET_A = """
### Writing a chart

A chart is a block. Its tag `<chart …>` stands on its own line, a pipe table of its series follows, and a line \
`</chart>` closes it right after the table's last row.

- Write the tag as `<chart type=… title="…" at=…>`.
- The table's header row is `| series | categories | values |`, then the delimiter row `|---|---|---|`, then one \
row per series in order: its name, its categories range and its values range. Every row holds the same \
categories range.
- A new series is a new row; delete one by deleting its row.
- The block ends only at `</chart>`: the next item starts after it.

Example (a chart of two series, the second named by a text, then a shape):

```
<chart type=column title="지점별 매출" at=H5>
| series | categories | values |
|---|---|---|
| 매출!D3 | 매출!$B$4:$B$18 | 매출!$D$4:$D$18 |
| "목표" | 매출!$B$4:$B$18 | 매출!$G$4:$G$18 |
</chart>

<shape name="안내" anchor="H22:K24">수치는 매출 시트에서 고칩니다.</shape>
```
"""

SHEET_B = """
### Writing a chart

A chart is one line. Its tag `<chart …/>` stands on its own line, closed by `/>`, and holds its ranges in two \
attributes.

- Write the tag as `<chart type=… title="…" at=… categories=… series="…"/>`.
- `categories` is the categories range. `series` holds the series in order, separated by `;`, each its name, a \
colon, a space and its values range. Inside the attribute, a text name's quotes are written `&quot;`.
- A new series is a name and a values range in `series`; delete one the same way.
- The line is the whole chart: the next item starts after it.

Example (a chart of two series, the second named by a text, then a shape):

```
<chart type=column title="지점별 매출" at=H5 categories=매출!$B$4:$B$18 series="매출!D3: 매출!$D$4:$D$18; &quot;목표&quot;: 매출!$G$4:$G$18"/>

<shape name="안내" anchor="H22:K24">수치는 매출 시트에서 고칩니다.</shape>
```
"""

GUIDES = {
    ('pres-charts', 'A'): PRES_BASICS + PRES_A,
    ('pres-charts', 'B'): PRES_BASICS + PRES_B,
    ('sheet-charts', 'A'): SHEET_BASICS + SHEET_A,
    ('sheet-charts', 'B'): SHEET_BASICS + SHEET_B,
}


def _balance(dec):
    """Pad the shorter candidate with a trailing sentence and spaces so A and B are the same length."""
    a, b = GUIDES[dec, 'A'], GUIDES[dec, 'B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nThe chart is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[dec, key] = GUIDES[dec, key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES[dec, 'A']) == len(GUIDES[dec, 'B'])


for _dec in ('pres-charts', 'sheet-charts'):
    _balance(_dec)
