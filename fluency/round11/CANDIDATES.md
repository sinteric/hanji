# Round 11 candidates: charts

Charts are the most widespread placeholder left ([docs/keep-census.md](../../docs/keep-census.md), 2026-12-04):
15 `<keep kind="chart"/>` (and 2 docx `drawing`) in 13 files, in every format: 8 in xlsx, 5 in pptx, 2 in docx.
A chart is what a reader of a report or a deck asks about ("what were Q3's sales?") and what a writer changes
("add December"). This file shows the candidates; a fluency test decides between them (rule 2, §6), and the kit
is this folder. The owner chose charts as round 11's target, and approved these candidates, on 2026-12-04.

**Rule for every behaviour below: do what the application does** — Excel for an xlsx chart, PowerPoint for a
pptx one, Word for a docx one. What has not been checked in the application yet is marked *to verify*. The Excel
probes (E1–E4) were run in Excel for Mac 16 on 2026-12-04 through its scripting interface, on a 4 × 2 table
charted as a clustered column chart. The PowerPoint probes (P1–P3) inserted a clustered column chart through
PowerPoint for Mac 16's *Insert › Chart* menu on 2026-12-04 and edited its data in the Excel window it opens.

## What the corpus holds

| format | charts | types | where the data is |
|---|---|---|---|
| xlsx | 8 in 6 files | clustered column (3), clustered bar, line (2), area, pie | ranges of the workbook's own sheets (`매출!$D$4:$D$18`); a series name may be a literal; one chart's values are a literal list |
| pptx | 5 in 5 files | clustered column (2), pie (2), doughnut | an embedded workbook (`ppt/embeddings/*.xlsx`) the chart's references point into (`Sheet1!$B$2:$B$5`), and a copy of every value cached in the chart part |
| docx | 2 in 2 files (+1 in a group) | pie, clustered bar | as pptx (`word/embeddings/*.xlsx`) |

Every Presentation and Document chart in the corpus has the usual layout of its embedded sheet: categories down
column A from row 2, one series per column from B, each series' name in row 1. PowerPoint and Word show the
cached values (`c:numCache`, `c:strCache`); the embedded workbook is what their *Edit Data* opens. *Probe P1:*
a chart PowerPoint makes holds that data in an Excel table (`표1`, `A1:D5`, its first header `" "`), with
`계열 1–3` and `항목 1–4`, and adds `style1.xml` and `colors1.xml` to the chart part; the corpus charts (made by
other tools) have no table.

## Both candidates

- **The chart is an object** where its placeholder is today: in a Presentation with `id`, `name` and `box` like a
  shape (§5.3); in a Spreadsheet in its sheet's block with the cell it is anchored at, `at=H5` (as a shape, §5.4);
  in a Document, a block line where its paragraph is (*the Document form follows the winner*).
- **`type`** is the chart type as the application's gallery names it: `column`, `stacked-column`,
  `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`,
  `doughnut`, `scatter`. A type the list does not have (a combo chart, 3-D, stock, radar, a `chartex` chart) keeps
  the chart a `<keep/>`.
- **`title`** is the chart's own title text; none when the chart has none or shows the series name as its title.
- **A Presentation's or Document's chart shows its data**, the embedded sheet's table (categories down, series
  across), and writing it writes both the embedded workbook and the cache, so the slide and *Edit Data* agree.
- **A Spreadsheet's chart shows its ranges**, since its data is the sheet: each series' name, categories and
  values as references. Its values are edited in the cells, not here.
- Legend, axes, colours, data labels and styles are not shown and are kept.

**A.** A block: the tag opens on its own line, a table follows, and `</chart>` closes it (as a pptx `<table>`).

```
<chart id="s5" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적">
| | 매출 | 비용 |
|---|---|---|
| 1분기 | 1.2 | 1.8 |
| 2분기 | 2.1 | 2.0 |
| 3분기 | 3.3 | 2.4 |
| 4분기 | 4.8 | 2.9 |
</chart>
```

