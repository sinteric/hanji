A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, followed by its text, one line per paragraph. A marker may show the slot's box and the formatting its text shares (`::title box="36 22 648 90" size=44pt::`). `::notes::` is the slide's speaker notes and comes last.
- `<shape …>text</shape>` is a text box, `<picture …/>` a picture, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a chart, a diagram). Leave each of these lines exactly as it is; you may move or delete one.
- A table, described below.

A box is `x y width height` in points from the slide's top-left corner. Text formatting is `font`, `size` (`18pt`) and `color` (`#RRGGBB` or a theme colour such as `tx1`, `accent1`, `accent1+40%` lighter, `accent1-25%` darker). `**bold**` marks bold text and `[text]{color=#C00000}` formats a stretch of text. There are no other tags, markers or attributes.

### Tables

A table is a pipe table: a header row, a delimiter row with one `---` per column, then one line per row, each row with one cell per column. An empty cell is `|  |`. In a cell, `<p/>` starts another paragraph.

- Merged cells: a cell that is only `^^` is merged into the cell above it. `||` (no space between the pipes) means the cell on the left spans this column too; `|||` spans three. The text of a merged area is in its top-left cell.
- A cell's own formatting is `{…}` at the very start of the cell: `fill` (a colour), `border` or `border-top`, `border-right`, `border-bottom`, `border-left` (`"2pt solid #C00000"`; solid, dashed, dotted or double; or `none`), and `valign` (top, middle, bottom). `{…}` after a row's last `|` applies to every cell of that row.
- The table's tag holds its values, in this order:
  - `id` and `name`: an existing table's; keep them. A new table has neither (PowerPoint names it).
  - `box`: its place and size.
  - `cols`: the width of each column in points, left to right. The widths add up to the box's width: when you add, remove or resize a column, write every width and change the box's width to their sum.
  - `style`: its table style by name, such as `Medium Style 2 - Accent 1`, `Medium Style 4`, `Light Style 1 - Accent 1`, `No Style, Table Grid`. The style gives the header and banded fills and the borders.
  - `look`: the style options that are on, from `header-row`, `total-row`, `banded-rows`, `first-column`, `last-column`, `banded-columns`, separated by spaces. Leave `look` out when none is on.
  - `font`, `size`, `color`: the formatting all of its text shares.
- Rows take the height their text needs. To add or delete a row, add or delete its line and leave the box's height as it is; PowerPoint sets it.
- Nothing else about a table can be written: rotation, diagonal borders, text direction, a picture in a cell. A request for one of those is refused.

### Writing a table

A table is a block. Its tag `<table …>` stands on its own line, the rows follow it, and a line `</table>` closes it right after the last row.

- Write the tag as `<table id="…" name="…" box="…" cols="…" style="…" look="…">` with the formatting after `look`.
- The block ends only at `</table>`: the next object starts on the line after it.
- Move a table by moving the whole block, from its tag to `</table>`; delete it by deleting all those lines; add one by writing a new block where it goes in the slide's order.

Example (a slide with a title, a table and a picture after it):

```
layout: Title Only
::title::
분기별 매출
<table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt>
| 분기 | 매출 | 증감 |
|---|---|---|
| 1분기 | 1,120 | +3% |
| {fill=#FFF2CC} 합계 || +8% |
</table>
<picture id="s4" name="Picture 3" box="576 396 72 36" src="media/image1.png"/>
```

The table is written exactly as shown.             