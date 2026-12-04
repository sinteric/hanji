# Round 9 candidates: tables in Presentations (pptx)

Every pptx table is a `<keep/>` today ([docs/keep-census.md](../../docs/keep-census.md), 2026-12-04): 15
tables in 10 of the 27 corpus decks, the most widespread Presentation placeholder. They are the kind of
content people edit in a deck: a quarter's figures, a comparison, a schedule. A Document already shows its
tables as pipe tables (DESIGN.md §5.2), and a Presentation shows every other object with its box (§5.3).
This file shows the candidates on the corpus tables. A fluency test decides between them (rule 2, §6); the
kit is this folder. The owner approved the candidates, and showing a table's look by its style's name, on
2026-12-04.

**Rule for every behaviour below: do what PowerPoint does.** What has not been checked in PowerPoint yet is
marked *to verify*. The probes below were run in PowerPoint for Mac 16 on 2026-12-04 (`korean-deck.pptx`,
slide 4, Medium Style 2 - Accent 1, 3 × 4).

## What the corpus holds

| file | tables | size | style | what else |
|---|---|---|---|---|
| korean-deck, synth-modern-pitch, shp-shapes, txt-text, ph-populated-placeholders (in a table slot) | 1 each | 2 – 3 columns, 3 – 4 rows | Medium Style 2 - Accent 1, header row and banded rows | nothing else |
| shapes.pptx | 3 | 2 – 3 columns | the same, and No Style, Table Grid | a merged cell (`gridSpan`), bold and coloured runs, a cell fill, unequal widths (204 / 414 pt) |
| tbl-cell.pptx | 4 | 3 – 5 columns | Medium Style 4 | merged across and down (`gridSpan`, `rowSpan`), cell margins, vertical anchor |
| onlyoffice-sample.pptx | 1 | 5 × 6 | Medium Style 2 - Accent 1 | every cell filled and bordered, bold, sizes, colours, centred |
| o09_Performance_typical, with_japanese .pptx | 1 each | 2 – 3 columns | none | fills, borders, margins, sizes, alignment set on every cell |

13 of the 15 use a table style with a header row and banded rows; 3 merge cells; 4 set fills or borders on
their cells. One sits in a layout's table slot.

## Both candidates

- **The grid is a pipe table**, exactly as in a Document (§5.2): one line per row, the delimiter row after the
  first, `^^` for a cell merged into the one above, `||` for one merged into the one to its left, `<p/>`
  starting another paragraph in a cell, `**bold**` and the other marks in the text. An agent that edits a
  Document table edits this one the same way.
- **The table is an object** in the slide's z-order, with `id`, `name` and `box` like a shape. `cols` gives the
  column widths in points (whole points shown, as `box`); their sum is the box's width. Row heights are not
  shown: PowerPoint stores each as a minimum and lays the rows out from their text (probe P3).
- **Its look** is the table style by name, as `tableStyles.xml` or PowerPoint's built-in list names it, and
  the style options PowerPoint's Table Design tab shows (header row, total row, banded rows, first column,
  last column, banded columns) as `look`. A cell's own fill, borders and vertical alignment, and a run's own
  font, size and colour, are what it sets over the style, written as in a Document table (`{…}` at the very
  start of a cell, `{…}` after a row's last `|` for every cell of the row, `[text]{…}` for a run). What the
  style gives is not repeated in every cell.
- **A new table** has no `id` or `name`: hanji gives them, as PowerPoint does (decision 7).
- **The text formatting rule of §5.3 holds**: what every cell's text shares is on the tag
  (`font=… size=… color=…`).

**A.** A block: the tag opens on its own line and `</table>` closes it.

```
<table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt>
| 분기 | 매출 | 증감 |
|---|---|---|
| 1분기 | 1,120 | +3% |
| 2분기 | 1,180 | +5% |
| 3분기 | 1,204 | +12% |
</table>
```

**B.** A line: the tag closes itself and the pipe table follows it, ending at the first line that does not
start with `|` (as a Document's `{style="…"}` line before its table).

```
<table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt/>
| 분기 | 매출 | 증감 |
|---|---|---|
| 1분기 | 1,120 | +3% |
| 2분기 | 1,180 | +5% |
| 3분기 | 1,204 | +12% |
```

A is explicit about where the table ends and costs one line. B is shorter and reads like a Document table
with its style line. B's risk: an object line written right after the last row, or a row written after the
next object.

## Decisions (the same under A and B)

1. **Adding a row** copies the row it is added after: its height and each cell's own properties (the first
   row's when added at the top). The box grows by that height. *Probe P1:* Tab in the last cell added a row
   with the last row's height (36 pt) and its cells' `tcPr`; the frame grew 144 → 180 pt.
2. **Adding a column** copies the width of the column it is added after (the first's when added at the
   left), then scales every column so the table keeps its width, as PowerPoint does. *Probes P2 and P5:* in
   a 3 × 192 pt table a column added on the right made four of 144 pt; with columns of 226.8, 144 and 144 pt
   a column added after the first made 157.4, 157.4, 100 and 100 pt, the table still 514.8 pt wide.
3. **Deleting a row or column** removes its height or width from the box. *Probe P4:* deleting a column of
   144 pt narrowed the table 576 → 432 pt; the other columns kept their widths.
4. **Widths.** `cols` left as shown keeps the stored EMU. Changing `cols` sets those widths and the box's
   width follows; changing the box's width alone scales every column by the same factor (PowerPoint's
   drag, *to verify*); changing both so they disagree is refused, with the sum. Changing the box's height
   scales the row heights (*to verify*).
5. **Text changes keep the heights.** A row's stored height is its minimum, and PowerPoint grows a row for
   its text when it lays the slide out. *Probe P3:* after four lines of text went into a cell, every `a:tr h`
   stayed 36 pt and only the frame's height changed (180 → 237.6 pt) on save. hanji keeps the frame's height
   as stored; PowerPoint lays it out on open (*to verify* that it opens without asking to repair).
6. **Merging** is `||` and `^^`, written as in a Document: the text goes in the top-left cell, and the cells
   merged into it are empty. *Probe P6:* merging three cells of a row put their text in the first as separate
   paragraphs and left the others `hMerge="1"` and empty.
7. **A new table** is written where the writer puts its line, with a box. It takes the deck's default table
   style (`tableStyles.xml` `def`), header row and banded rows on, columns of equal width filling the box,
   and rows of 29.2 pt. *Probe P7:* PowerPoint's Insert > Table gave Medium Style 2 - Accent 1 (the deck's
   default), `firstRow` and `bandRow`, two columns of 240 pt and rows of 29.2 pt, named `표 4`.
8. **A table in a layout's table slot** is that slot's text, its marker carrying the box as every slot does.
9. **Still `<keep/>`**: a table inside a group (o09_Performance_typical's `Group 17`), and a cell holding
   something a cell cannot show (a picture fill, a nested object). Both are rare in the corpus.

## Not decided here

- The look of the style is not shown: a reader asked "what colour is the header row" sees the style's name,
  not a colour. Showing each cell's effective fill (the F1 rule of round 6) would repeat the style in every
  cell; the candidates follow a Document table instead.
- Diagonal borders, a table's own background (`tblPr` fill), right-to-left tables: kept, not shown.
