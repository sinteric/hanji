# Changelog

## Unreleased

- `[words](https://example.com)` in a docx or hwpx text is written as a link
  of the file; it was refused before. The address starts with `http://`,
  `https://` or `mailto:`. The stored text shows the words only, as it does
  for a link the file already had, and `Changed::notices` names the address.
  Writing a link over exactly the words of an existing one changes its
  address. An export with tracked changes is refused after a new link, which
  Word cannot track. `hanji_docx::links` lists a file's links.
- `hanji_preview::page::Layout::pdf` gives the pages of a DOCX or PPTX as a
  PDF.
- A DOCX page draws a Latin run in its own font when the run also names that
  font for East Asian text, such as code in `Courier New`. It was drawn in a
  Korean face before.
- `hanji_preview::xlsx::grid` reads a worksheet as data, for a caller that
  draws the grid itself. `Workbook::shape` gives how far the sheet reaches
  and its row heights and column widths; `Workbook::cells` gives a window's
  cells with their shown text, place and look, and the merged ranges that
  reach into it, also those that start outside. Neither needs a font.
  `Store::row_attrs` in `hanji-xlsx` gives each row's attributes without
  reading its cells.
- `hanji_preview::xlsx::Workbook::compute_missing` computes the formulas a
  file holds no value for, so a caller that only reads can show them.
- `hanji_preview::xlsx::Workbook::texts` gives the text of every cell of a
  worksheet up to a limit, for a caller that searches it.
- `hanji_preview::page::Layout::advance` gives a glyph's width in em, so a
  caller that selects text knows where the last glyph of a run ends.
- An HWPX page draws each character with a face that has it. A font missing
  one character of a document no longer leaves the document's other
  characters, such as `「」`, as empty boxes.
- `hanji_preview::page` opens an HWPX document two to three times faster. It
  makes no font subsets, shares each font's bytes between the requests it
  answers, and goes through the pages for `Layout::diagnostics` when those are
  first asked for. A page whose SVG does not parse is such a diagnostic now,
  and an error of `Layout::page`, in place of an error for the whole document.
- The spreadsheet calculator finds what a changed cell makes stale in one
  pass, so a file with 200,000 formulas and no values is computed in seconds.
- rhwp is pinned to a snapshot, a commit that holds only the files a build
  reads: cargo fetches 19 MB in place of the fork's whole history. rdocx and
  rhwp take zune-core 0.5.3 or later (sinteric/rdocx#32,
  sinteric/rhwp#15), so a program that links Hanji can use zune-jpeg 0.5.17.
- `hanji_xlsx::ops::OpReport::changes` says what range operations did, for a
  person to read: the cells `set` wrote with what they showed before and
  after and the names of their row and column (at most 200, all counted),
  and one entry for each row, column, table, sheet or format operation. A
  cell is followed when later operations of the same call move its row.
  Formulas that were only recalculated are not in it.
- `XlsxEngine::changes_between` compares two workbooks for a person to read:
  the same `Changes` as the operations report gives, for a file and a copy
  changed elsewhere. A formula that only gives another result and a number
  written with other digits are not changes.
- `XlsxEngine::put_back` takes back what some revisions wrote to cells and
  keeps what others wrote since: a cell that still holds what those
  revisions wrote gets back what it held before them, value or formula, and
  the others are named in `PutBack::stayed`. Tables whose rows moved in
  between refuse the whole.

- Open Hancom's binary .hwp (HWP 5.0; HWP 3.0 to read) as an hwpx
  document through rhwp (DESIGN.md §5.6). The file is known by its header,
  whatever it is called; `open` and `reimport` report what rhwp did not
  carry across (`from_hwp.losses`), and `preview` takes an .hwp too. It
  exports as .hwpx. `hanji export DOC out.hwp` (`ExportOptions::with_hwp`)
  writes HWP 5.0 only when three checks find no change: the unedited file's
  round trip through HWPX measured at open (`from_hwp.hwp_changes`), rhwp's
  own write check, and the .hwp reading back as the revision's text
  (placeholder ids aside, and pictures compared by their bytes, because
  rhwp renumbers them when it writes HWP). Otherwise it is refused with the
  list. Measured on rhwp 0.9.2 (sinteric/rhwp `975b12d`; `88a9ca4` only adds a typeset fix) with rhwp's 833
  sample .hwp files up to 1,000,000 bytes: 829 open, 718 come back
  unchanged, and every one of those that took an edit (716) wrote an .hwp
  that reads back as the edit. hanji opens with §8 neutralisation, which
  removes OLE objects such as charts, so 629 can be saved back as .hwp.
  The slowest file, one table of over 7,000 cells, takes 16 minutes to
  open. New feature `hwp` in `hanji-hwpx` (on by default in
  `hanji-store`), new measurement tool `crates/hanji-hwpx/hwp-roundtrip`,
  and six .hwp fixtures from rhwp's samples. HWPX colours read `#FFFFFFFF` (the HWP
  COLORREF for none, which rhwp writes) as no colour. The plugin skill
  still says .hwp is unsupported until a release carries this.

