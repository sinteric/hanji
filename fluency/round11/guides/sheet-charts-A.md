A file is plain text: an Excel (xlsx) workbook. It begins with a front matter block between two `---` lines; keep it as it is. The text is the workbook's structure; the cells' values are not part of it. Each sheet is a `<sheet name="…" range="A1:F13">` … `</sheet>` block, `range` its used range. Inside a sheet, one item after another with a blank line between them:

- `<format …/>` lines give cell formatting. `<merge …/>`, `<note …/>`, `<hyperlink …/>`, `<validation …/>` and `<conditional-format …/>` are one line each.
- A table is a `<table name="…" range="B3:F13">` block whose rows list its columns: column, type, format, formula. The columns fill the range left to right; its first row holds the column names (the headers) and the data rows follow.
- `<shape name="…" anchor="D40:H42">text</shape>` is a drawing shape, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a picture). Leave each of these exactly as it is; you may move or delete one.
- A chart, described below.

After the sheets, each `<data table="…">` block shows a table's cells as they are now, one row per sheet row, its row number first. It is for reading: cells are changed by range operations, never in this text. There are no other tags or attributes.

### Charts

A chart in a workbook plots cells of the workbook. It shows where its data is, not the values: when a cell changes, the chart follows.

- The chart's tag holds:
  - `type`: one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. `column` draws vertical bars and `bar` horizontal ones; `percent-` stacks to 100%. A pie or a doughnut draws only its first series. A scatter chart plots its values against its categories as numbers (the x values).
  - `title`: the chart's title, in quotes. Leave it out when the chart has no title.
  - `at`: the cell its top-left corner sits on (`H5`). Move a chart by changing `at`; its size is kept.
- Each series has a name, categories and values. The name is one cell (`매출!D3`, usually its column's header) or a text in double quotes (`"제품군 비중"`). The categories and the values are each a range of one column or one row, with the same number of cells: categories `매출!$B$4:$B$13`, values `매출!$D$4:$D$13`. All series of a chart share its categories.
- A reference names its sheet (`매출!$B$4:$B$13`; `'2026 매출'!$B$4` when the name has a space), and that sheet is one of the workbook's. The `$` signs are optional.
- A chart here has no id or name. A new chart is written in the sheet it is drawn on, where its line goes.
- Legend, axes, colours, data labels and the chart's style are not shown and are kept as they are.
- Nothing else about a chart can be written: a 3-D chart, a combo of two types, a secondary axis, a type not listed above (radar, stock, …), a range on a sheet the workbook does not have, values typed into the chart. A request for one of those is refused.

### Writing a chart

A chart is a block. Its tag `<chart …>` stands on its own line, a pipe table of its series follows, and a line `</chart>` closes it right after the table's last row.

- Write the tag as `<chart type=… title="…" at=…>`.
- The table's header row is `| series | categories | values |`, then the delimiter row `|---|---|---|`, then one row per series in order: its name, its categories range and its values range. Every row holds the same categories range.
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
