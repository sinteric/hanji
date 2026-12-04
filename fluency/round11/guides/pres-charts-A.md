A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, followed by its text, one line per paragraph. A marker may show the slot's box and the formatting its text shares (`::title box="48 24 864 80" size=36pt::`). `::notes::` is the slide's speaker notes and comes last.
- `<shape …>text</shape>` is a text box or a shape, `<picture …/>` a picture, a `<table …>` line with its pipe rows and a closing `</table>` line a table, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a diagram). Leave each of these exactly as it is; you may move or delete one (a table with all its lines).
- A chart, described below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and a `name`; keep them. There are no other tags, markers or attributes.

### Charts

A chart shows the table of its data: categories down, series across. PowerPoint keeps that table in the chart's embedded workbook, and writing the chart writes both that workbook and what the slide shows.

- The chart's tag holds, in this order:
  - `id` and `name`: an existing chart's; keep them. A new chart has neither (PowerPoint names it).
  - `box`: its place and size. Move or resize a chart by changing its box.
  - `type`: one of `column`, `stacked-column`, `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`. `column` draws vertical bars and `bar` horizontal ones; `percent-` stacks to 100%. A pie or a doughnut draws only its first series.
  - `title`: the chart's title, in quotes. Leave it out when the chart has no title.
- Each category (a label on the axis, a slice of a pie) has a name and one value in every series. Each series has a name. A name is plain text, spaces and commas included.
- A value is a plain number (`12.4`, `-3`, `1500`): no thousands separators, units or `%`. An empty value is a gap.
- Add or delete a category or a series by adding or deleting its name and all of its values. Every series has exactly one value per category.
- Legend, axes, colours, data labels and the chart's style are not shown and are kept as they are.
- Nothing else about a chart can be written: a 3-D chart, a combo of two types, a secondary axis, a type not listed above (radar, stock, …), a workbook linked from another file, text where a value goes. A request for one of those is refused.

### Writing a chart

A chart is a block. Its tag `<chart …>` stands on its own line, a pipe table of its data follows, and a line `</chart>` closes it right after the table's last row.

- Write the tag as `<chart id="…" name="…" box="…" type=… title="…">`.
- The table's header row is an empty first cell, then the name of each series. The delimiter row follows, one `---` per column. Then one row per category: its name, then its value in each series, in the header's order. An empty cell `|  |` is a gap.
- A new category is a new row, a new series a new column: a header cell and a cell in every row. Delete one the same way.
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