```
<chart type=column title="지점별 매출" at=H5>
| series | categories | values |
|---|---|---|
| 매출!D3 | 매출!$B$4:$B$18 | 매출!$D$4:$D$18 |
</chart>
```

**B.** One line: the data or the ranges are attributes, a series per `;`, a value per `|`.

```
<chart id="s5" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적" categories="1분기|2분기|3분기|4분기" series="매출: 1.2|2.1|3.3|4.8; 비용: 1.8|2.0|2.4|2.9"/>
```

```
<chart type=column title="지점별 매출" at=H5 categories=매출!$B$4:$B$18 series="매출!D3: 매출!$D$4:$D$18"/>
```

A reads as the table the data is, and every value has its own cell to change; it costs lines. B is one line an
edit replaces whole; its risks are a count of values that does not match the categories and a `|` or `;` in a
name.

## Decisions (the same under A and B)

1. **Changing a value** writes the cached value and the embedded sheet's cell (pptx, docx). *Probe P2:* a cell
   changed in *Edit Data* rewrote that point of the cache (`9.9`); Excel writes a value with up to 17 significant
   digits (`1.1000000000000001`), hanji writes it as the text gives it. *To verify:* PowerPoint and Word open a
   file hanji wrote with no repair prompt and show the new value.
2. **Adding a category** (a row) or **a series** (a column) writes a new row or column into the embedded sheet,
   grows its table, and extends every series' references and caches. *Probe P2:* a row typed under the table
   grew it to `A1:D6`, and every `c:cat` and `c:val` became `…$2:$…$6` with five cached points. *Probe P3:* a
   column typed beside it grew the table to `A1:E6` (a fifth `tableColumn`) and added a `c:ser` with the next
   `idx`/`order`, the next theme accent as its fill (`accent4`), and its own `c16:uniqueId` — the look of the
   next series, not a copy of its neighbour. Removing one does the reverse.
3. **Changing `type`** among the types above rewrites the chart's plot element as the application's *Change
   Chart Type* writes it, keeping every series. *Probe E2 (Excel):* column → line wrote `c:lineChart` with
   `grouping standard`, `c:marker symbol none` and `c:smooth 0` per series; → pie wrote `c:pieChart` with
   `varyColors 1`, `firstSliceAng 0`, no axes, and **kept both series** (a pie draws the first). So a pie with
   several series is not refused. PowerPoint *to verify*.
4. **A Spreadsheet chart's ranges** may be changed to other ranges of the workbook; a range that does not
   exist is refused. Its caches are written from the cells. *Probes E3, E4 (Excel):* a changed cell rewrote
   the cached value on save; extending the source by a row rewrote every series' `c:f`
   (`Sheet1!$A$2:$A$6`), `ptCount` and points.
5. **A new chart** is written where its line goes, with a type, and its data or ranges, in the application's
   default look for that type. *Probe E1 (Excel):* a new chart is a `twoCellAnchor` graphic frame named
   `차트 1`, a chart part with `c:style 2` (`c14:style 102`), `autoTitleDeleted 0`, no title, the legend on the
   right, `dispBlanksAs gap`, and per type the plot element as in decision 3. A title set later is a `c:title`
   holding the text as one run. PowerPoint *to verify*.
6. **A number** is written as the cell holds it; text in a value cell is refused (a chart plots numbers).
   An empty cell is a gap (`dispBlanksAs` kept).
7. **Still `<keep/>`**: a chart whose embedded sheet is not the usual layout (data elsewhere, several tables,
   formulas in the data), a linked rather than embedded workbook, a chart in a group, and the types above
   do not cover.

## Not decided here

- The Document form (2 docx charts) and charts in hwpx (none in the corpus) follow the winner.
- Formatting a chart (colours, fonts, legend position, axis scale) is not shown.