- Bump rhwp from sinteric/rhwp `d2fdbebf` (0.8.7) to sinteric/rhwp main
  `88a9ca4` (0.9.2, sinteric/rhwp#9: upstream edwardkim/rhwp `c5208776a`
  plus the fork patches). sinteric/rhwp#11 makes typeset reserve the painted
  height of a treat-as-char table whose edited cell reflows taller than its
  row while the other cells keep their stored lines; without it the next
  table on the page overlapped it (the preview gate's edited fixture). rhwp's web-font download is behind its default
  `native-webfonts` feature (sinteric/rhwp#10), so Hanji, which turns rhwp's
  default features off, links no HTTP or TLS client. The HWPX preview opens
  documents through `DocumentCore`, because rhwp since 0.9.1 builds
  `wasm_api` only with its `wasm-api` feature. rhwp now vendors its svg2pdf
  fork, so the workspace `[patch.crates-io]` entry for it is gone.
  `hanji-hwpx/validate` now pins the same sinteric/rhwp revision (it pinned
  upstream edwardkim/rhwp `680111ec`) and zip 9.0.4.
- Give a node added to a pptx SmartArt graphic its sibling's look
  (DESIGN.md §5.3 Diagrams): its point copies the sibling's `dgm:prSet`
  `custT` and `dgm:spPr` fill, and its text is one run per paragraph with
  the sibling's first run properties, where it took the layout's default
  fill and mixed run and paragraph-end marks (seen in PowerPoint for Mac).
- Show pptx SmartArt graphics in a Presentation's text (DESIGN.md §5.3
  Diagrams, §10 item 24; fluency round 16, A): `<diagram id name box
  layout=vList5>`, one `- text` line per node (a child indented two
  spaces, `<p/>` between a node's paragraphs, a bare `-` an empty node),
  then `</diagram>`, instead of `<keep kind="diagram"/>`; in a slot, the
  marker then `<diagram layout=…>`, and in a group one of its objects.
  Nodes are read from the data model in `srcOrd` order. Written as the
  data model, which PowerPoint lays the graphic out from: a text edit
  rewrites the nodes' `dgm:t` and the same text in the drawing cache, each
  character keeping its run; an added, deleted or moved node rewrites the
  points and `parOf` connections (fresh ids, `parTrans`/`sibTrans` points,
  `srcOrd` renumbered) and drops the drawing cache, its relationship,
  override and `dsp:dataModelExt`, and reorders the presentation points
  (`presParOf` `srcOrd`) with their nodes, the last node still without a
  spacer, since PowerPoint lays the graphic out from them; a box edit writes the frame only;
  deleting the block takes the frame and its parts. Unchanged, the parts
  stay byte for byte. A new graphic, a changed layout, a third level and
  formatting inside a node are refused with the reason; a graphic beyond
  two levels of plain text stays a placeholder. Corpus keeps: 36 → 30
  (pptx `diagram` 6 → 0; `60810.pptx` 4 → 0, `shp-shapes.pptx` and
  `ph-populated-placeholders.pptx` 1 → 0).
- Show a docx tracked move as the tracked-change tags it already has:
  `w:moveTo` as `<ins>…</ins>`, `w:moveFrom` as `<del>…</del>` (DESIGN.md
  §5.2 Tracked changes; no new syntax), instead of two
  `<keep kind="tracked-move"/>` (testWORD_2006ml.docx). Left as it was,
  the move writes back byte for byte. Editing either half's text, or
  deleting a half, makes both halves a plain insertion and deletion and
  drops the move's range markers, reported as `tracked move <name>` in
  `replaced`, so Word never reads half a move. docx has its own
  `TextModel` for this, `DocxModel`.

- Keep summaries say what is hidden (no id, kind or count changes): a docx
  drawing whose `name` is empty (LibreOffice) or that is a chart, text box
  or group says `chart: pie "Sales"`, `text box: …`, `group of 16 text
  boxes: …`; a field shows its outer instruction only and `(empty)` or
  `empty field` instead of a trailing `→`; a content control its own
  title or gallery (`Cover Pages: …`); a table its size, and with no text
  the reason (`table 4×12, empty (gridBefore/gridAfter)`). hwpx: a push or
  radio button shows its caption, a box its own description (not its
  picture's), `rect with a picture: …`, and an empty picture frame
  `picture with no image, 56.7×56.7pt`. pptx: a video or sound picture
  names its media, `video: media1.mp4 (…)`.
- Show hwpx overlaid characters (글자 겹치기, `hp:compose`) as their
  `composeText`, inline with the heading they number, instead of
  `<keep kind="text" summary="compose"/>` (DESIGN.md §5.2 Overlaid
  characters; mel-001's headings 10–12). Left as shown the element is
  written back as stored; an edit of 1 to 9 characters writes
  `composeText`; any other body becomes plain text and the report says
  `replaced by text: compose (…)`; deleting it removes the element and is
  reported. hwpx edits now go through `HwpxModel` (the Document grammar
  with this settle step).
- Show a docx footnote or endnote whose text is partly inside a plain
  run-level content control (no binding, lock, list or placeholder state)
  as `[^n]` with its text, instead of `<keep kind="footnote"/>` (DESIGN.md
  §5.2 Footnotes; Bug54849.docx's footnote and endnote). Editing any note
  body now keeps its unchanged start and end in their runs, so their
  formatting stays, and puts the changed span into the control when it
  touches one; an edit that deletes all of a control's text is refused.

- Fix two whole-text writes (`hanji write`) that an exact edit of the
  same change got right (DESIGN.md §5.1 Text boxes). A paragraph whose
  text is all replaced, and that no other new paragraph takes, is the
  paragraph at its place, in every format: before, a write dropped its
  properties (docx pPr and rsids), and a docx text box (or VML WordArt)
  that was its whole content went with them, reported as removed. And
  text written right at either end of a wrap the text shows as plain text
  (a text box, a field's result, a content control) and continuing the
  word there joins it, as an edit's span widened to whole words does:
  `здесь???` now lands in the box, not in a new run after it. Text after a
  space stays outside, as with edit.
- Fix the tracked-change export of an edited docx WordArt or text box
  (DESIGN.md §5.1 Text boxes): the merged revision put the deleted and the
  inserted characters in the one drawing, so a WordArt's `v:textpath
  string` read old and new text run together (`My Text HereThere`) and a
  text box's `w:t` likewise, followed by empty `w:del` / `w:ins` runs. Now
  the run with the imported object is a `w:del`, its XML as it was, and a
  run with the edited object, with new shape numbers and `wp:docPr` ids,
  follows as a `w:ins`, as Word records replacing an object; Accept All
  gives the untracked export and Reject All the imported file. A deleted
  text box keeps its inner `w:t` (it was rewritten to `w:delText`), and a
  changed or deleted drawing outside a run is refused instead of written
  untracked.
- A list of edits (`edit --edits`) places the remainder once, from the
  revision's text to the text after its last edit (DESIGN.md §4, §10 item
  23), as it was already checked once: an object one edit cuts and another
  pastes, the same tag, is moved with its own XML whichever edit comes
  first, in every format. Before, a docx `<textbox>` or `<line/>` cut first
  and pasted second was refused as new, and a picture was made anew
  (reported as `wrap (the picture was deleted)`, its drawing XML not
  carried). The edits become disjoint spans of the revision's text (an edit
  of what an earlier one wrote, or right beside it, joins that span), each
  aligned exactly as a single edit's; a tag pasted twice is still a copy
  (refused where an object cannot be added), and one cut and not pasted is
  still reported. A re-import rebase places its merged hunks the same way.
  An entry that cannot be placed is now refused for the list, without
  naming one of its edits.
- Show a docx decorative line as `<line/>` (the owner, 2026-12-05; DESIGN.md
  §5.1 Lines (docx), §10 item 22; no A/B round, a light fluency check
  follows): a drawing that is one straight line with no text and no
  picture, outside a group or canvas (a VML `w:pict` holding one `v:line`;
  a DrawingML `wps:wsp` or `wps:cxnSp` with preset `line` or
  `straightConnector1`, also as an `mc:AlternateContent`'s Choice), is the
  tag where its run is, its whole XML kept as a wrap. `<shape type=line/>`
  was rejected: a Presentation already writes `<shape …>` (preset `kind=`)
  and `<line …/>`, so a Document takes the same word. Left as shown, it is
  written back byte for byte; moved, its drawing and the run that held only
  it go with the tag; deleted, both are removed and reported. Identical
  tags pair from the first, so an exact edit names one by where its span
  ends. A new `<line/>` (one more than the file has) is refused ("a line
  cannot be added in a document; hanji can keep, move or delete the file's
  own lines"), and so is any attribute on it or `<line>` without `/>`; hwpx
  refuses the tag, and a Presentation's `<line …/>` and `<shape …>` are
  unchanged. With tracked changes, a deleted line is a tracked deletion and
  a moved one a deletion and an insertion, as a picture's. A line in a group
  or canvas stays part of that drawing, and other text-less shapes stay
  `<keep kind="drawing"/>`.
  Corpus keeps: 47 → 43 (docx `drawing` 7 → 3; `form_footnotes.docx`
  4 → 0). Checked in Word for Mac 16.115.1: no repair prompt, a deleted
  line gone.
- Show a docx text box of several paragraphs as `<textbox>…</textbox>` at
  its object's anchor (the owner, 2026-12-05; DESIGN.md §5.1 Text boxes,
  §10 item 21; no A/B round, a light fluency check follows), its body
  following a multi-paragraph table cell's `<p/>` rule:
  `**<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>Hyperlink**`.
  The box may be the drawing's own or the one text-bearing member of a VML
  group, a DrawingML group or a canvas whose other members hold no text,
  picture, OLE object or nested group; a one-paragraph box keeps the
  undelimited form, in a group too. Each paragraph is plain text; `<br/>`,
  marks and other tags inside are refused. An edit rewrites the paragraphs
  in place (each keeps its paragraph and first-run properties, a new one
  takes the last one's), in both branches of an `mc:AlternateContent`;
  left as shown, the drawing is written back byte for byte. Deleting the
  tag removes the object and is reported, moving it moves the object, and
  an empty body or a `<textbox>` the file has no object for is refused. A
  body edited to one paragraph reads back undelimited (`canonicalized`).
  A tracked-change export refuses an added or changed body. pptx and hwpx
  refuse the tag; hwpx boxes still join with `<br/>`. Corpus keeps:
  48 → 47 (docx `drawing` 8 → 7; `WordWithAttachments.docx` 1 → 0). Checked
  in Word for Mac 16.115.1: no repair prompt; the box keeps its size.
- Show a docx legacy VML WordArt as text, as a text box's text is
  (DESIGN.md §5.1 Text boxes; no new syntax, so no fluency round): a
  `w:pict` whose one `v:shape` holds a `v:textpath` with a one-line
  `string`, optionally after its `v:shapetype`, is that string, shown and
  edited as a one-paragraph text box. Left as shown, it is written back
  byte for byte. An edit writes the `string` only; in an
  `mc:AlternateContent` it writes both the Choice's text box and the VML
  fallback's `string`. Deleting all of it removes the object and is
  reported. A WordArt whose string is empty or more than one line, one in
  a group or canvas, and one with an image fill or a text box stays
  `<keep kind="drawing"/>`. Corpus keeps: 51 → 48 (docx `drawing` 11 → 8;
  `WordWithAttachments.docx` 4 → 1). Checked in Word for Mac 16.115.1: no
  repair prompt, the edited text shown with its fill and shadow.
- Check a list of edits once, after its last edit (the owner, 2026-12-05;
  DESIGN.md §4): each `old` is still matched in the text the edits before
  it leave, and an `old` that does not match still names its edit, but a
  text that is invalid only between edits (a chart's categories changed
  before its series) no longer refuses the list. A refusal points at the
  final text. The same holds for an edit list rebased over a re-import.
- Fix a pptx write that set a slot's size nobody asked for: the text a
  write stores showed what each slot and shape inherits from the entry at
  its position in the remainder before the write, so slots added on
  earlier slides made a bare marker (`::title::`) read another shape's
  formatting (`size=18pt` instead of its layout's 44 pt), which the next
  export wrote as `sz="1800"`. A new text is now resolved again against its
  placed remainder (`TextModel::reads_entries`).
- A picture, table or chart written into an empty pptx slot with a bare
  marker now reads back with its box (and a picture slot's crop) in the
  text the write stores, as its export reads back (DESIGN.md §5.3 Slots):
  PutGet held only after an export before. That box or crop written back
  as shown keeps the exact value the write gave.
- Fix a docx or hwpx picture whose `src` names a new image file on disk
  showing its size only after export: written without one
  (`![로고](로고.png)`), it read back without its `{width=… height=…}`
  (and, in hwpx, Hancom's 개체 설명문) because the completion knew only the
  package's images. `DocxEngine::complete_with_files` and
  `HwpxEngine::complete_with_files` complete with the files the host hands
  the write, so the text it returns shows the size the export gives, exact
  when written back as shown; `export_with_files` completes through the
  same image lookup (DESIGN.md §5.2). The store and CLI do not hand files
  over yet.
- Fix a pptx picture whose `src` names a new image file on disk showing
  its box and crop only after export: written bare into an empty slot, it
  read back without the box a content slot centres it in, or the crop a
  picture slot fills with, because the text model knew only the package's
  images. `PptxModel::with_files(&files)` (a new `PptxModelWithFiles`
  text model) resolves with the files the host hands the write, so the
  text it returns shows the box and crop the export gives, exact when
  written back as shown; `PptxEngine::export_with_files` resolves through
  it (DESIGN.md §5.3). The store and CLI do not hand files over yet.
- The edit report names a pptx field replaced by text,
  `replaced by text: field type=datetime1 (…)` (`Changed::replaced`,
  `Report::replaced`), instead of `removed with its text: wrap (…)`.
- A spreadsheet write that still holds a read's `<data>` block is refused
  once per block, saying the block is a read-only view of cells and cells
  change through range operations (`hanji ops`), instead of once per line
  with "everything in a Spreadsheet is inside a sheet".
- Guide: what each pptx date type shows in a Korean deck, and that another
  date form is another `type`, never typed text; an edit list is checked
  once, after its last edit.

- Show a docx embedded object's preview picture as a picture,
  `![](media/image3.emf){width=355.5pt height=124.5pt}` (DESIGN.md §5.2
  Pictures; the owner's decision, no new syntax): once §8 has removed the
  `o:OLEObject`, a `w:object` left with one VML picture of the package
  (an optional `v:shapetype`, a `v:shape` holding only `v:imagedata
  r:id`) is edited as any Document picture. Its size is the shape style's
  width and height, its alt text `v:shape alt`. Left as shown, it is
  written back byte for byte. As Word does: a new size rewrites the
  style's width and height, keeps its other declarations and `w:dxaOrig` /
  `w:dyaOrig` (the object's original size), and keeps the aspect ratio
  (`o:lock aspectratio`, else Word's picture frame type); a new `src`
  points `v:imagedata r:id` at another of the file's images; deleting it
  drops the image no picture uses any more. A tracked export deletes one
  as it deletes a picture. A new picture is still a DrawingML one. An
  object with anything else (the OLE object in a raw import, extra VML,
  a linked image, no image) stays `<keep kind="object"/>`. Word for Mac
  opened a resized object picture with new alt text at its new size, with
  no repair prompt, and kept `w:dxaOrig` / `w:dyaOrig` when it resized an
  object itself. Corpus keeps: 59 → 51 (docx `object` 8 → 0;
  `WordWithAttachments.docx` 9 → 4, `testWORD_2006ml.docx` 11 → 8).
- Show a Word equation (OMML) as LaTeX inside `$…$` / `<math>…</math>`
  (DESIGN.md §5.2 Equations (docx), §10 item 20, round 15 A): alone in its
  paragraph it is Word's display equation (`m:oMathPara`), inside a
  sentence an inline `m:oMath`. An equation is shown when everything in it
  is in round 15's subset (fractions, binomials, scripts, roots, sums,
  products and integrals, brackets, Greek and symbols, functions and their
  limits, accents, overbars, matrices) and its LaTeX reads back to the same
  equation; the rest stays `<keep kind="math"/>`. Left as shown, or edited
  only in spacing, an equation is written back byte for byte. As Word does
  (probes P1–P3): an edited, moved or new equation is rewritten as Word
  writes it (Cambria Math runs, an `m:ctrlPr` per structure, no
  `m:oMathParaPr`, `m:sty p` function names, `m:limLow` limits, `m:degHide`
  square roots, bracket characters only when not parentheses), keeping an
  edited equation's own run and control properties; moving one into a
  paragraph of its own makes it display and into a sentence inline, and an
  inline equation left alone becomes display. A new equation in a file
  that does not declare the math namespace declares it on the document
  root. hanji stores one LaTeX spelling per construct (`x^2`, `x^{10}`,
  `\sum_{i=1}^{n}`, `\left(\frac{a}{b}\right)`, no spaces), so a write in
  another spelling reports `canonicalized`. Refused with the reason: a
  command outside the subset (named), a `$` inside an equation, an
  unbalanced brace or bracket, Word's linear format, an empty equation and
  one inside a text box; with tracked changes, an added, changed or deleted
  equation. An equation takes no bold, italic or other marks. Word for Mac
  opened an export of every construct and linearized each equation as
  written. Corpus
  keeps: 61 → 59 (docx `math` 2 → 0; `loadAndSave.docx` 1 → 0,
  `testWORD_2006ml.docx` 12 → 11).
- Show a pptx text field with no cached text yet (`a:fld`: a slide number,
  a date) as an inline tag, `<field type=slidenum/>`, its `type`
  PowerPoint's verbatim (DESIGN.md §5.2 Fields (pptx), §10 item 19), in
  slots (`::number box="…"::` then the tag), shapes, a group's shapes,
  table cells and the notes, mid-sentence too. Left as shown, the field is
  written back byte for byte. As PowerPoint does: writing the tag creates
  an `a:fld` with a new `{GUID}` id (a slide number in a `::number::` slot
  takes the layout's slide number field id), the run's `a:rPr` and an empty
  `<a:t/>` PowerPoint fills on its next save; deleting it removes the
  field; changing `type` rewrites it and keeps the id. A type PowerPoint
  does not compute is refused with the allowed ones (`slidenum`,
  `datetime`, `datetime1` … `datetime13`, `datetimeFigureOut`), and so is
  the tag in an attribute; a blank field of such a type stays a
  `<keep kind="field"/>`. A Presentation's `<field>` and a Document's form
  field `<field name=…>` refuse each other's form. Typing over a field's
  shown text now ends the field, as PowerPoint does (probe P4): the text
  becomes a plain run with the field's `a:rPr`, and the report says the
  field was removed (not yet for a table cell's or a group shape's field);
  it kept the field before. Unchanged text keeps it byte for byte. Corpus keeps: 68 → 61 (pptx `field` 7 → 0;
  `onlyoffice-sample.pptx` 7 → 0).
- Show a pptx layout placeholder filled with a picture, table or chart as
  its slot's marker with the box, then the object's own line with no id,
  name or box (DESIGN.md §5.3 Slots, §10 item 18), instead of a slot
  holding a `<keep/>`: `::picture box="36 126 648 360"::` then
  `<picture src="media/image2.png" alt="지도"/>`. The object is edited as a
  free one and keeps its `p:ph`; the marker's box moves it, and a picture
  placeholder's picture without `a:xfrm` keeps none while the box is
  unchanged. As PowerPoint does: deleting the marker and the line leaves
  the empty placeholder last in the shape tree; a bare marker and a line
  fill an empty slot (a picture slot's picture cropped to fill, a content
  slot's centred at its image's size, a table or chart in the slot's box),
  and the text read back shows the box; a picture in a chart, table or
  text slot, a table in a picture slot, text in a picture, table or chart
  slot, and text and an object (or two objects) in one slot are refused.
  SmartArt, media and pictures the free form keeps stay slots holding a
  `<keep/>`. Corpus keeps: 74 → 68 (pptx `picture` 7 → 3, `chart` 1 → 0,
  `table` 1 → 0; `ph-populated-placeholders.pptx` 5 → 1, `layouts.pptx`
  and `o09_Performance_typical.pptx` 1 → 0).
- Show an hwpx table that holds another table as a pipe table (DESIGN.md
  §10 item 8): the inner table, inline in its cell's paragraph, is an
  inline `<keep kind="table"/>` there, and the rest of the outer table's
  cells are text to edit. Korean forms often nest a sign-off box (결재란)
  this way. An outer table with no text of its own stays a placeholder.
  hwpx `table` keeps in the census go from 5 to 7 (three outer tables
  become five inner ones) while `hcar-001.hwpx` shows 70% more text. A
  table placed after text in its paragraph also keeps the empty `hp:t`
  that followed it on export (it moved before the table).
- Show docx content controls whose state is not their text as `<field>`
  tags (DESIGN.md §5.2, §10 item 15): a date picker
  `<field type=date format="M/d/yyyy">4/16/2013</field>`, a combo box or
  drop-down still showing its placeholder
  `<field name="DropDownTitle" options="…"></field>`, and a plain-text
  control bound to a document property
  `<field name="Author">…</field>`, instead of
  `<keep kind="content-control"/>`. As Word writes them: a date sets the
  text and `w:fullDate`, and must read in its `w:dateFormat`; choosing an
  option ends the placeholder (a combo box also takes free text); a bound
  value is written to `docProps/core.xml` and to every control bound to
  the same property, since Word rewrites them from it on opening. Changing
  the name, format or options, emptying a date or bound value, bound
  controls that disagree and a value in a tracked export are refused.
  Repeating sections, checkboxes, pictures, custom-XML bindings and nested
  controls stay placeholders. docx `content-control` keeps in the census
  drop from 5 to 2.
- Show hwpx form objects (양식 개체) that hold a value as `<field>` tags
  (DESIGN.md §5.2, §10 item 15), with the docx form fields' rules: an edit
  box is `<field name="Edit" max=10>홍길동</field>` (`type=number` for a
  digits-only box), a check box `<field name="CheckBox" type=checkbox
  checked/>`, a combo box `<field name="ComboBox" options="봄|여름">봄</field>`,
  instead of `<keep kind="form-control"/>`. Only the value is written:
  the edit box's `hp:text`, the check box's `value`, the combo box's
  `selectedValue` (the chosen item's `value`); the object stays in the
  remainder, and an unchanged one is written back byte for byte. An option
  not offered, a disabled (`enabled="0"`, `editable="0"`, `readOnly="1"`)
  object's value, a changed attribute and a field the file does not have
  are refused. Push buttons, radio buttons, list boxes, scroll bars, a
  tri-state check box left `INDETERMINATE`, a combo box holding free text
  and a multi-line edit box stay placeholders: the radio button, a combo
  box's free text and a check box's caption need the shared `FormField`
  model to grow, which touches the docx form field code. hwpx now has the
  `fields` capability. hwpx keeps in the census drop from 15 to 12.
- Show xlsx pictures in a Spreadsheet's text (DESIGN.md §5.4, §10 item 17;
  fluency round 12, A): `<picture name="그림 1" anchor="E9:G14"
  src="media/image1.png" crop="10 0 5 0" mask="ellipse" alt="…"/>`, one line
  in its sheet's block, the Presentation's tag placed like a shape, instead
  of `<keep kind="picture"/>`. A picture can be moved, resized, renamed,
  given new alt text, a crop, a mask or another of the file's images, and
  deleted (an image nothing else shows goes with it); a new picture of one
  of the file's images is written as Excel's *Insert › Pictures* writes it,
  and a sheet without a drawing gets one. A changed anchor rewrites
  `from`/`to` and `a:xfrm` and keeps `editAs`; a crop value left as shown
  keeps its stored value. A `src` that is not an image of the file, a crop
  that cuts off the whole image, an unknown mask and a picture line in a
  chart sheet are refused. Linked and camera-tool pictures, pictures cut
  to a custom shape and pictures in a group or a chart sheet stay
  placeholders. Unedited pictures keep every part byte for byte. The crop,
  mask and alt text parsing and printing are shared with the
  Presentation's `<picture/>` (`hanji_format`), and `a:srcRect` and
  `a:prstGeom` writing moved from `hanji-pptx` to
  `hanji_package::picture`, shared by both engines. Corpus workbooks show
  all 7 of their pictures as lines; xlsx keeps in the census drop from 11
  to 4.
- Show xlsx charts in a Spreadsheet's text (DESIGN.md §5.4, §10 item 16;
  fluency round 11, B): `<chart name anchor type title categories=…
  series="매출!D3: 매출!$D$4:$D$18; …"/>`, one line naming the cells the
  chart plots, in its sheet's block, instead of `<keep kind="chart"/>`. The
  ranges, series, type, title, name and anchor can be edited, a chart
  deleted (with its parts), and a new one written. Written as Excel writes
  them: changed ranges rewrite each series' formula and its caches from the
  cells, a type change keeps every series, a new chart starts from Excel's
  own *Insert › Chart* part, and a range operation that changes or moves
  cells a chart reads rewrites that chart's caches. A chart with a literal
  value list, series with different categories, a 3-D or combination
  chart, one in a group or a chart sheet stays a placeholder. Corpus
  workbooks show 7 of their 8 charts as lines; xlsx keeps in the census
  drop from 18 to 11.
- Show docx charts in a Document's text (DESIGN.md §5.2, §10 item 16;
  fluency round 11, B): a chart alone in its paragraph (inline) is
  `<chart width height type title categories="…" series="…"/>`, a line of
  its own sized as a picture, instead of `<keep kind="drawing"/>`. Values,
  categories, series, the type, the title and the size can be edited, a
  chart moved or deleted (its parts and workbook go with it), and a new one
  written as a paragraph of its own, at Word's 432pt × 252pt when the line
  gives no size. Written as Word writes them: the chart's cache and its
  embedded workbook change together, a size goes into `wp:extent`, and a
  new chart is an inline `Chart N` with Word's part names. With tracked
  changes a new or deleted chart is tracked and a changed one refused.
  A chart beside text, floating, in a cell, list item, text box or group,
  or with a missing or linked workbook stays a placeholder; hwpx refuses a
  `<chart …/>` line. The chart writer and PowerPoint's *Insert › Chart*
  template parts moved from `hanji-pptx` to `hanji_package::chart_parts`,
  shared by both engines.
- Show pptx charts in a Presentation's text (DESIGN.md §5.3, §10 item 16;
  fluency round 11, B): `<chart id name box type title categories="…"
  series="name: 1|2; …"/>`, one line holding the chart's data, instead of
  `<keep kind="chart"/>`. Values, categories, series, the type (13 gallery
  types), the title and the box can be edited, a chart deleted, and a new
  one written. Written as PowerPoint writes them: the chart's cache and its
  embedded workbook (cells, dimension, table) change together, an added
  series takes the next theme accent, a type change keeps every series, and
  a new chart starts from PowerPoint's own *Insert › Chart* parts. A chart
  whose sheet is not the usual layout, a linked or 3-D or combination
  chart, one in a group or a placeholder stays a placeholder.
  `hanji_package::chart` reads and writes DrawingML charts and their
  embedded workbooks; `hanji_format::chart` reads and writes the line's
  data and ranges. The xlsx `<chart type data title/>` line the format
  reserved, which no engine wrote, is now `<chart name anchor type title
  categories series/>`.
- Show pptx tables in a Presentation's text (DESIGN.md §5.3, §10 item 14;
  fluency round 9, A): `<table id name box cols style look>`, its rows as a
  pipe table, then `</table>`, instead of `<keep kind="table"/>`. Cells,
  rows, columns, merges, each cell's fill, borders and valign, the table
  style (by name, PowerPoint's built-in ones included) and its options can
  be edited, a table moved or deleted, and a new one written. Written as
  PowerPoint writes them: an added row or column copies its neighbour, the
  frame grows or shrinks by the rows added or removed, and a table's width
  is its columns'. `Names.table_styles` lists the styles a deck's tables may
  name; `members::body_paras` and `members::write_body` read and write any
  text body. A slide table's cell box states only what it sets (no Word
  defaults).
- Show Word's legacy form fields in a docx Document's text (DESIGN.md §5.2,
  §10 item 15; fluency round 10, A): `<field name="…" …>value</field>` and
  `<field name="…" type=checkbox checked/>`, empty or filled, instead of
  plain text or `<keep kind="field"/>`. Only the value is written, as Word
  writes it; a value the field does not take (over `max`, not a number, an
  option it does not offer, a disabled field's) is refused. The
  `<field name>` span the format reserved, which no engine wrote, is now
  this field: `SpanKind::Field` is gone and `Atom::Field` holds a
  `FormField`.
- Show docx and hwpx pictures in a Document's text (DESIGN.md §5.2, §10
  item 13; fluency round 8, B): `![alt](src){width=… height=…}` where the
  picture is anchored, inline or floating, instead of `<keep kind="drawing"/>`.
  Alt text, size and image can be edited, a picture moved or deleted, and a
  new one written inline at its image's own size shrunk to the column or
  cell. Word's aspect lock and Hancom's 크기 고정 are kept as refusals; an
  hwpx resize is written as Hancom writes it; deleting an image's last
  picture drops the image. `DocxEngine::export_with_files` and
  `HwpxEngine::export_with_files` take images the host hands the write;
  `hanji_package::image` reads an image's type, pixel size and resolution.
- Remove exporting a Document in its other format (docx ↔ hwpx, DESIGN.md
  §5.5): docx and hwpx differ in features as well as format, so a document
  now exports in its own format only. Gone are `hanji export --format`, the
  store's `ExportOptions.format` and `with_format`, `Exported.conversion` and
  `Conversion`; `ExportOptions::new` takes two arguments. `Theme::resolve` in
  hanji-docx, which only the conversion used, is removed too.
- Write and edit no longer take time quadratic in a document's paragraphs:
  DOCX and HWPX completion searched the remainder from the front for every
  paragraph's entry, and now looks each up in one index
  (`Remainder::first_by_path`). A one-word write to a DOCX of 142,336 short
  paragraphs took 325 s and now takes 21 s (2026-11-26). HWPX's indent for a
  new list item finds its nearest stable neighbour in one pass instead of
  scanning the document from each new item, and DOCX and HWPX export restyle
  from the parse they already made instead of parsing the text again.
- A character's unit is 48 bytes instead of 104: `Atom::Keep` and
  `Atom::NoteRef` are boxed, and `Props` holds no map while it is empty (its
  map is private now; `iter_mut`, `retain` and `FromIterator` replace reaching
  into it). `text_of` and `model::unresolve` take the blocks by value instead
  of copying them. Importing that DOCX peaked at 2.6 GiB and now at 0.9 GiB.
- Lay out vertical (tbRl) DOCX bodies in their written margin band, as Word
  16.114 and rdocx's default do. DOCX preview and layout loads no longer call
  `Document::set_vertical_story_clearance(true)`, so a tall header or footer
  no longer pushes vertical body text inward. This retires Hanji's use of the
  sinteric/rdocx clearance reservation.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx#27 (`dbf115f`),
  which removes the now unused opt-in clearance reservation from the fork.
  Rendered output is unchanged.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx#25 (`571ebef`,
  on main, which has #24): tensorbee/rdocx S96 sprint sync (Word 0.17.0 /
  PowerPoint 0.15.0 / shared OOXML 0.15.0). The Hanji tbRl header/footer
  clearance reservation is now opt-in.
- Show XLSX drawing shapes as editable `<shape name="Tip"
  anchor="B25:D27">text</shape>` lines and grouped shapes as a
  `<group name="Group 1">` … `</group>` wrapper (fluency round 7 A)
  instead of `<keep kind="shape"/>` / `<keep kind="group"/>`
  placeholders. Each can be kept, added, removed, retexted or moved by
  its A1 anchor. A newline in the text is `&#10;`; an empty shape is
  self-closing. Unedited drawing XML stays byte-identical; geometry,
  fills, outlines and other styling the syntax does not name stay as the
  original XML until the shape is retexted. Connectors, charts, pictures,
  cell-linked text, absolute-anchor objects, and groups that hold those
  stay placeholders. A sheet with more than 1024 modelled shapes keeps
  them as placeholders. Corpus keeps: 203 → 197 (xlsx `shape` 5 → 0,
  `group` 1 → 0).
- Show XLSX data-bar conditional formats as
  `<conditional-format range="E4" type="dataBar" min="num:0" max="max" fill="#638EC6"/>`
  lines (round 7 A: `min`/`max` one token, `fill` the cell-format colour)
  instead of `<keep kind="conditional-format"/>`. Range, min/max and colour
  can be kept, added, removed or changed. Line order is still Excel's
  sheet-wide `priority`; a rewrite groups only adjacent same-range lines.
  Unedited x14 data-bar extensions (negative fill, axis, gradient, border)
  stay as stored; a rewrite of the modelled fields patches them in place.
  A color scale, an icon set, or a dataBar whose x14 extension cannot be
  carried faithfully stays a placeholder for that sheet. Corpus keeps:
  204 → 203 (xlsx `conditional-format` 1 → 0).
- Show a DOCX page or column break inside a paragraph (`w:br type=page` /
  `type=column`) as `<pagebreak/>` / `<columnbreak/>` at that point instead
  of a `<keep kind="break"/>` placeholder. A line holding only
  `<pagebreak/>` is still a page break between paragraphs; `<br/>` is only
  a line break. Export writes `w:br w:type="page"` / `w:type="column"` in
  the run; an unedited paragraph stays byte-identical. A `w:br` with
  `w:clear` or another type, and `w:lastRenderedPageBreak`, stay as they
  were. hwpx and pptx do not grow an equivalent. Corpus keeps: 206 → 204
  (docx `break` 2 → 0).
- Show an HWPX drawing whose `hp:drawText` is ordinary text in one or more
  paragraphs as that text instead of a `<keep kind="drawing"/>` placeholder.
  Several paragraphs join with `<br/>`; a shown footnote or endnote inside
  the box is `[^n]`. Geometry, anchoring, styling and the original XML stay
  as a `Wrap`. Editing the body rewrites the inner runs and keeps geometry;
  a shown footnote stays at its mark when paragraphs join or the text
  around it changes; editing a note inside the box rewrites that note;
  deleting all of the text removes the object and is reported. Pictures, charts, groups, OLE,
  empty shapes, and boxes that hold a table or nested objects stay
  placeholders. XLSX shapes stay placeholders: the spreadsheet grammar has
  no shape line. Corpus keeps: 207 → 206 (hwpx `drawing` 10 → 9).
- Show XLSX data validations as editable `<validation range="C2"
  type="list" formula1="&quot;A,B,C&quot;"/>` lines and `cellIs`/`expression`
  conditional formats as `<conditional-format range="A1" type="cellIs"
  operator="greaterThan" formula="5" dxf="fill=#FFC7CE"/>` lines instead
  of `<keep kind="data-validation"/>` / `<keep kind="conditional-format"/>`
  placeholders. Each can be kept, added, removed or changed.
  `formula1`/`formula2` are Excel's formula text: a quoted list keeps its
  quotes, a range or name stays unquoted. `showInputMessage`/
  `showErrorMessage` are omitted in the text when on (the default) and
  written `"false"` when off; a new or rewritten validation writes the XML
  attribute as `"1"` when on and omits it when off (SpreadsheetML default
  false). Sheets with more than 1024 of
  either kind, a conditional format that is not `cellIs` or `expression`
  (a data bar, color scale or icon set), or a dxf the cell vocabulary
  cannot write stay placeholders for that sheet. Line order of
  `<conditional-format/>` is Excel's sheet-wide `priority` (lower wins
  when formats conflict); a rewrite writes `priority` as the 1-based line
  index and groups only adjacent lines with the same range. Unedited
  validation and conditional-format XML stays byte-identical. Corpus keeps: 215 → 207
  (xlsx `data-validation` 4 → 0, `conditional-format` 5 → 1).
- Show a DOCX symbol (`w:sym`) as the character Word stored (`w:char`
  hex → that Unicode scalar) instead of a `<keep kind="symbol"/>`
  placeholder. Font and the original element stay as a `Wrap`. Untouched
  content writes the original `w:sym`. Editing the character to something
  else writes ordinary `w:t` and drops the symbol; deleting it removes
  the element and is reported. A missing or unreadable `w:char` (not hex,
  a C0 control) stays a placeholder. The seven corpus symbols are
  Symbol `F094` (no Adobe Symbol mapping for 0x94): the text shows
  U+F094, not a guessed lookalike. An HWPX `DIGIT` auto-number
  (`hp:autoNum`) shows as `prefix + num + suffix` the same way. Editing
  digits that still match the format updates `num` and keeps the control;
  other text becomes ordinary `hp:t`; deleting it removes the control.
  Circled, Hangul and Roman formats stay placeholders. HWPX `hp:compose`
  (two private-use characters overlapped) stays `<keep kind="text"/>`:
  showing them as sequential text would be two characters for one glyph.
  Corpus keeps: 223 → 215 (docx `symbol` 7 → 0, hwpx `number` 1 → 0;
  hwpx `text` 3 unchanged).
- Show XLSX cell hyperlinks as editable `<hyperlink range="A1"
  target="https://example.com"/>` lines (optional `location`, `display`,
  `tooltip`) and cell notes as `<note range="B2" author="John"
  text="Some text"/>` lines instead of `<keep kind="hyperlinks"/>` /
  `<keep kind="notes"/>` placeholders. Each can be kept, added, removed
  or changed. A newline in note text is `&#10;`. Sheets with more than
  1024 of either kind, overlapping ranges, a hyperlink whose relationship
  is not a unique external Target, and threaded comments stay
  placeholders. Unedited comments, VML drawing and relationship parts stay
  byte-identical. Corpus keeps: 237 → 223 (xlsx `hyperlinks` 7 → 0, `notes`
  7 → 0).
- Show a PPTX text field (`a:fld`: a slide number, a date/time) whose cached
  result is not blank as that text instead of a `<keep kind="field"/>`
  placeholder. The field's id, type, `a:rPr` and `a:pPr` stay as a `Wrap`.
  Editing the text replaces the cached `a:t` and keeps the field;
  deleting all of it removes the field and is reported. Empty fields
  (unfilled slide-number placeholders with no cached text) stay
  placeholders. Corpus keeps: 241 → 237 (pptx `field` 11 → 7).

## 0.8.0 — 2026-11-02

**Breaking / API changes**

- `hanji_format::Atom::NoteRef` payload is `Note { label, body, kind }`
  instead of a `String` label. `Note` and `NoteKind` are new.
- `hanji_preview::sfnt::Adjust.line_em: Option<f64>` is
  `line: Option<Line>` (`Line::Height` is PowerPoint's 1.2 em as before;
  `Line::Borrowed` is the requested face). `Drawn` and `Family` gain a
  public `line: Option<[f64; 2]>` field.

- Show a one-paragraph DOCX text box (`w:txbxContent` / VML) whose content
  is ordinary text as that text instead of a `<keep kind="drawing"/>`
  placeholder. Geometry, anchoring, styling and the original XML stay as a
  `Wrap`. Editing the body rewrites `w:t` in Choice and Fallback and keeps
  those attributes; deleting all of the text removes the object and is
  reported. Pictures, charts, groups, OLE, empty shapes, and boxes that
  hold more than one paragraph, a table or nested objects stay
  placeholders. The same rule applies to an HWPX drawing whose
  `hp:drawText` is one paragraph of ordinary text. Corpus keeps: 245 → 241
  (docx `drawing` 26 → 22; hwpx `drawing` 10 unchanged).
- Borrow the requested face's line height when a DOCX substitute draws East
  Asian text: the alias table's `line` (ascent and descent in em) is written
  into the substitute's `hhea` and `OS/2`, so lines are as tall as Word
  draws them. A face drawn as itself, or by a metric twin, borrows nothing;
  Latin text borrows nothing. Measured for 맑은 고딕 and 바탕. `sfnt::Adjust`
  takes `line: Option<Line>` in place of `line_em` (`Line::Height` is
  PowerPoint's 1.2 em, as before; `Line::Borrowed` is the requested face). A
  custom resolver passes it with `ResolvedFont::with_line`.
- `FontOptions::with_system_fonts`: a byte-only caller can search the
  installed fonts, after its own and the document's and before the bundled
  faces. New feature `system-fonts` (not built on wasm); `host-fonts` now
  builds on it. The installed fonts are scanned once per process, and each
  file is mapped, not read whole.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx#23 (`4bd556a`,
  on main `55bb2a2`): a paragraph keeps its space before at the top of a
  section's first page, as Word does; a Word shape (`wps:wsp`) draws its
  `a:ln` outline and its text box text sits inside the `bodyPr` insets;
  and a table with no `w:tblLayout`, an automatic `w:tblW` and no `w:tcW`
  is sized to its content (hanji writes every table this way).
- Draw an HWPX text's bold or italic synthetically when the face hanji chose
  has none, in the page display list and the PNG preview, as rhwp does. usvg
  synthesizes neither, so bold text was drawn regular wherever only a regular
  face was available (the client bundles one).
- `page::Page::new`, `page::Path::new`, `page::Group::new` and
  `page::Shadow::new`: the display list's structs are `#[non_exhaustive]`, so
  a caller that draws pages could not build one to test its drawing.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx#22 (`944ce69`,
  on main `73894d2`): header and footer paragraphs with a positioned frame
  (`w:framePr`, such as the page-number gallery's) are placed at their anchor
  instead of taking flow room, contextual spacing drops space between
  paragraphs of one style, a PowerPoint layout placeholder inherits the master
  placeholder of its type, and chart labels take the chart's `c:txPr` with a
  one-series chart showing its automatic title.
- Show an HWPX table that shares a paragraph with one run of text, and a
  DOCX table whose cells are wrapped in a shown single-cell content control
  (`w:sdt`), as ordinary GFM pipe tables instead of a `<keep kind="table"/>`
  placeholder. The mixed HWPX paragraph stays as an `hwpx:anchor` remainder;
  the cell's `w:sdt` shell stays as a `Wrap`. Nested tables, a row that
  starts or ends short of the grid (`w:gridBefore` / `w:gridAfter`), text on
  both sides of an HWPX table, and row-level or unshown content controls
  stay placeholders. Unwrapping a mixed-paragraph table also surfaces
  pictures the parent keep had hidden. Corpus keeps: 250 → 245 (hwpx `table`
  13 → 5, docx `table` 4 → 3; hwpx `drawing` 6 → 10).
- Show a DOCX or HWPX footnote or endnote whose body is ordinary text in
  one paragraph as `[^label]` at the reference and `[^label]: body` for
  the definition, instead of a `<keep kind="footnote"/>` /
  `<keep kind="endnote"/>` placeholder. Endnotes are labelled `e1`,
  `e2`, … so they do not collide with footnotes. Canonical form writes
  each definition after the block that first uses the label. The original
  run or Hancom control stays as a `Wrap`. Editing the definition
  rewrites the note's text and keeps the rest; deleting the `[^label]`
  removes the note and is reported; a note that was not in the file
  cannot be created. Notes that hold a table, drawing, content
  control, or several paragraphs stay placeholders. Tracked-change
  export refuses a change, move or deletion of a note. A footnote inside
  an HWPX drawing stays inside that drawing's keep. Corpus keeps: 268 →
  250 (docx `footnote` 7 → 1, `endnote` 3 → 1, hwpx `footnote` 10 → 0).
  The leftover footnote and endnote keeps are a content-control body
  (`Bug54849.docx`). `Atom::NoteRef` now carries that `Note` instead of a
  `String` label.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx main `73894d2`
  (S95.4 / rdocx 0.16.4, rpptx and oxml-layout 0.14.4: Word legacy/modern
  form-field authoring, mail merge, relationship/style preservation, body
  read/edit bounds, PowerPoint publisher bounds, CJK line measurement,
  rendering changes, plus an upstream merge).
- Corpus `<keep/>` placeholders went 268 → 241 since 0.7.0
  (`docs/keep-census.md`).

## 0.7.0 — 2026-10-28

- Show DOCX run-level tracked insertions and deletions (`w:ins` / `w:del`)
  whose inner text is one line as `<ins>…</ins>` / `<del>…</del>` (empty:
  `<ins/>` / `<del/>`) instead of `<keep kind="tracked-insert"/>` /
  `<keep kind="tracked-delete"/>` placeholders. Author, date, revision id
  and the original run XML stay as a `Wrap`. Editing the body rewrites
  `w:t` / `w:delText` and keeps those attributes; deleting the tag removes
  the mark and is reported; replacing it with ordinary text drops the mark
  and keeps the words. A new `<ins>` / `<del>` is refused (cannot invent a
  revision). Moves (`w:moveFrom` / `w:moveTo`), paragraph- or table-wrapping
  revisions, nested content the tags cannot hold, and paragraph-mark
  property revisions stay placeholders. hwpx and pptx refuse the tags.
  Corpus keeps: 315 → 284 (docx `tracked-insert` 17 → 0, `tracked-delete`
  14 → 0; `tracked-move` 2 unchanged).
- Show a Hancom equation (`hp:equation`) whose script is ordinary one-line
  text as `$…$` / `<math>…</math>` instead of a `<keep kind="math"/>`
  placeholder. Size, baseline, font, colour and the rest of the object stay
  as a `Wrap`. Editing the script writes it back to `hp:script` and keeps
  those attributes; Hancom's cached box (`hp:sz`) is left as stored, so an
  edited equation may display at its old size until Hancom lays the formula
  out again. Deleting the math removes the equation; a new `$…$` writes a
  new one (a guessed box). An empty script, one holding a newline, or one
  holding `</math>` stays a placeholder. docx OMML math is unchanged.
  Corpus keeps: 284 → 268 (hwpx `math` 16 → 0). The `number` keep in
  `eq-002.hwpx` (`hp:autoNum`) is left as-is.
- Show a single-paragraph DOCX field whose cached result holds a
  hyperlink (or another wrapper) and nested fields — a one-entry TOC's
  `PAGEREF` — as the same `Wrap` as #124/#130, including inside a shown
  content control. `begin`…`end` grouping no longer requires every sibling
  to be a run, so a blank leftover TOC that is only an empty hyperlink
  becomes one `<keep kind="field"/>` instead of four `field-part` keeps.
  Empty form fields, checkboxes, blank XE/TA, and parts that share a run
  with the result stay placeholders. An inline page break mixed with text
  (`w:br type=page` in a TOC heading) stays `<keep kind="break"/>`:
  `<pagebreak/>` is a paragraph. Corpus keeps: 319 → 315 (docx
  `field-part` 4 → 0; `field` 73 and `break` 2 unchanged).
- Show a DOCX content control (`w:sdt`) whose displayed value is text as
  ordinary paragraphs and runs instead of a `<keep kind="content-control"/>`
  placeholder: rich and plain text, a combo box or drop-down, a citation,
  a bibliography, and a `docPartObj` (heading TOC, bibliography gallery).
  The `w:sdt` / `w:sdtContent` shells and `w:sdtPr` / `w:sdtEndPr` stay as a
  `Wrap`. Editing the text keeps the control properties; deleting all of
  an inline control's text, or the first or last paragraph of a block
  control, removes it and is reported. Joining a paragraph onto a block
  control expands the control to the whole joined paragraph. Dates
  (`fullDate` in `sdtPr`), checkboxes, pictures, repeating sections,
  data-bound controls
  (`w:dataBinding`), and controls still showing placeholder text
  (`w:showingPlcHdr`) stay placeholders, as does a parent that contains
  any of those nested. Row- and cell-level controls the table model
  cannot hold stay inside a table placeholder. Comments inside a shown
  control stay `<comment>` balloons. Corpus keeps: 327 → 319
  (docx `content-control` 19 → 5; unwrapping a heading TOC `docPartObj`
  also surfaces inner leftovers the parent keep had hidden: `field` 72 →
  73, `field-part` 0 → 4, `break` 1 → 2).
- Show a DOCX comment whose body is ordinary text as
  `<comment>…</comment>` at the balloon instead of a
  `<keep kind="comment"/>` placeholder. The commented range is ordinary
  text (range start/end stay remainder markers); author, date, initials,
  threading and resolved state stay in `comments.xml` and the extended
  parts. Editing the body updates the comment part; editing the anchored
  text keeps the anchors; deleting the `<comment>` marker removes the
  comment and its extended-part entries and is reported; deleting the
  anchored range leaves a point comment. Replies, rich balloons (tables,
  images) and mixed runs stay placeholders. Tracked-change export refuses
  a change to the balloon. Corpus keeps: 345 → 327 (docx `comment` 18 → 0).
- Show a DOCX complex field whose cached result spans paragraphs (TOC,
  INDEX, TOA, and similar) as ordinary editable paragraphs instead of
  `<keep kind="field-part"/>` placeholders. The instruction stays as one
  `Wrap` remainder entry: `begin`…`separate` on the first paragraph and
  `end` on the last (`end_path`). Editing result text is allowed; adding
  or removing a paragraph strictly inside the range is written back when
  it can be placed faithfully; deleting the first or last paragraph
  removes the field and is reported; splitting a boundary paragraph
  keeps begin and end with the pieces that still hold them; reordering
  the ends is refused, as are tracked changes inside the range.
  Nested single-paragraph fields in the result (a TOC entry's `PAGEREF`)
  keep the existing wrap. Blank, unmatched, or shared-run spanning fields
  stay placeholders. Corpus keeps: 357 → 345 (docx `field-part` 12 → 0).
- Show a DOCX legacy form field's cached result as text when it is not
  blank (`FORMTEXT` / `FORMDROPDOWN` with `w:ffData`), the same way
  ordinary fields already are: editing it replaces the result and keeps
  the instruction, `ffData` and the form bookmark. Empty `FORMTEXT`
  (padding spaces) and `FORMCHECKBOX` (no cached result; state is in
  `ffData`) stay `<keep kind="field"/>` placeholders. Corpus keeps
  unchanged: 357 (docx `field` still 72 — the leftovers are empty form
  fields, checkboxes, and blank XE/TA).
- Corpus `<keep/>` placeholders went 357 → 268 since 0.6.0
  (`docs/keep-census.md`).

## 0.6.0 — 2026-10-26

**Breaking changes**

- Public library types that may grow now carry `#[non_exhaustive]` (Google
  Rust Style Guide; deferred from #122). Matches on those enums need a `_`
  arm (`&_` when matching a reference). Struct literals and functional
  record update (`Foo { x, ..Default::default() }`) from outside the
  defining crate no longer compile: use a constructor, or `Default` and
  then assign fields. Closed ontologies (`Format`, `DocType`, two-state
  enums, SVG path/stroke enums, `ColorBase` / `Tint`, `Tag`,
  `PreviewSource`, `DocumentKind`) are unmarked.

- Show XLSX merged cells as editable `<merge range="A1:B2"/>` lines instead of
  a `<keep kind="merged-cells"/>` placeholder. Each rectangle can be kept,
  added, removed or retargeted. Sheets with more than 1024 merges, or with
  overlapping or single-cell merges, stay placeholders. Corpus keeps: 374 →
  357 (`xlsx` merged-cells 18 → 1).
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx main `45ac63f`
  (S95.2 and S95.3 / rdocx 0.16.3, rpptx and oxml-layout 0.14.3: Word
  content-control shells and typed payloads, custom XML data binding, template
  grammar, numbering navigation, PowerPoint authoring and table-row paint,
  bounded edit scans, stricter validation).
- Lay out PPTX, DOCX and HWPX pages as a display list (`hanji_preview::page`):
  glyph ids with their outlines, paths, images and groups, in hanji's own
  types, from a package or from a revision's text and remainder. For viewers
  that draw pages themselves instead of showing SVG or PNG.
- Read a DOCX field's cached result as text when it is text in one paragraph
  (page numbers, caption `SEQ` numbers, cross-references, `HYPERLINK` fields)
  instead of a `<keep kind="field"/>` placeholder. Editing it replaces the
  cached result and keeps the instruction; deleting all of it removes the
  field and is reported; splitting it across paragraphs, and tracked changes
  inside it, are refused. Legacy form fields, fields with no or a blank
  result, and fields spanning paragraphs stay placeholders. Corpus keeps:
  387 → 374 (DOCX `field` 85 → 72; `field-part` 12 unchanged).
- Count the `<keep/>` placeholders of every corpus file, with a committed
  baseline and a test that fails when it is stale. Since that baseline the
  count has gone 387 → 357.
- Adopt the Google Rust Style Guide as hanji's base, reformat the tree with
  the guide's rustfmt options, and check formatting in CI. `#[non_exhaustive]`
  on public library types, deferred from that adoption, is applied in this
  release (see Breaking changes).
- Show `###########` for XLSX date and time formats on serials past
  9999-12-31, as Excel does, instead of panicking on huge values (`1e300` as
  `yyyy-mm-dd`), and stop long `ss.000…` runs from showing float noise or the
  wrong date.
- Stop XLSX percent formats from panicking in display text and previews when
  scaling leaves f64's range (`0%` on `1e307`, or hundreds of `%` signs):
  the decimal point is moved in the digits instead.

## 0.5.0 — 2026-10-21

- Stop XLSX fraction formats with long denominators (`?/??????????`) from
  panicking or spinning for minutes per cell in display text and previews.
- Stop the formula tokenizer from panicking on an unclosed `[` in model-written
  formulas and in imported XLSX defined names or cell formulas.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx main `562aefb`
  (S95 and S95.11: Word authoring APIs, stricter Word/PowerPoint value
  validation, typed content controls, imported chart types). PPTX previews now
  also hide master shapes when the slide itself sets `showMasterSp="0"`.
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx main `66611b3`
  (S94, including zip 9.0.3+, plus S93 and sinteric/rdocx#20).
- Advance the rdocx/rpptx/oxml-layout family to sinteric/rdocx main `6725e96`
  (S92).
- Bump rhwp from sinteric/rhwp `260c6df` to main `d2fdbebf` (zip 9.0.4).
- Warn when a pie or doughnut category legend is omitted because the chart is
  too small, in DOCX and PPTX preview JSON/HTML and the CLI, without changing
  the source document.
- Bump the pinned Rust toolchain from 1.99.0 to 1.99.1 (`rust-toolchain.toml`,
  `.mise.toml`, and CI). The workspace `rust-version` remains 1.99.
- Move hanji-package, hanji-docx, the rdocx family, rhwp, and
  `validation/office-kit` from yanked zip 8.6.0 to zip 9.0.3+ (lockfiles resolve
  9.0.4; CI still uses `--locked`).
- Size the wasm32 linear stack at 16 MiB so S92 table-style parsing does not
  trap in debug wasmtime.

## 0.4.0 — 2026-10-14

- Export a Document in its other format (`docx` ↔ `hwpx`) through the CLI
  and store API, with a conversion report of what did not cross.
- Preserve PNG page content at very low resolutions. Bound decoded image
  resources in DOCX and shared preview output. Draw DOCX GIF first frames as
  static previews and diagnose animation as a first-frame approximation.
- Restore later-page vertical space for selected DOCX stories. Preserve DOCX
  shorthand-RGB watermarks and rounded PPTX preset corners through the pinned
  renderer.
- Preserve worksheet theme colors and tints, authored indentation, and
  ZWNJ/ZWJ joiners without fallback spacing or extra numeric overflow.
- Create missing DOCX style tables when paragraph-style edits require them.
  Keep each HWPX tab’s stored XML with that tab when nearby tabs change.
- Preserve CDATA text in DOCX and PPTX imports. Discover DOCX preview fonts
  from CDATA runs. Parse literal CDATA in the pinned renderer instead of
  treating markup as text.
- Refuse unchanged PPTX connectors whose targets were deleted. Detach a
  connector in the same export when its attached target is deleted and the
  endpoint is rewritten as a point.
- Refuse XLSX row insertions that would overflow ordinary cells. Update
  cross-sheet chart sources when worksheet rows move.
- Bump rhwp from sinteric/rhwp `fed548c` (0.8.6) to main `260c6df` (0.8.7 plus
  Hanji fork contracts). Advance the rdocx/rpptx/oxml-layout family through
  S90. Pin the workspace `rust-version` and toolchain at 1.99.
- Bound hosted CI concurrency and Rust cache writes. Manage plugin-validation
  tools through mise and pnpm.

## 0.3.0 — 2026-10-04

- Require `reimport --base-rev N` (the exported revision) or an explicit
  `--replace-head`. A stale base refuses before changing the store, including
  XLSX cell-only changes. Add checked re-import library APIs; retain the
  original methods as documented authoritative replacements.
- Add experimental DOCX and HWPX page previews through the reusable library
  and native CLI, with SVG, PNG and HTML output from exported revision bytes.
  File previews remain unstored and leave their source bytes unchanged.
- Add a shared document-byte/page-buffer API, font provenance, actual missing
  character reports and rendering diagnostics. Keep existing PPTX APIs and
  slide output names; add page counts/names for DOCX and HWPX.
- Include bounded XLSX worksheet windows in the CLI, with cached formula
  status, explicit resource budgets and diagnostics for omitted features.
- Use immutable fork sources for the compatible rdocx/rpptx/oxml-layout family
  and rhwp. Enable HWPX by default and cover it in byte-only CI checks.
- Correct varied pie/doughnut category colors and category legends through
  the pinned renderer, with a real Korean-deck regression. Rebind grouped
  ordinary glyphs with their drawing font’s IDs/advances while preserving
  compatible word spacing; retain rich cluster positioning with a warning.
- Preserve usable DOCX vertical-page bounds around tall headers and footers.
  Select HWPX Latin drawing fallbacks by actual character coverage so sparse
  Korean alias fonts do not lose digits and punctuation.
- Scope HWPX HTML page IDs and local SVG/CSS fragment references so repeated
  clip, paint and filter definitions do not bind across pages.
- Align the CLI/workspace and plugin version at 0.3.0. Document the preview
  support matrix and measured limitations in `PREVIEW.md`. DOCX/HWPX remain
  experimental; this release does not claim the native fidelity target.
