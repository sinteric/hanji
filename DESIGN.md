---
status: draft
date: 2026-09-29
measured: library and project facts below were checked 2026-09-28/29 against crates.io, npm, PyPI, GitHub and project docs; the §5 syntax choices were measured by fluency rounds 1–4 (2026-09-28, two Claude models) and the Presentation geometry by round 5 (2026-09-29, the same models); direct formatting (§10 item 10, proposed) by round 6 (2026-09-30, the same models); inline page/column breaks, xlsx shapes/groups and dataBar CF by round 7 (2026-11-10, Sonnet 5.5, Haiku 5.5, Sonnet 4.6); Document pictures by round 8 (2026-12-03, the same models); Presentation tables by round 9 (2026-12-04, the same models); Document form fields by round 10 (2026-12-04, the same models); charts by round 11 (2026-12-04, the same models); Spreadsheet pictures by round 12 (2026-12-05, the same models); a Presentation slot's picture, table or chart by round 13 (2026-12-05, the same models); Presentation fields with no text yet (slide numbers, dates) by round 14 (2026-12-05, the same models); Word equations (docx math, §10 item 20) by round 15 (2026-12-05, the same models); SmartArt in Presentations by round 16 (2026-12-05, the same models); the preview font system (§7.1) by font files, engine sources and secondary licence sources (2026-10-01); the remainder anchoring (§10.3) by the remainder prototype (2026-09-28, 13 docx); nothing here has yet been opened in real Office by this project
---

# hanji — office documents for LLM agents (design)

A text format and a toolchain that let a language model **read, write and edit
office documents** — Documents, Presentations and Spreadsheets, new or
existing — with export and preview, **without losing what the format does not
model**.

The name is 한지, Korean mulberry paper, known for lasting ("지천년 견오백" —
paper a thousand years, silk five hundred): rule 1 below. Package names,
checked 2026-09-29: `hanji` is free on crates.io and PyPI; on npm it is taken
by an unrelated CLI library, so JavaScript packages use a scope.

## 1. The problem

Agents are asked to draft a report in the company template, update last
month's deck with this month's numbers, fill a Korean government form, or fix
a spreadsheet. Today each of those is one of:

- **Generate from scratch** (pandoc, docx/pptxgenjs builders): no existing
  files, no templates beyond styles, and the result is thrown away the moment
  a person polishes it in Office.
- **Edit the package XML directly**: the model reverse-engineers OOXML every
  time; slow, token-heavy, and a single misplaced element produces Word's
  "unreadable content" prompt.
- **Operation APIs over the file** (Office.js, SuperDoc, rhwp's MCP tools): the
  file stays intact, but the model addresses content by index/ID through many
  tool calls and cannot simply rewrite a paragraph.

None of them gives the model what it is actually fluent in — text it can read,
write and edit — while guaranteeing that everything else in the file survives.

## 2. Ground rules

1. **Preserve what is not supported.** Anything in a file the format does not
   model survives every edit cycle — by the model, by the system, or by a
   person in Office — unless it is unsafe (§8). When something cannot be
   preserved, the operation refuses and says why; it never drops silently.
2. **LLMs read, write and edit it fluently.** Fluency is a design input, not a
   test at the end (§6).
3. **Existing and new files follow one path.** A new file is an existing file
   that starts from a blank or template package.
4. **Export and preview.** Preview renders exactly the bytes export would
   produce.
5. **Preview fidelity above 90%** of what the native application shows, for
   both new and existing files. Past the point where fidelity costs messy work,
   people polish in Office and rule 1 keeps their polish.
6. **Rules 3–5 are implementation work, but the design must make them
   possible now.** Rule 1 and rule 5 together decide the architecture (§4).

Found while testing the rules, and adopted:

7. **A person's edits come back in.** A file polished in Office is re-imported;
   changes to modelled parts appear in the text, and a pending model edit
   is merged (on the text) or refused — never guessed. Re-import checks the
   exported base revision and refuses if newer changes were committed,
   unless authoritative replacement is explicitly requested.
8. **The model sees what it cannot edit.** Unmodelled content appears in the
   text as a placeholder the model keeps; deleting one is an explicit act.
9. **Preserved content can be unsafe.** Active and remote content is
   neutralised on import; hidden content is surfaced before export (§8).
10. **Format scope is decided up front.** Ruled 2026-09-28 — in: docx,
    pptx, xlsx, hwp/hwpx (binary .hwp as HWPX through rhwp, §5.6); later
    or out: odt/odp/ods, legacy binary doc/xls/ppt, Google formats
    (reachable by exporting them to OOXML).
11. **Large files need partial views** — a 100-page Document or a 100k-row
    Spreadsheet is never one text blob in a prompt.

## 3. Terms and non-goals

**Office types:** **Document** (word-processing; ODF "text document", OOXML
WordprocessingML; reflowable), **Presentation** (deck), **Spreadsheet**
(workbook). Markdown and Typst are not office types and are out of scope.

| Term | Meaning |
|---|---|
| **model** | The canonical text of one office file in this project's format — what the model and people edit |
| **remainder** | Everything an imported file holds that the model does not represent, stored as structured entries anchored to model elements (not as a zip) |
| **home format** | The package format a file exports to (docx, hwpx, pptx, xlsx) |
| **template** | The package a new file starts from; supplies styles, layouts, theme, page setup |
| **placeholder** | `<keep …/>` in the text — a visible handle on a remainder entry |
| **import / export** | package → model + remainder / model + remainder → package |

**Non-goals**

- **No conversion across types.** Presentation → Document (or the reverse) is
  not supported. *Generation* is different and fine: a model writes a new
  Presentation using a Document as a source.
- Not an Office editor, not a pixel-perfect renderer, not a macro runtime.
- **No conversion within a type either** (docx ↔ hwpx; dropped 2026-12-03,
  §5.5). A Document is exported in its own home format only.

## 4. Architecture — the model is the truth, the remainder keeps the rest

```
            import (split)                    export (recombine)
package ─────────────────────► model text ──────────────────────► package ──► preview (render)
                         └───► remainder  ───┘        ▲
                                                      │ edits (model: edit/apply_patch/write; person: editor)
```

- **What is stored:** the model (canonical text, revisioned) + the remainder +
  home format + template. The package is not stored as the truth.
  *Why not the package:* reading or editing it needs an unpacking layer (zip,
  parts, relationships) at every step, and diffs, merges and reviews of a
  package are unreadable. Text is what the model edits and what merges well.
  *Counter-evidence to keep in mind:* SuperDoc moved the other way (V1 used a
  ProseMirror tree as truth; V2 is OOXML-native, because "a DOCX is a package
  of related XML parts … rather than one editor tree"). Their reason is an
  interactive editor with collaboration over the whole package; ours is agent
  text editing plus a remainder. The remainder's anchoring (§5) is where that
  choice will be tested hardest. §10.3 gives the chosen anchoring and its
  measured residual losses ([REMAINDER.md](prototype/remainder/REMAINDER.md)).
- **Import** parses the package with a format engine, emits the model text,
  and moves everything unmodelled into the remainder, anchored to the model
  element it belongs to (block, run range, slide, shape, cell range).
- **Export** writes the model through the engine and re-inserts every
  remainder entry at its anchor. **Preview** renders the exported package
  with the engine's renderer — same bytes, so preview and export cannot drift.
- **Identity without IDs in the text.** Edits are exact spans against a known
  revision (read-before-edit), so the system knows which blocks and runs
  changed and re-anchors remainder entries by diff. Only placeholders carry
  visible IDs. A whole-file rewrite is aligned block-by-block by diff. A
  list of edits is applied in order, each `old` matched once in the text
  the edits before it leave, and the text is checked once, after the last
  edit (the owner, 2026-12-05): one change that must stay consistent, a
  chart's categories and its series, may span edits. The list is one change
  in placing the remainder too (§10 item 23): its edits become spans of the
  revision's text, none meeting another (an edit of what an earlier one
  wrote, or right beside it, joins that span), and the remainder is placed
  once against the text after the last edit, each span aligned exactly as a
  single edit's. So an object one edit cuts and another pastes, the same
  tag, is moved with its own XML, whichever edit comes first; a tag pasted
  twice is still a copy, and one cut and not pasted is still reported. A
  refusal points at the final text's line and column; an `old` that does
  not match names its edit; an entry that cannot be placed is refused for
  the list, not for one of its edits.
- **Human polish.** A file edited in Office is re-imported as a new revision:
  modelled changes show up as a text diff; remainder changes are kept
  silently. `reimport --base-rev N` names the revision exported for editing;
  it must still be the head, or re-import refuses without changing the store.
  The file's provenance is supplied by the caller. `--replace-head` explicitly
  replaces the current text and remainder; neither mode merges already
  committed revisions. A pending model edit submitted after re-import is
  rebased as a text merge, or refused when its target no longer exists.
- **Laws (from bidirectional transformations / lenses), as tests:**
  - *GetPut:* import then export with no edit returns the original —
    XML-equivalent per part (canonicalised), since byte identity does not
    survive a split and recombine. Geometry is exact too: a Presentation shows
    each box rounded, and a number left as shown keeps the stored EMU, so an
    unchanged `a:xfrm` is not touched (§5.3).
  - *PutGet:* after any edit, importing the exported file shows exactly the
    text that was written, in canonical form (§5.1). The write returns that
    text, so the model sees, for example, rounded numbers, ids on new objects,
    and a group's objects after the group was moved.

## 5. The format

### 5.1 Rules for all three types

- **Markdown for prose; a small closed set of HTML-like tags for what markdown
  cannot express.** Every tag has a schema; the set is closed, extensible only
  by a host through a registered schema (e.g. a citation tag).
- **Canonical form, re-applied on every write:** no hard wrapping (one
  paragraph = one line), no table padding, `1.` for every ordered item, fixed
  attribute order, numbers as shown (whole points, §5.3). *Why:* a formatter that re-pads a table or renumbers a list
  turns a one-cell edit into a whole-table rewrite, and the model's next exact
  `old → new` edit stops matching.
- **Local, never counted.** Nothing requires the author to count columns,
  spans or items.
- **Formatting by name only** — the file's own paragraph/character/table
  styles, slide layouts, cell styles and number formats. Direct formatting
  (a colour, a font size) is remainder: preserved for people, not edited by
  the model. *Proposed replacement (§10 item 10, round 6):* formatting is
  named styles plus a small fixed vocabulary of direct properties, one for
  all four formats, written as `key=value` attributes (not CSS):
  - paragraph `align`, `indent-left`, `indent-right`, `first-line` (negative
    is a hanging indent), `space-before`, `space-after`, `line-spacing`
    (`160%`, `14pt`, `"at-least 14pt"`); text `font`, `size`, `color`,
    `bold`, `italic`, `underline`, `strike` (in running text the marks
    `**`, `*`, `<u>`, `~~`); box `fill`, `border` or `border-top`/`-right`/
    `-bottom`/`-left` (`"<width>pt <style> <colour>"`, style solid, dashed,
    dotted, double, dash-dot, dash-dot-dot, or `none`), `valign`; xlsx
    `indent` in levels.
  - Lengths in points with `pt`, at most two decimals. Colours `#RRGGBB` or
    theme names `tx1 bg1 tx2 bg2 accent1`…`accent6 hlink`, kept as names:
    `accent1+40%` lighter, `accent1-25%` darker (Office's presets),
    `accent1*` any other transform, `/55%` opacity.
  - Shown and kept, not writable: `fill=gradient|pattern|picture`, border
    styles `triple`, `thin-thick`, `thick-thin`, `wave`, `3d`, and `accent1*`;
    left as written they keep the stored XML, and they may be replaced by a
    writable value. Refused: gradients and patterns as values, diagonal
    cell borders, shadows and other effects, highlight, character spacing.
  - One spelling: `hanji-format`'s `vocab` module parses every value a
    text writes and writes it back canonically (lengths in hundredths of a
    point, `0.34pt`; colours with their tint and opacity; borders; fills;
    line spacing; flags; `key=value` lists, a value quoted only when it
    holds a space), so each format's engine maps the same values to its
    XML.
  - Keep rule, as for `box` (§5.3): a value left as shown keeps the stored
    XML; a changed value writes that property only, as direct formatting.
    The write returns the canonical text (rounded and snapped values shown,
    §5.2 lifting re-applied).
  - Per kind (owner, 2026-09-30): flow documents show named styles and the
    direct properties that differ from them (§5.2); Presentations show
    every object's effective formatting inline (§5.3); Spreadsheets show
    formatted ranges (§5.4).
- **Placeholders:** `<keep id="k3" kind="drawing" summary="org chart, 5 boxes"/>`
  (block or inline). The model may move or delete one explicitly, and in a
  Presentation resize it by its box (§5.3); it never alters its content, and
  never creates one. (A Presentation's pictures are not placeholders: they
  are `<picture/>` lines, §5.3.) A model reads only the summary, so it says
  what is hidden, in at most 80 characters: the object's own description
  or what it is and its first text (`text box: …`, `group of 16 text
  boxes: …`, `chart: pie "Sales"`, `table 4×12, empty (gridBefore/gridAfter)`,
  `btn: 명령 단추`, `picture with no image, 56.7×56.7pt`, `video:
  media1.mp4 (Intro)`), and a field its outer instruction and result
  (`field XE "index" (empty)`, `empty field`). Neither the id nor the kind
  depends on it.
- **Validator errors are written for the model:** line and column, the
  expected form, and the allowed names (styles, layouts, fields). Every
  error names the characters a reader cannot see or tell from a space by
  code point, as `⟨U+2007 FIGURE SPACE⟩` or `⟨U+F076 private use⟩`
  (whitespace variants, invisible and format characters, private use,
  controls), and an `old` that misses only by them is told where it would
  match. The text keeps them as they are: marking them in the read view
  would change the text edits match against (GetPut).
- **Front matter** names the type, home format, template and schema version.
  Every file carries its schema version; migrations are part of the toolchain
  from day one.

**Shared inline core:** text, `**bold**`, `*italic*`, `~~strike~~`, `<u>`,
links, footnote references `[^1]`, math `$…$` or `<math>…</math>` (→ OMML /
HWP equation), line break `<br/>`, Document page/column break `<pagebreak/>` /
`<columnbreak/>` inside a paragraph, `<comment>…</comment>` (a DOCX comment
body), `<ins>…</ins>` / `<del>…</del>` (a DOCX tracked insertion or
deletion), `<textbox>…</textbox>` (a DOCX text box of several
paragraphs, §5.1), `<field name=…>value</field>` (a form field: Word's legacy form
fields and HWP form objects today, §10 item 15), `<field type=slidenum/>`
(a Presentation's slide number or date whose result PowerPoint computes,
§10 item 19; a Presentation's `<field>` takes a `type` only, a Document's a
`name` and a value, and each grammar refuses the other's), `<line/>` (a line
drawn on a docx page, with no attributes, §10 item 22; a Presentation's line
is its own `<line …/>` object line, §5.3), inline `<keep/>`.

- **New links (docx, hwpx):** `[words](address)` is written as the format's
  own link: a `w:hyperlink` with an external relationship, or a `HYPERLINK`
  field whose begin and end controls stand around the words. The stored text
  then shows the words only, because that is what a read of the exported file
  shows (PutGet): the engine's `complete` moves each link from the text into
  the remainder, and `Changed::notices` names its address. Only `http://`,
  `https://` and `mailto:` addresses are written, so an edit cannot plant a
  link that opens a file or runs a script. A link over exactly the words of a
  link the file has changes that link's address; one over part of them, or
  one that would cut a field, a content control or a text box, is refused.
  Word has no tracked form of a new link, so an export with tracked changes
  is refused after one. A pptx has no such links yet.

- **Fields (docx):** a field whose cached result is text in one paragraph (a
  page number, a caption's `SEQ`, a cross-reference, a `HYPERLINK` field) is
  read as that text, as a hyperlink's text is; the instruction and the
  field's parts stay in the remainder around it (a `Wrap` entry: `w:fldChar`
  runs from `begin` to `separate`, and the `end` run; or the `w:fldSimple`
  element). Editing the text replaces the cached result and keeps the
  instruction, so Word may compute it again when it updates fields.
  Deleting all of it removes the field, and the report says so; a
  single-paragraph result split across paragraphs is refused, and so is any
  tracked change inside a field (§10.2). A field whose `begin` and `end` sit in
  different paragraphs (a table of contents, INDEX, TOA) is the same wrap:
  the result paragraphs are ordinary paragraphs (nested `PAGEREF` /
  `HYPERLINK` fields in a TOC entry use the single-paragraph rule), and
  the begin (first paragraph) and end (last paragraph) stay in the
  remainder (`end_path` is the last paragraph). Editing text inside those
  paragraphs is allowed; adding or removing a paragraph strictly between
  the first and last is written back when placement can do so faithfully,
  otherwise refused. Deleting the first or last paragraph of the range
  removes the whole field and is reported; splitting a boundary paragraph
  keeps begin and end with the pieces that still hold them (the new
  paragraph is inside the field); moving content so the boundaries are no
  longer in order is refused.   Nested single-paragraph fields in a result (a TOC entry's `PAGEREF`,
  including when the outer field is one paragraph and the entry is a
  hyperlink) use the same wrap. A field stays a `<keep/>` when its result
  is not text to edit: no result or a blank one (an index entry), or parts
  sharing a run with the result. A
  blank field whose result is only a hyperlink wrapping an empty nested
  field is one `<keep kind="field"/>`, not four `field-part` keeps.
- **Form fields (docx):** Word's legacy form fields (`FORMTEXT`,
  `FORMCHECKBOX`, `FORMDROPDOWN`, with `w:ffData`) are `<field …>`, empty or
  not, the name first: `<field name="Text2" max=5 hint="다섯 글자">ABCDE</field>`,
  `<field name="Check1" type=checkbox checked/>`,
  `<field name="Size" options="소|중|대">중</field>`. What the field takes is
  shown as Word sets it (`type=number|date|…`, `max`, `format`, `options`,
  `hint` for the status text, `disabled`) and never changes; only the value
  is written. The field's parts (`ffData`, the instruction, its bookmark)
  stay in a length-1 wrap. Word's behaviours, probed in Word for Mac 16 on
  2026-12-04: a value is one result run with the first result run's
  properties; an empty one is Word's five EN SPACE runs (the default is not
  put in); a case format (`UPPERCASE`, …) is applied; a check box is
  `w:checked` or `w:checked w:val="0"`; a drop-down's choice is
  `w:result` and the option's text. Where Word quietly changes a value
  (cutting it at `max`, turning a non-number into `0`), hanji refuses it with
  the reason, and so it does for an option not offered, a disabled field's
  value, a changed `max` or option, and a field the file does not have.
  Deleting a field removes its parts; a moved one takes them along; a value
  is not written as a tracked change. A field Word left unnamed has no
  `name`. A form field whose parts share a run with other text, or whose
  result holds more than text, stays a `<keep/>`.
  Content controls (`w:sdt`) whose state is not their text are the same
  tag, `name` the control's title (`w:alias`; a `w:tag` stays in the
  remainder, an untitled control has no `name`): a date picker
  `<field type=date format="M/d/yyyy">4/16/2013</field>` (`format` is
  `w:dateFormat`), a combo box or drop-down still showing its placeholder
  `<field name="DropDownTitle" options="DropdownOption1|DropDownOption2"></field>`
  (the options are the display texts; Word's own "Choose an item." entry,
  the first item without a display text, is not one), and a plain-text
  control bound to a document property in `docProps/core.xml` (title,
  subject, creator, description, keywords, category, content status)
  `<field name="Author">This is the Author</field>`. An inline control's
  `w:sdt` is the length-1 wrap; a block control around one paragraph keeps
  its `w:sdt/block` wrap and the field's wrap holds its `sdtPr` and the
  paragraph's runs, so the field stays alone in that paragraph (other text
  there, or moving it to another paragraph, is refused; deleting the line
  deletes the control). A content-locked control is `disabled`. Word's
  behaviours, probed in Word for Mac 16 on 2026-12-05: on opening, Word
  shows a date picker's text, not `w:fullDate`, so a date is written as
  both, the text in the format and `fullDate` as
  `YYYY-MM-DDT00:00:00Z`; a value is accepted only if it reads in the
  format (`d`, `dd`, `M`, `MM`, `yy`, `yyyy`, English `MMM`/`MMMM` and
  `ddd`/`dddd`, quoted literals) and is written as Word prints it, and a
  control whose format has anything else stays a `<keep/>`. On opening,
  Word rewrites a bound control's text from `core.xml`, so a value is
  written to both, and to every other control bound to that property, in
  the document's keeps, headers, footers and notes as well; shown controls
  of one property that disagree are refused, and a control whose text
  disagrees with `core.xml` in the file stays a `<keep/>`. Choosing an
  option removes `w:showingPlcHdr` and writes the option's text in a run
  without the `PlaceholderText` style, so the control is an ordinary shown
  combo box or drop-down from then on (§5.2 **Content controls**); a
  combo box takes free text too, a drop-down only its options. Emptying a
  date or a bound control would show Word's placeholder again; that is
  refused, as is a value change in a tracked export.
- **Form fields (hwpx):** HWP form objects (양식 개체) that hold a value
  are the same `<field …>`: an edit box (`hp:edit`) is
  `<field name="Edit" max=10>홍길동</field>`, its value the `hp:text`; a
  check box (`hp:checkBtn`) is `<field name="CheckBox" type=checkbox
  checked/>`, its value `value="CHECKED|UNCHECKED"`; a combo box
  (`hp:comboBox`) is `<field name="ComboBox" options="봄|여름">봄</field>`,
  its options the `hp:listItem`s (`displayText`, or `value` where that is
  empty), its value the item whose `value` is `selectedValue` (empty when
  that is). What the object takes is shown and never changes: `max` for a
  `maxLength` below Hancom's no-limit 2147483647, `type=number` for
  `numOnly="1"` (digits only), `disabled` for `enabled="0"`,
  `editable="0"` or an edit box's `readOnly="1"`. Only the value is
  written, into the object's own attribute or `hp:text`; a combo box
  stores the chosen item's `value`. The object stays in a length-1 wrap
  with everything else (caption, look, size, `hp:pos`); left as shown it
  is written back byte for byte. A value the object does not take, an
  option not offered, a disabled object's value, a changed attribute and
  a field the file does not have are refused; deleting a field removes
  its object, and a moved one takes it along. Stay `<keep
  kind="form-control"/>`: a push button (`hp:btn`, no value), a radio
  button (`hp:radioBtn`), a list box and a scroll bar; a check box whose
  `value` is `INDETERMINATE`; a combo box whose `selectedValue` is free
  text no item holds; an edit box of more than one line. The radio
  button, an editable combo box's free text and the check box's caption
  need the shared model to grow (`type=radio` with its group, `editable`,
  `label`), which waits on the docx form field code (§10 item 15) taking them. The
  value attributes follow the OWPML model (`hancom-io/hwpx-owpml-model`,
  checked 2026-12-05). Hancom Office HWP for Mac 12.30 opened a filled-in
  export of `form-01.hwpx` without a repair prompt and showed what was
  written (2026-12-05, against the original side by side): the check box
  ticked in the original showed unticked, the edit box showed `홍길동`
  where the original showed its caption `Edit1`, and the combo box showed
  its one item `계절 선택`, as the original also does, so a change of
  item is not yet seen in Hancom.
- **Fields (pptx):** a DrawingML text field (`a:fld`: a slide number, a
  date/time) whose cached `a:t` is not blank is read as that text, as a
  run's is; the field's id, type, `a:rPr` and `a:pPr` stay in the remainder
  around it (a `Wrap` entry). Left as it is, the field is written back byte
  for byte. Typing over its text ends the field, as PowerPoint does (probe
  P4, round 14): text edited to anything else becomes a plain run (`a:r`)
  with that text and the field's `a:rPr`, and the report names the field
  (`field type=datetime1`) and says it was replaced by text (in a table cell or a group's shape, whose text the table's or
  group's entry holds, the field becomes plain text the same way but the
  report does not name it yet); changing only its marks or formatting
  keeps it. Deleting all of
  it removes the field, and the report says so; a result split across
  paragraphs is refused. A field whose cached text is missing or blank, of
  a type PowerPoint computes (`slidenum`, `datetime`, `datetime1` …
  `datetime13`, `datetimeFigureOut`), is the inline tag
  `<field type=slidenum/>`, its `type` the `a:fld type` verbatim, wherever
  its paragraph is: a slot (a slot holding only the field is its marker
  and the tag on the next line, `::number box="…"::` then
  `<field type=slidenum/>`), a shape, a group's shape, a table cell, the
  notes; mid-sentence too (`페이지 <field type=slidenum/> / 12`). Its id,
  `a:rPr`, `a:pPr` and cached `a:t` stay in the remainder (a `Wrap` over
  the tag; in a group's shape or a table cell, the shape's or table's
  entry), so the tag left as it is writes the field back byte for byte.
  Changing `type` rewrites the type and keeps the id and `a:rPr`; deleting
  the tag removes the field, and the report says so (a slot left with no
  text is left out, its empty placeholder kept). A new tag writes an
  `a:fld` as PowerPoint's *Header & Footer* does (probe P1): a new
  `{GUID}` id (a slide number in a `::number::` slot takes the id of the
  layout's slide number field, as PowerPoint gives it), the `type`, the
  `a:rPr` of the run it is written in (its `lang` decides how PowerPoint
  shows a date, P2), and an empty `<a:t/>`, which PowerPoint fills when it
  next saves the file (P3), so the text read back shows the tag again. A
  run split by a new tag mid-sentence keeps its `a:rPr` on both sides. A
  `type` PowerPoint does not compute, a `<field>` without a type or with a
  Document field's attributes, and the tag in an attribute value (a
  picture's `alt`, a `name`) are refused with the reason, the types
  listed. Stay a `<keep kind="field"/>`: a blank field of a type
  PowerPoint does not compute (P3: it keeps such a field and does not fill
  it), and a field holding more than `a:rPr`, `a:pPr` and `a:t`. Behaviours
  probed in PowerPoint for Mac 16 on 2026-12-05
  ([fluency/round14/CANDIDATES.md](fluency/round14/CANDIDATES.md)).
- **Comments (docx):** a comment whose body is ordinary text in one
  paragraph (no table, drawing, tracked change or reply) is
  `<comment>body</comment>` at the balloon (`w:commentReference`). The
  commented range is ordinary editable text; `w:commentRangeStart` /
  `w:commentRangeEnd` stay markers, so overlapping comments do not have
  to nest. Author, date, initials, `annotationRef`, threading and
  resolved state stay in `comments.xml` and the extended parts
  (`commentsExtended`, `commentsIds`, `commentsExtensible`). Editing the
  body rewrites the comment's `w:t` and keeps the rest of that part;
  editing the anchored text keeps the anchors. Deleting the `<comment>`
  marker removes the balloon, the range markers and that comment's
  entries in the comment parts, and the report says so. Deleting the
  anchored range and leaving the marker is a point comment (PutGet).
  Replacing `<comment>` with ordinary text removes the comment the same
  way. A comment stays a `<keep/>` when its body is not this text (a
  reply, a table or image in the balloon, a mixed run that also holds
  text). Tracked-change export refuses a change to the balloon or a
  deletion of the comment. A shown comment inside a shown content
  control is the same balloon; the control wrap and the comment wrap
  both stay.
- **Footnotes and endnotes (docx, hwpx):** a note whose body is ordinary
  text in one paragraph (no table, drawing or nested object; a docx
  run-level rich-text or plain-text content control with no binding, lock
  or placeholder state, as in body text, is read through)
  is `[^label]` at the reference and `[^label]: body` for the
  definition (this grammar, already in §5.1). Canonical form writes the
  definition after the block that first uses the label. Import numbers
  footnotes `1`, `2`, … and endnotes `e1`, `e2`, … so the labels do not
  collide.
  Editing the definition rewrites the note's text and keeps the rest
  (docx: `footnotes.xml` / `endnotes.xml`; hwpx: the `hp:footNote` /
  `hp:endNote` control, including its number and suffix). In docx the
  unchanged start and end of the body stay in their runs, and the changed
  span goes into the first run it touches, or into the content control
  when it touches one, so the control keeps the text it held; an edit that
  deletes all of a control's text is refused (as a control shown as a
  field is: Word would show its placeholder, and the note part has no
  report to say the control was removed instead). Deleting the
  `[^label]` removes the reference and that note's body, and the report
  says so; an unused `[^label]:` line is dropped in canonical form, so
  the definition need not be deleted by hand. A note that was not in the
  file cannot be created. A note stays a `<keep/>` when its body is not
  this text (several paragraphs, a table or image, a content control
  that is not plain text: a checkbox, date, list, data-bound, locked or
  placeholder-showing control, or one wrapping the paragraph).
  A shown footnote inside an HWPX text box is `[^n]` in that box's
  text. A footnote inside a drawing the text cannot show stays inside
  that drawing's `<keep/>`. Tracked-change export refuses a change to, move
  of, or deletion of the reference.
- **Tracked changes (docx):** a run-level `w:ins` or `w:del` whose inner
  text is one line (runs, proof errors, fields, run-property changes; no
  nested revision, drawing, note or table) is `<ins>body</ins>` or
  `<del>body</del>` at that span. Author, date, revision id and the
  original run XML stay in the remainder as a `Wrap`. Editing the body
  rewrites `w:t` / `w:delText` and keeps the rest; deleting the tag
  removes the mark, and the report says so. Replacing the tag with
  ordinary text drops the mark and leaves the words (PutGet). A tracked
  move shows each half with the same tags: `w:moveTo` as `<ins>`,
  `w:moveFrom` as `<del>`, as Word draws a move, and Accept All / Reject
  All give that text. The pair is linked by `w:name` on its
  `w:moveFromRangeStart` / `w:moveToRangeStart`, which stay in the
  remainder with their ends, so the tags need not hold it. Left as it
  was, a move writes back byte for byte. Once either half's text changes
  or a half is deleted (its text, or its tag), both halves become a
  plain `w:ins` / `w:del` (the paragraph marks' `w:moveTo` /
  `w:moveFrom` too, `w:t` in the deletion becoming `w:delText`), the
  four range markers go, and the report says so, so Word never reads
  half a move (docx `TextModel::settle`; export does the same for a
  remainder written without it). A revision stays a `<keep/>` when it
  wraps a paragraph or table, or when its inner content is not this
  text. Tracked-change export refuses a change to another author's
  revision. Paragraph-mark property revisions (`w:pPr/w:rPr/w:ins`)
  stay in paragraph properties, as they did.
- **Content controls (docx `w:sdt`):** a rich-text or plain-text control,
  a combo box or drop-down whose displayed value is text, a citation, a
  bibliography, or a `docPartObj` (a heading TOC, a bibliography gallery)
  is read as its inner paragraphs and runs, as a field's result is; the
  `w:sdt` / `w:sdtContent` shells and `w:sdtPr` / `w:sdtEndPr` stay in the
  remainder as a `Wrap` (`tag` `w:sdt` for a run-level control, `w:sdt/block`
  for one that wraps paragraphs or a table). Editing the text keeps the
  control properties. Deleting all of an inline control's text, or the
  first or last paragraph of a block control, removes the control and is
  reported. Joining a paragraph onto a block control's first or last
  paragraph expands the control to the whole joined paragraph: a block
  `w:sdt` wraps whole blocks, not a character range. A control whose
  state is not the displayed text is a `<field>` when it fits (**Form
  fields** above: a date picker, a combo box or drop-down still showing
  its placeholder, a plain-text control bound to a document property).
  It stays a `<keep kind="content-control"/>` when it does not: a
  checkbox or picture, a repeating section, a control bound to a custom
  XML part (`w:dataBinding` outside `core.xml`: editing the text would
  desync it), a date whose format or calendar the text cannot read and
  print, any other control still showing placeholder text
  (`w:showingPlcHdr`), and one whose content is more than one line of
  runs. A parent that contains any of those nested, or a field-shown
  control, is kept whole. A row- or cell-level
  control that the table model cannot hold stays inside a table
  placeholder.
- **Line break:** `<br/>` is a line break inside one paragraph (docx `w:br`,
  the HWP line break). It is valid in paragraphs, headings, list items and
  table cells, and it never starts a paragraph: a line holding only `<br/>`
  is a paragraph holding one line break. It takes no attribute.
- **Page and column breaks (docx):** a page or column break inside a
  paragraph is `<pagebreak/>` or `<columnbreak/>` at that point; the text
  before and after stay one paragraph. They take no attribute. A line
  holding only `<pagebreak/>` is still a page break *between* paragraphs.
  A line holding only `<columnbreak/>` is a paragraph whose only content is
  a column break. `<br/>` is only a line break. A `w:br` with `w:clear` or
  another type stays `<keep kind="break"/>`; `w:lastRenderedPageBreak` stays
  a run marker. hwpx writes a block `<pagebreak/>` as the next paragraph's
  `pageBreak` and refuses an inline one; pptx refuses both. *Why:* §6 round
  7, candidate A (a dedicated tag, not `<br type="page"/>`).
- **Math:** `$…$` opens at a `$` followed by a non-space and closes at the
  next `$` that follows a non-space and is not followed by a digit (pandoc's
  rule), so `$5 and $10` is text. Math that `$…$` cannot hold is written
  `<math>…</math>`, its body raw text up to `</math>` on the same line. That
  covers math directly followed by a digit (`<math>x</math>5`, since `$x$5` is
  text), math starting or ending with a space, and math containing `$`.
  Canonical form writes `$…$` wherever it reads back and `<math>` only
  otherwise. *Why:* it is the smallest rule that keeps `$5 and $10` as text.
  It needs no new escape, the tag joins the existing tag set, and the common
  `$x^2$` is unchanged.
- **Equations (hwpx):** an `hp:equation` whose script is ordinary one-line
  text (not empty, and not holding `</math>`) is that math: `$…$` or
  `<math>…</math>`, the script the body. Size, baseline, font, colour and
  the rest of the object stay in the remainder (`Wrap` `hp:equation`).
  Editing the script writes it back to `hp:script` and keeps those
  attributes; Hancom's cached box (`hp:sz`) stays as stored, so an edited
  equation may display at its old size until Hancom lays the formula out
  again. The paragraph's line layout (`hp:linesegarray`) is dropped when
  the script changes, as for any other text edit. Deleting the math
  removes the equation. A new `$…$` writes a new equation (a guessed box;
  Hancom lays it out when it opens the file). An equation whose script
  the math grammar cannot hold stays `<keep kind="math"/>`. pptx refuses
  `$…$`.
- **Equations (docx):** a Word equation (OMML) is LaTeX inside `$…$` /
  `<math>…</math>` (§10 item 20, round 15 A). An `m:oMathPara` holding one
  `m:oMath` alone in its paragraph (beside markers only), or an `m:oMath` in
  a paragraph, whose every element is in round 15's subset (fractions,
  binomials, scripts, roots, sums, products and integrals, brackets, Greek
  and symbols, functions with their limits, accents, overbars, matrices;
  run formatting the equation font only) is shown, the OMML itself kept in
  the remainder (`Wrap` `m:oMath`). Alone in its paragraph (its line, list
  item or table cell) it is the display equation, inside text an inline
  one. It is shown only when its LaTeX reads back to the same tree, so a
  read is always a valid edit. An equation whose tree is unchanged
  (spacing, `\,`, another spelling of the same construct) and whose
  display or inline place is unchanged is written back byte for byte. An
  edited, moved or new one is written as Word writes it (round 15 P1–P3):
  `m:oMathPara` › `m:oMath` with no `m:oMathParaPr` when alone, a bare
  `m:oMath` between the split runs inside text; one `m:r` per stretch of
  characters with `w:rFonts` Cambria Math, an `m:ctrlPr` with the same
  fonts and `w:i` on every structure, a function name `m:sty p` inside
  `m:fName`, `\lim` / `\max` / `\min` limits as `m:limLow`, an integral
  with no `m:chr`, `m:subHide` / `m:supHide` for a missing limit,
  `m:degHide` and an empty `m:deg` for `\sqrt`, `m:begChr` / `m:endChr`
  only for brackets other than parentheses, a hat accent with no `m:chr`,
  `\overline` as `m:bar` `m:pos top`, a matrix as `m:m` with `m:mcs`
  (centred columns) inside an `m:d` for its brackets, and a minus as
  U+002D. An edited equation keeps its own run and control properties (its
  first `m:r`'s `w:rPr`, its first `m:ctrlPr`, its `m:oMathParaPr`). A new
  equation in a file whose root does not declare `xmlns:m` declares it
  there. The operand of a sum, integral or function is what follows it up
  to the next operator (`+`, `=`, `,`, `\le` …) or `{…}` right after it;
  `\frac{a}{b}` and `\binom{n}{k}` always brace their arguments, a script
  braces anything but one letter or digit, an operator's limits are always
  braced, brackets grow (`\left…\right`) when they hold a fraction, a sum,
  product or integral, or a matrix, and the only spaces are after a command
  before a letter and between a function's limits and its operand
  (`\log_2 x`). The text stores that spelling: a write in another one
  reports `canonicalized`, and the spelling is a fixed point of LaTeX →
  OMML → LaTeX. An equation takes no `**…**`, `*…*` or other marks (Word
  styles an equation's runs itself): a write that puts one on it drops it
  the same way. A body outside the subset (named: `\color`, `\tag`,
  `\text`, `\begin{cases}` …), a `$` inside, an unbalanced brace or
  bracket, Word's linear format (`√`, `∑`, `■`, combining accents), an
  empty equation and one inside a text box are refused with the reason.
  Word for Mac 16.115.1 opened two exports holding every construct of the
  subset (2026-12-05, by script): each of the 10 equations linearized to
  the intended UnicodeMath and kept its display or inline place, and the
  file Word saved from the first read back to the same text. A tracked-change export
  refuses an added, changed, moved or deleted equation (Word could track
  its runs; hanji does not write that yet). Word's own LaTeX conversion is
  unprobed (CANDIDATES.md P4): the OMML follows P3's shapes.
- **Text boxes (docx, hwpx):** a drawing whose text box is ordinary text
  (docx `w:txbxContent` / VML `v:textbox` in one paragraph; hwpx
  `hp:drawText` in one or more paragraphs) is that text, as a field's
  result is; geometry, anchoring, styling and the original XML stay in the
  remainder as a `Wrap`. hwpx paragraphs join with `<br/>`; a shown
  footnote or endnote inside the box is `[^n]` / `[^en]`. Editing the text
  rewrites the inner `w:t` / `hp:t` (docx Choice and Fallback together;
  hwpx keeps a shown note at its mark) and keeps the rest; deleting all
  of it removes the object and is reported. A
  box stays `<keep kind="drawing"/>` when its content is not this text (a
  table, a picture, a chart, OLE, empty; a group or canvas with anything
  but one text box and text-less shapes; an unshown note; a picture keeps
  its box a placeholder for now).

  A docx text box of several paragraphs is `<textbox>…</textbox>` at the
  object's anchor (the owner, 2026-12-05; §10 item 21; no A/B round, a
  light fluency check follows): `**<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>Hyperlink**`.
  Its body follows a multi-paragraph table cell's rule (§5.2, Paragraphs
  without Markdown form): the body starts the first paragraph and each
  `<p/>` starts another, so a trailing `<p/>` is a trailing empty
  paragraph. Each paragraph is plain text, escaped as a paragraph's text
  is (`\<`, `\*`); `<br/>`, marks, links, other tags and `<p style=…/>`
  are refused, and so is a `<textbox>` in another one or in a link. In a
  table cell the `<p/>` inside the tag belongs to the box, the cell's own
  outside it. It is shown when the drawing (`w:drawing`, `w:pict`, or an
  `mc:AlternateContent`'s Choice) holds exactly one `w:txbxContent`, as
  the drawing itself or as the one text-bearing member of a group or
  canvas (VML `v:group`, `wpg:wgp`, `wpc:wpc`, `lockedCanvas`) whose other
  members hold no text, picture, chart, OLE object or nested group, and
  that box holds two or more paragraphs, each ordinary one-line text or
  empty, not all empty. A one-paragraph box keeps the undelimited form,
  in a group or canvas too. An edit rewrites the box's paragraphs in
  place: paragraph i keeps its `w:pPr` and its first run's `w:rPr`, an
  added one takes the last paragraph's, one past the end is dropped, and
  an unchanged paragraph keeps its XML; Choice and Fallback are written
  together; geometry and the other members stay. An unchanged body keeps
  the original fragment. Deleting the tag removes the object and is
  reported; an empty body is refused (delete the tag instead); a
  `<textbox>` the file has no object for (a new one, a copy) is refused,
  as hanji cannot add a text box; moving the tag moves the object. A body
  edited down to one paragraph is written as one and the text takes the
  undelimited form (`canonicalized`). The fingerprint leaves the box's
  text and all but its first paragraph out, so an edited box is the same
  object. A tracked-change export writes an unchanged box and a deleted
  one (as a deleted one-paragraph box is), and refuses an added or
  changed body. hwpx boxes keep joining paragraphs with `<br/>`; pptx and
  hwpx refuse the tag. Word for Mac 16.115.1 checked it on 2026-12-05: an
  export of `WordWithAttachments.docx` whose canvas box was edited to seven
  paragraphs (Korean with `&` and `<`, the empty fourth one filled, three
  added) opened with no repair prompt; the box kept its size, so the
  paragraphs past its bottom were clipped as Word clips them, and the file
  Word saved from it read back to the same text.

  A legacy VML WordArt is text, as a text box's text is (no new syntax,
  so no fluency round, as for an object's preview picture). A docx
  `w:pict` whose one `v:shape` holds a `v:textpath` with a one-line
  `string`, optionally after its `v:shapetype`, is that string, shown and
  edited as a one-paragraph text box is. An edit writes the `string` only; in an
  `mc:AlternateContent` it writes both the Choice's text box and the VML
  fallback's `string`. A WordArt stays `<keep kind="drawing"/>` when its
  string is empty or more than one line, when it sits in a group or
  canvas, and when it has an image fill or a text box. The shape keeps its
  size: a longer string is fitted or wrapped into it as Word does. Word for
  Mac 16.115.1 checked it on 2026-12-05: an export of
  `WordWithAttachments.docx` with its three WordArts edited (Korean with
  `&` and `<`, Cyrillic, a leading space) opened with no repair prompt,
  each shape showing its new text with its fill and shadow at its size;
  the file Word saved from it kept the VML and read back to the same text.

  A tracked-change export (§10.2) writes a docx text box or WordArt whose
  text changed as Word records replacing an object: the run that holds the
  imported object, its XML as it was, in `w:del`, then a run with the
  edited object in `w:ins`. The copy gets new shape numbers (`_x0000_s…` /
  `_x0000_i…`) and `wp:docPr` ids, and drops the per-element ids Word
  requires to be unique (`w14:anchorId`, `w14:paraId`, …). A `v:textpath
  string` is an attribute and cannot hold a revision, and a text box's
  Choice and Fallback must agree, so neither is tracked character by
  character. Accept All gives the untracked export; Reject All gives the
  imported file. Word for Mac shows the swap as expected, but its Accept
  All (Reject All) leaves the kept VML WordArt still marked inserted
  (deleted), with the right text. A deleted object is its run in `w:del`,
  the object's own XML unchanged (its text box's `w:t` stays `w:t`); an
  unchanged one is written byte for byte. A drawing outside a run (a
  paragraph-level `mc:AlternateContent`) whose text changed or that was
  deleted is refused: export without tracked changes.
- **Lines (docx)** (§10 item 22; the owner's decision of 2026-12-05, no
  A/B round, a light fluency check follows): a drawing that is one straight
  line with no text and no picture, outside a group or canvas, is `<line/>`
  where its run is: a VML `w:pict` whose only drawing is a `v:line` (its
  `v:stroke`, `v:fill`, `o:lock`, `w10:wrap` and the like are part of it;
  a `v:textbox`, `v:textpath`, `v:imagedata` or image fill is not), or a
  DrawingML `w:drawing` (an `mc:AlternateContent`'s Choice) whose graphic is
  one `wps:wsp` or `wps:cxnSp` with `a:prstGeom prst="line"` or
  `"straightConnector1"` and no `wps:txbx`, `wps:linkedTxbx` or picture
  fill. The tag has no attributes: where the line is and how it looks (its
  ends, style, stroke, anchoring, the whole XML) stay in the remainder as a
  `Wrap` covering the tag, with its fingerprint as other drawings have. A
  line left in place is written back byte for byte. Moved, its drawing
  goes where the tag went, and the run that held only it with it; deleted,
  it is removed with that run and reported. The tags pair with the file's
  lines as pictures do: by the edit's alignment, then a line the text lost
  track of takes a tag no line holds, first in the paragraph its own went
  to. Identical tags side by side say nothing of which is which, so an edit
  that keeps the first of several pairs them from the first: an exact edit
  whose span ends at the second tag deletes the second; replacing all four
  with three deletes the last. A `<line/>` no file line can take (a new
  one, or one more than the file has) is refused: "a line cannot be added
  in a document; hanji can keep, move or delete the file's own lines". A
  `<line …>` with any attribute, or not closed by `/>`, is refused naming
  the bare form, and hwpx refuses the tag. With tracked changes, deleting a
  line is a tracked deletion of its run and moving it a deletion and an
  insertion, as a picture's are. A line in a group or canvas stays part of
  that drawing (a `<keep kind="drawing"/>`, or the one text box it shows),
  and every other text-less shape (a rectangle, an oval, a bent connector)
  stays `<keep kind="drawing"/>`. Word for Mac 16.115.1 checked it on 2026-12-05:
  an export of `form_footnotes.docx` with one of its four lines deleted and
  one moved to the end of the cell's first paragraph opened with no repair
  prompt; the deleted line was gone, the moved one stayed where its
  absolute position puts it, and the file Word saved from it read back to
  the same text.
- **Overlaid characters (hwpx, 글자 겹치기):** an `hp:compose` whose
  `composeText` is 1 to 9 characters (no control character, tab or other
  character `hp:t` writes as an element) is those characters, inline in
  its run, as Hancom's private-use heading numbers already are (mel-001
  overlays U+F02BA with U+F02C3 for heading 10). The frame, size, overlap
  type, `charPrCnt` and the `hp:charPr` slots stay in the remainder
  (`Wrap` `hp:compose`). Left as shown, the element is written back as
  stored. An edited body that is still 1 to 9 characters is written to
  `composeText` and keeps the rest: Hancom writes ten `hp:charPr` slots
  whatever the length (all 21 overlays in rhwp's 579 sample files have
  `charPrCnt="10"`, the first slot set and nine `4294967295`, with zero,
  one or two characters), so no attribute follows the length. Typing `10` there
  overlays `1` and `0`; the overlay itself is not visible in the text.
  Any other body (longer, or holding a tab, a line break or an object) is
  plain text in the run, and the report says `replaced by text: compose`;
  deleting all of it removes the element, and the report says so. An empty
  `composeText` stays `<keep kind="text"/>`. Hancom's own limit and its
  reading of an edited `composeText` are unprobed: the 9 is HWP 5.0's
  `tcps` (rhwp `CharOverlap`).
- **Pictures** (§10 item 13): a docx or hwpx picture is a Markdown image
  with its size, `![alt](src){width=113.4pt height=56.7pt}`, where it is
  anchored: inline (docx `wp:inline`, hwpx 글자처럼 취급) or floating (docx
  `wp:anchor`, hwpx `treatAsChar="0"`), whose place and wrap stay in the
  remainder. `src` is the image's part (`media/image1.png`,
  `BinData/image1.png`); `alt` is docx `descr`, hwpx `hp:shapeComment`, a
  line break `&#10;`; sizes are points with at most one decimal. Each value
  left as shown keeps the stored XML; a changed one is written into the
  picture's own XML only (docx `wp:extent`, `a:ext`, `descr`, `r:embed`;
  hwpx `hp:sz`, the scale, `hp:curSz`, the rotation centre, `hc:img` and
  `hp:shapeComment`, as Hancom writes them). A docx picture that locks its
  ratio refuses a size that breaks it, with the size that keeps it; an hwpx
  picture with 크기 고정 refuses any new size. A new picture is inline
  where it is written, at its image's own size (stored DPI, else 96) shrunk
  to the column or cell it lands in; a size it is given must keep the
  image's ratio. An hwpx one without alt text gets Hancom's automatic
  개체 설명문. Its image is one of the file's (by `src`) or a file the host
  hands the write (`export_with_files`), stored as a new part unless the
  bytes are already there. The text the write returns and stores shows
  that size (and hwpx 개체 설명문), as the export reads back, when the host
  hands the same files to the completion too (`complete_with_files`, which
  `export_with_files` uses): both find the image the same way, the
  package's part first, then the host's file by its exact `src`; a file
  that is not an image shows no size, and the export refuses it. Deleting an image's last picture removes the
  image (docx relationship and part, hwpx manifest item and `BinData`
  file); no image is renamed. Stays a placeholder: a linked image, a
  picture with no image or not a PNG, JPEG, GIF or BMP part, and one inside
  a text box or group.

  An embedded object's preview picture is a picture too (the owner,
  2026-12-05; no new syntax, no fluency round). §8 removes a docx
  `w:object`'s `o:OLEObject` on import and leaves its preview: an optional
  `v:shapetype` and a `v:shape` whose only child is a `v:imagedata r:id`
  of an image in the package. That is
  `![](media/image3.emf){width=355.5pt height=124.5pt}`, its size the
  shape style's width and height as Word displays them, its alt text
  `v:shape alt` (Word reads it there and writes it there on save;
  `o:title` is the image's title and stays). It is edited as any picture,
  into its own XML only: a new size rewrites the style's width and height
  and keeps every other declaration and `w:dxaOrig` / `w:dyaOrig`, the
  object's original size, as Word does when it resizes an object; a new
  image points `v:imagedata r:id` at it; the ratio is locked by an
  `o:lock aspectratio` in the object, else by Word's picture frame type
  `#_x0000_t75`, as Word locks an object's ratio. A new picture is still a
  DrawingML one: hanji never writes a `w:object`. An object with anything
  else (the OLE object itself, in a raw import; extra VML, a fill, a linked
  image, no image, a size not in the style) stays `<keep kind="object"/>`.
  Word for Mac 16 checked it on 2026-12-05: an export with a resized
  object picture and new alt text opened with no repair prompt at the new
  size with that alt text, and Word, resizing an object itself, rewrote
  the style and kept `w:dxaOrig` / `w:dyaOrig`.
- **Comment:** `<comment>…</comment>` is a DOCX comment body's text, raw up
  to `</comment>` on the same line (an empty one is `<comment/>`). The
  highlighted range is ordinary text; the tag sits at the balloon. hwpx and
  pptx refuse it.
- **Text box (docx):** `<textbox>…</textbox>` is a DOCX text box of
  several paragraphs at its object's anchor (§5.1, Text boxes): plain text
  per paragraph, escaped as a paragraph's text is, with `<p/>` between
  paragraphs, on the same line. It is never empty and holds no other tag.
  hwpx and pptx refuse it.
- **Tracked changes:** `<ins>…</ins>` / `<del>…</del>` is a DOCX tracked
  insertion or deletion's text, raw up to the closer on the same line (an
  empty one is `<ins/>` / `<del/>`). Author, date and revision id stay in
  the remainder. Editing the body keeps it a tracked change of that author.
  Deleting the tag removes the revision mark. hwpx and pptx refuse it.
  A tracked move is `<del>` where the text moved from (`w:moveFrom`) and
  `<ins>` where it moved to (`w:moveTo`), as Word draws it (§5.2).
  Revisions that wrap a paragraph or table, and inner content these tags
  cannot hold stay `<keep/>`.

### 5.2 Document

```
---
type: document
format: docx            # or hwpx
template: org/report
schema: 1
---
# 3분기 영업 보고
매출은 전년 대비 **12%** 증가했다.[^1]

[^1]: 내부 집계 기준.

<div style="Note">신규 고객 34곳 중 21곳이 수도권.</div>

- 신규 고객 34곳
  - 수도권 21곳
1. 다음 분기 목표

<p/>
<p style="좁은 간격"/>

| 지역 | 지점 | 매출 |
|---|---|---|
| 서울 | 강남 | 120 |
| ^^ | 종로 | 95 |
| 합계 || 215 |

{style="Grid Table 4"}
| 지역 | 매출 | 증감 |
|---|---|---|
| 수도권 | 1,204 | +15% |
| 지방 | 812 | +4%<p/>부산 신규 2곳<p style="표 참고"/>잠정치 |

<field name="작성자">홍길동</field>
<keep id="k3" kind="drawing" summary="조직도, 상자 5개"/>
<pagebreak/>
```

- `#`–`######` map to the file's own Heading 1–6; `style` names come from the
  file's style set (names in any language).
- `style="Name"` holds exactly one style name, written as listed, spaces
  included (`style="Grid Table 4"`); never CSS. A styled paragraph is
  `<div style="Name">text</div>` on one line.
- Lists: GFM `- ` (bullet) and `1. ` (numbered) items, one paragraph per line.
  - A nested item is indented to its parent's text: 2 spaces under `- `, 3
    under `1. `. That is the content column, so nothing is counted. A list
    starts at the margin and nests one level at a time.
  - Canonical form writes `1.` for every numbered item. Consecutive items are
    consecutive lines. A blank line ends a list, so two lists are separated by
    one, and an item written after one starts a new list. An item at the
    margin of the other kind (`1.` after `- ` items, or `- ` after `1.`)
    starts a new list too, as in GFM; canonical form puts the blank line
    before it.
  - The text says only bullet or numbered, and the level. The item's paragraph
    style, list definition and number format stay in the remainder.
  - A new item takes the numbering of its nearest sibling: at its level, or the
    same list one level off. A new list with no sibling takes the template's
    default bullet or decimal list (a numbered one restarts at 1). It is
    refused, with the reason, if the template has neither.
  - An item is a single paragraph; `<br/>` breaks a line inside it. A paragraph
    continuing an item without a number of its own is an ordinary paragraph
    after the list, and its layout stays in the remainder.
  - Inside a table cell, items are not written as list lines: a numbered cell
    paragraph is an ordinary cell paragraph, and its numbering stays in the
    remainder. A numbered heading stays a heading (`#`), with its numbering
    in the remainder.
  - *Why:* both cases keep the one-line forms (pipe rows, `#` lines) and lose
    nothing. A list inside a cell would need its own syntax, which §6 has not
    tested.
- Every table is a GFM pipe table, merged or not. Every row has one cell per
  column; merged cells are written with local markers in the covered cells:
  - `^^` as the whole cell: merged into the cell above.
  - `||` (two pipes, nothing between): the cell to the left extends into this
    column.
  - A span over three columns is `|||`, adjacent pipes with no space between
    them: `| 합계 ||| 215 |`. `|| ||` is two separate cells.
  - A merged area is a rectangle. Its text is written once, in its top-left
    cell; covered cells hold only a marker. Nothing is counted.
  - A 2×2 merge is the text + `||` in the first row and `^^ ||` in the row
    below: `| 합산 || 10 |` then `| ^^ || 20 |`.
  - An empty unmerged cell is `|  |`. `^^` in the header row and `||` at the
    start of a row are errors.
- Paragraphs without Markdown form (§6 round 3). `<p/>` has one meaning: it
  starts a paragraph; `<p style="Name"/>` starts one in style Name. Single
  tags: no `</p>`, no other attribute; no `<div>` in a cell or for an empty
  paragraph.
  - Empty paragraph: a line holding only `<p/>` or `<p style="Name"/>` is a
    paragraph with no text. Each is its own line, identical ones included:
    consecutive ones are consecutive lines, and canonical form keeps them so;
    a blank line separates the group from other blocks. A blank line or a
    `<br/>` line is not an empty paragraph.
  - Multi-paragraph cell: tables stay pipe tables, one line per row. The
    cell's text starts its first paragraph and each `<p/>` starts another:
    `| 부산 | 해운대 1곳<p/>서면 1곳 |`. A tag written first in a cell starts
    the first paragraph itself, so a cell that begins with
    `<p style="Name"/>` has its first paragraph in that style (canonical form
    drops a leading plain `<p/>`). `<br/>` is a line break inside one
    paragraph, not a new paragraph. A merged cell's paragraphs are all in its
    top-left cell; covered cells hold only `^^` or `||`.
  - So `<p/><p/>` in a cell gives an empty paragraph there: `a<p/><p/>b` is
    `a`, an empty paragraph, `b`; `a<p/>` ends with one. Not tested: round 3
    tested the two rules apart and never an empty paragraph inside a cell,
    and its kit's scorer still rejects one (`empty_cell_para`) and a `<p/>`
    line in `cellpara` units (`p_outside_cell`); the kit must be aligned
    before the next round.
- Table style (§6 round 2): a `{style="Name"}` line directly before the
  header row, no blank line between; the braces hold only `style="Name"`;
  nothing closes the table. A pipe table without the line has the default
  table style, the one a new table gets (docx: the file's default table
  style, or Table Grid when that draws no borders, as Word's Normal Table
  does); a line naming it is written as no line.
- **Formatting (proposed, §10 item 10, round 6 F2).** After the front matter,
  one line per style the text uses, the default first:
  `<style name="바탕글" align=justify line-spacing=160% font=함초롬바탕 size=10pt color=#000000/>`,
  then `<style name="개요 3" indent-left=20pt space-before=5pt size=15pt/>`.
  The default line is complete (a property it leaves out is 0pt, none or
  off); every other line holds what differs from the default style. Direct
  formatting is written where it applies and holds only what differs from
  the element's style:
  - a paragraph (heading, list item, `<div>`, plain line): ` {…}` at the end
    of its line, `- 항목 {style="개요 3" first-line=10pt}`; a list item names
    its style there, unless it is in the file's list style (docx: List
    Paragraph, the style Word gives a new item; elsewhere the default
    style). A property left out is the style's.
  - a run: `[15% 성장]{size=14pt color=#1F4E79}`.
  - a cell: `{…}` at the very start of the cell; each cell paragraph ends in
    its own `{…}`: `| {fill=#FFF0C3 border-bottom="2.83pt solid #7F7F7F"} **3D 프린팅 기술의 미래와 전망** {align=center size=20pt} |`.
  - a row: ` {…}` after its last `|`; the table: the `{style="Name" …}`
    line before the header row.
  - the table itself (owner, 2026-10-01): `table-align=left|center|right`
    and `table-indent=<length>` (negative reaches into the margin) on its
    table line, after `style`, place the table between the margins; `align`
    there stays the cell paragraphs'. They are written only on the table
    line, and shown as the file stores them, only when it does; left out,
    the table style's (or the application's) position applies. *Why as
    stored:* the text has no table style lines to compare a value with, so
    a value shown only when it differs from the style's could not read back
    as written. docx: `w:tblPr/w:jc` (`start`/`end` read as left/right) and
    `w:tblInd` in twips (`dxa`; another type, or another `w:jc` value, is
    not shown and stays); a changed value rewrites that child only, in
    schema order. hwpx refuses both, as it refuses table styles, and so
    does a tracked-changes export (§10.2) for a change to them.
  - Canonical form lifts what is shared: a property every run of a paragraph
    has is on the paragraph; a value more than half of a row's cells (or of
    a table's cells and cell paragraphs) have is on the row (or table) line,
    and a cell writes only what differs. Adjacent equal runs merge. Empty
    paragraphs show no formatting.
  - Changing a style line changes every paragraph in that style that does not
    set the property itself; the returned text shows them unchanged.
  - A new style is a new style line with a name no style has, holding what
    differs from the default style; a paragraph takes it like any style
    (`<div style="Name">`, a list item's `style="Name"`, `<p style="Name"/>`
    in a cell). A name that is already a style is refused, with the line
    named. docx writes a `w:style` (`basedOn` the default paragraph style),
    hwpx a `hh:style` with its own `paraPr` and `charPr` in `header.xml`
    (decided 2026-09-30; round 6 part C: 4/4 per model after one fix round,
    duplicates refused 8/8).
  - No section defaults: a `<defaults …/>` line per page (F2s: the values
    most of a page's paragraphs share, between the default style and a named
    style's own values) was measured and not adopted: it cut hwpx text by 6%
    (2.16× to 2.02× today's), read as well as F2 (all 10 reads per model that
    resolve defaults, style and override), and landed one answer fewer
    (49/52 against 50/52 after one fix round, a look-alike space in `old`),
    so it did not meet the bar of correctness at least F2's (round 6 part C).
  - docx (built, 2026-09-30): the default style's line is docDefaults with
    the default paragraph style over it; another style's values follow
    `basedOn`, theme fonts and colours by name (`themeTint`/`themeShade` as
    `+N%`/`-N%`). A paragraph shows its `w:pPr` (`w:jc`, `w:ind`,
    `w:spacing`, `w:shd`, `w:pBdr`) and a run its `w:rPr` (`w:rFonts`,
    `w:sz`, `w:color`, the marks) as they differ from the paragraph's
    style; character styles stay in the remainder, unshown. A cell shows
    its `w:tcPr` `w:shd`/`w:tcBorders`/`w:vAlign` only: what the table
    style or `w:tblBorders` draws is the table style's, not the cell's. An
    empty paragraph keeps its stored `w:pPr` (the text cannot show it) and
    shows it once it has text. A value left as shown keeps its XML; a
    changed one rewrites only its child, in schema order, keeping unknown
    attributes and siblings; a value Word cannot hold (`/NN%` opacity,
    `line-spacing` as a gap) is refused. A changed style line rewrites that
    `w:style` so its values are the line's, and a new one is a
    `w:customStyle` `w:style` based on the default style, its id from the
    name's ASCII letters and digits. A missing `word/styles.xml` is created
    only when a style line changes or adds a style, with its document
    relationship and content type. Unchanged styles and direct-format-only
    edits leave the missing part absent.
    The line of a style the text does not use is not shown; changing it
    (a line with other values, compared in canonical form) is refused, so a
    style is used first and then changed.
    A tracked-changes export (§10.2) writes paragraph and run property
    changes as `w:pPrChange`/`w:rPrChange` and refuses a style line or cell
    box change. A remainder fingerprint leaves out what the text shows.
  - hwpx (built, 2026-09-30): the default style's line is style 0's
    (바탕글) `paraPr` and `charPr`; another style's is what its shapes set
    beyond it. A paragraph shows what its `paraPr` sets beyond its style's
    (`hh:align`, the margins and line spacing of the `HwpUnitChar` branch of
    `hp:switch`, in HWPUNIT; the default branch, and a shape without the
    switch, hold twice those lengths, and both branches are written; the
    fill and borders of its `hh:border` border fill); a run, its `charPr`'s
    height, `textColor` and Hangul font face (a written font sets each
    language that had the same face, and is added to the fonts of a
    language that lacks it); a cell, its `tc` border fill and its
    `subList vertAlign` (unset is centred). A list item shows its indent
    too, and names its style; a new item, or one the text moves to another
    level, takes its level's indent from an item there unless its text
    writes one (the returned text shows it). A strikeout `shape="3D"` is
    none, as Hancom writes it. A value left as shown keeps its shape id
    and XML; a changed one points the element at a copy of its own shape
    changed in that field only, reused when `header.xml` already has an
    equal one, and a paragraph whose shapes change drops its layout cache
    (`hp:linesegarray`, #27), whose key now covers each unit's `charPr`. A
    changed style line points that `hh:style` at such copies, and each of
    its paragraphs changes with it; a new style is an `hh:style` whose
    shapes copy the default style's. A border width snaps to Hancom's
    (0.1–5 mm) and a percent line spacing to whole percents; a new table
    whose text gives its cells no box takes the file's first cell's look
    (Hancom's, solid 0.12 mm, in a file without a table); both show in the
    returned text. hwpx has no theme colours, opacity or table styles:
    those are refused. The remainder fingerprint of a shape leaves out what
    the text shows, and a table's paragraph its layout cache.
  - *Why F2:* round 6 tied F1 (every element shows its effective
    formatting) on every direct task, and only F2 could change a style (6/6,
    one line against every paragraph); F2's style lookups landed 10/10, on an
    84k-char file too; F3 (styles only) could not do 21 of 39 tasks and
    misread hidden formatting as the style's. Part C repeated F2 on both hwpx
    seeds with the new-style guide: 25/26 per model after one fix round, the
    miss a look-alike character, not formatting.
- **Charts** (docx, built 2026-12-04, §10 item 16) are a line of their own
  holding their data, as a slide's chart (§5.3) with a picture's size in
  place of `id`, `name` and `box`:

  ```
  <chart width=432pt height=252pt type=pie title="Sales" categories="1분기|2분기|3분기" series="매출: 8.2|3.2|1.4"/>
  ```

  - In this order: `width` and `height` (points, at most one decimal, both
    or neither), `type`, `title` (none when the chart shows no title of its
    own), `categories` and `series`, written as a slide chart's. A new
    chart may leave out its size and takes Word's, 432pt × 252pt (6 × 3.5
    in); an existing chart left without one keeps its own.
  - Shown when the chart is an inline `w:drawing` alone in a body paragraph
    (no text, no other run beside it; not a list item), its embedded
    workbook is in the package and its references follow the usual layout
    (as §5.3). The values shown are the chart's cache, which is what Word
    draws. The paragraph's properties, the drawing's `docPr`, legend, axes,
    colours and the chart style are not shown and are kept.
  - Written as Word writes them (Word for Mac 16, checked 2026-12-04): a
    changed value, category, series, type or title rewrites the chart part
    and its embedded workbook together, as *Edit Data* and *Change Chart
    Type* do (the same writer as §5.3's); a changed size is written into
    `wp:extent` (and `a:ext` where there is one). A new chart is a new
    paragraph holding an inline chart, `wp:docPr` named `Chart N`, with
    parts named as Word names them (`word/charts/chartN.xml`, `styleN.xml`,
    `colorsN.xml`, `word/embeddings/Microsoft_Excel_Worksheet{N}.xlsx`)
    from the template PowerPoint's *Insert › Chart* writes. Deleting a
    chart removes its relationship, its parts and its workbook, as Word
    does. Word for Mac 16 opens such a file with no repair prompt and draws
    the edited and the new charts (checked 2026-12-04).
  - Left as shown, a chart's drawing and parts are not touched (GetPut).
    With `tracked_changes`, a new or deleted chart paragraph is a tracked
    insertion or deletion; a changed type, title, value or size is refused
    with the reason (Word changes a chart's data directly, never as a
    revision): export without `tracked_changes`.
  - Still `<keep kind="drawing"/>`: a chart beside text in its paragraph, a
    floating (`wp:anchor`) one, one in a table cell, list item, text box,
    group or canvas, and one whose workbook is missing, linked or not the
    usual layout. hwpx has no chart here: a `<chart …/>` line is refused
    with the reason.
- Headers, footers and section setup come from the template or the remainder
  at first; exposing their text is a later extension.
- Tracked changes (`<ins>`, `<del>`): a DOCX run-level insertion or
  deletion whose inner text is one line is that tag; author, date and id
  stay in the remainder. Editing the body keeps the revision. Moves,
  paragraph- or table-wrapping revisions, and inner content the tags
  cannot hold stay placeholders. A DOCX comment whose body is ordinary
  text is `<comment>…</comment>` at the balloon; replies and rich balloons
  stay placeholders.

### 5.3 Presentation

A slide is a canvas: its objects in z-order, each where it is. Every object shows
its box, slots included, so a slide reads on its own (§6 round 5, candidate A).

```
---
type: presentation
format: pptx
template: org/deck
schema: 1
size: 720 x 540 pt
---

layout: Title and Content
::title box="36 22 648 90" font=Calibri size=44pt color=tx1::
핵심 지표
::body box="36 126 648 356" font=Calibri size=32pt color=tx1::
- 매출 **12% 증가**
- 신규 고객 34곳
::notes::
전년 대비 강조

---

layout: Two Content
::title box="36 22 504 90"::
지역별 현황
::left box="36 126 318 356"::
- 수도권 21곳
::right box="366 126 318 356"::
- 지방 13곳
<picture id="s7" name="지도" box="560 20 124 80" src="media/image1.png" alt="지역별 지도"/>
<shape id="s4" name="출처" box="36 490 288 29">출처: 내부 집계<p/>2026년 9월</shape>
<line id="s6" name="화살표" from="330 504" to="366 504"/>
```

- Slidev-style. The first slide begins right after the file's front matter;
  later slides are separated by a line containing only `---`. `size` in the
  front matter is the slide's width and height in points.
- The first line of every slide is `layout: Name`, as listed, spaces included
  (quotes allowed). No other `key: value` lines. Instead of the name, a slide
  may give the layout's type, the `ST_SlideLayoutType` code of its
  `p:sldLayout@type` (`title`, `obj`, `objTx`, `twoObj`, `secHead`,
  `titleOnly`, `blank`, `picTx`, …; `cust` for a layout without one), when
  exactly one of the file's layouts has it: `layout: objTx` is the deck's
  "Content with Caption". A name is matched first, so a layout named `obj`
  is `layout: obj` even when another layout's type is `obj`. A type several
  layouts share is an error that lists their names; a value that is neither
  is an error that lists every layout's name and type. The text read back
  always shows the name.
- Real Slidev closes the per-slide front matter with a second `---`. Here that
  line starts an empty, layout-less slide and is an error.
- **Objects and z-order.** A slide is its objects written back to front, slots
  included: an object written later is drawn on top. Moving a line is the
  z-order edit. `::notes::` comes last and is not an object. Every object on
  the slide is shown, shapes without text and connectors included (rule 8).
- **Geometry.** `box="x y w h"` is the left edge, top edge, width and height in
  points from the slide's top-left corner (72 pt = 1 inch = 2.54 cm; x grows to
  the right, y downwards). Points are the unit, decided 2026-09-29; a cm view
  or cm input can be added later as a conversion on top of them. Numbers are
  shown as whole points; a written number may have decimals. `rot="15"` turns an object 15° clockwise about its centre,
  and its box is the unturned one, as `a:xfrm` stores it. `flip="h"`, `"v"` or
  `"hv"` mirrors it. Both are left out when there is no rotation or flip.
  A rotation is shown from 0 to 359; one a file stores negative or past a full
  turn (`rot="-5400000"`, as Google Slides writes) is shown within one turn
  (`rot="270"`) and, like any number left as shown, keeps its stored value.
  - A number left as it is shown keeps the exact stored value; a changed number
    is used as written (1 pt = 12,700 EMU). A box whose four numbers are
    unchanged leaves its `a:xfrm` untouched (GetPut, §4).
  - Same number, same position: a changed (or new) box's x, y, w or h that
    another box on the slide (a group's own, not its objects') shows for the
    same number, left as shown there, takes that box's exact EMU: the nearest
    in z-order, the one beneath on a tie. An edge aligned to a shown value
    lands exactly on it.
  - *Why points:* round 5 measured points, percent of the slide and a 12 × 12
    grid. Every request given in cm landed in points. Percent's one miss was a
    cm-to-percent conversion on a 16:9 slide, where x and y have different
    scales. The grid could not write 11 of 30 tasks, and it hid overlaps and
    misalignments smaller than a cell.
- **Slots.** Each slot starts with a marker line — `::title::`, `::body::`,
  `::left::`, `::right::` — and its text is the lines after it, up to the next
  object or `---`. Only the layout's slots appear; an unfilled slot is left out.
  - Every slot shows its box on its marker, `::title box="36 22 648 90"::`:
    its own when the slide stores one (`a:xfrm` in its `p:spPr`), else the one
    it inherits from the layout (or the master). The text does not say which;
    the remainder does. A slide therefore reads on its own, without the
    layout list.
  - A box left as shown keeps what the slide stores: an inherited box writes
    nothing back (the placeholder stays without `a:xfrm`, so GetPut is
    byte-exact), and an own box keeps its exact EMU. A changed box gives the
    slot an `a:xfrm` of its own, the unchanged numbers keeping their exact
    inherited values. A marker without a box (`::title::`) removes the slot's
    own box: it sits where its layout puts it, and the text the write returns
    shows that box.
  - Changing a slide's layout keeps every slot where its box says: the text
    is where the slide is, so a slot whose box was inherited gets it as its
    own. To put a slot where the new layout puts it, write its marker without
    a box (or with the new layout's box).
  - Slot names are the layout's placeholder types: `title` (centred or not),
    `subtitle`, `body`, `picture`, `chart`, `table`, `diagram`, `media`,
    `clipart`, `date`, `footer`, `number`. Two body placeholders are `left` and
    `right`, by position; three or more are `body`, `body2`, `body3`. A second
    placeholder of one name is `picture2`. A layout name the file uses twice is
    written `Name (2)`.
  - A slot holds paragraphs, list items, `<p/>` and placeholders. Its list items
    form one list. No headings, styles, tables, page breaks or footnotes: those
    come from the layout. An empty marker is an error. Deleting a slot's text
    leaves the layout's empty placeholder; a placeholder holding only spaces
    counts as empty and is left out.
  - A placeholder filled with a picture, table or chart (built 2026-12-05,
    §10 item 18) is its slot's marker with the box, then the object's own
    line (a table's lines) with no id, name or box:

    ```
    ::picture box="36 126 648 360"::
    <picture src="media/image2.png" alt="지도"/>
    ```

    The object is edited as a free one (§5.3, Pictures, Tables, Charts) and
    keeps its `p:ph`; the marker's box moves or resizes it, and a picture
    placeholder's picture that stores no `a:xfrm` keeps none while the box
    is unchanged. A slot holds its text or one object, never both, and only
    an object its placeholder takes, as PowerPoint: a picture a content,
    picture or clip art slot; a table a content or table slot; a chart a
    content or chart slot. Deleting the marker and the line leaves the empty
    placeholder, as PowerPoint does: a `p:sp` with the same `p:ph`, a new id
    and name, an empty `p:spPr` and, for a content placeholder, an empty
    text body, last in the shape tree; the image or chart goes when unused.
    A bare marker and an object's line fill an empty slot: the object takes
    the placeholder's `p:ph`, `noGrp` locks and a name such as `Picture
    Placeholder 2`. A picture fills a picture slot, cropped to fill and with
    no `a:xfrm`, and comes into a content slot at its image's size, centred
    and shrunk to fit; a table or chart takes the slot's box (a table its
    rows' height). The text the write returns and stores shows the box (and
    the crop a picture slot gives), as the export reads back; that box or
    crop written back as shown keeps the exact value the write gave. For a
    picture from a host's file this holds when the host hands the file to
    the text model too (`PptxModel::with_files`, which
    `export_with_files` uses), so its image size is known before the
    export. An object the free form
    keeps as a `<keep/>` (a video, a linked image, artistic effects, a chart
    the text cannot hold, a SmartArt graphic beyond two levels of plain
    text) stays its slot's `<keep/>`. A SmartArt graphic filling a slot
    (built 2026-12-05, §10 item 24) is its marker, then
    `<diagram layout=…>`, its nodes and `</diagram>` (Diagrams, below); it
    is edited as a free one, and a bare marker and a diagram never fill a
    slot.
  - *Why every slot shows its box (A over B):* round 5 tied A (every slot's
    box shown) and B (a slot's box shown only when the slide moved it) at the
    ceiling, with B 11% smaller in answers and 10% in input. Round 5's decks
    were small. In a large deck, an agent under B must look each slot up in
    the layout list to know where it is, and can misjudge how the slide looks;
    A makes each slide self-contained, and the owner chose it for that
    (2026-09-29) at the cost of the 11%.
- **Shapes.** A shape that is not a placeholder is one line,
  `<shape id="s4" name="출처" box="…">text</shape>`, with its text editable;
  `<p/>` starts its next paragraph. Its paragraphs are never list items
  (bullets stay in the remainder). A shape without text is
  `<shape id="s9" name="Oval 8" box="…" kind="ellipse"/>`. Its preset
  shape, fill and outline are shown (below). *Proposed (§10 item 10, round 6 F1):* its
  effective formatting follows `box` on the tag, whether the shape sets it
  or takes it from the theme's `p:style` or the layout, like `box` itself:
  `<shape id="s8" name="Card" box="354 130 260 320" fill=accent1 border="2pt solid accent1-50%" size=18pt color=#FFFFFF>…</shape>`;
  a slot's on its marker (`::title box="…" size=44pt color=tx1::`), a line's
  outline as `border` on `<line/>`. A paragraph's own properties end its
  paragraph (`{…}` before `<p/>` or `</shape>`, or at the end of a slot
  line); a run's are `[text]{…}`. A property left out is not there (no
  fill, no outline). A changed value writes `spPr`/`a:ln`/`a:rPr` on the
  object and keeps its `p:style`. *Why:* round 6 measured showing only what
  the object sets (the pptx canvas audit's proposal): a quarter of the tasks
  (a read of an inherited value, an edit that must keep one) could not be
  done, and one was answered wrong; F1 did all 48, at 1.27× today's text
  against 1.14× on the corpus.
- **Text formatting** (built: `font`, `size`, `color`; the paragraph
  properties are still proposed). Every run of a slot or shape
  shows the font, size and colour it has, from the run's `a:rPr` over what
  it inherits: the shape's list style and `p:style` font, its layout and
  master placeholder, the master's title, body or other text style, the
  presentation's default text style, and last the theme's minor font, 18 pt
  and `tx1`. What all of an object's shown text shares is on its tag or
  marker, what a paragraph's shares beyond that ends the paragraph
  (`{size=32pt}`), and the rest is `[text]{…}` (lifting, as §5.2). Spaces and
  line breaks carry no formatting of their own in the text: they take the
  text around them. `font` is the East Asian font where the run has one,
  else the Latin one; writing it sets `a:latin` (and `a:ea` where the run
  shows an East Asian font). Colours are §5.1's: a scheme colour's
  `lumMod`/`lumOff` in whole percents is `accent1+40%`/`accent1-25%`, other
  adjustments `accent1*`, `a:alpha` `/NN%`; a gradient, pattern or picture
  fill is shown and kept. Notes show no formatting. A group's shapes show
  theirs as a slide shape does (see Groups).
  - A value left as shown keeps the run's XML. A changed one is written on
    the run's `a:rPr` in schema order, other children kept; a value equal to
    what the run inherits removes the run's own, so writing a title back at
    its layout's 44 pt leaves the file as it was. A property left out takes
    what the run inherits, and the write shows it again: a bare marker
    (`::title::`) on a slot that showed `size=44pt` takes its own
    placeholder's and layout's size, whatever else the write adds or
    removes on other slides.
  - Changing a slide's layout keeps the formatting the text shows, as it
    keeps boxes: a run whose size or colour came from the old layout gets it
    as its own (a kept colour copied as the old layout stores it). To take
    the new layout's, leave the property out.
  - A run's fingerprint leaves out what the text shows of it (size, fill,
    fonts), so a restyled run is found again. Refused: a kept colour
    (`accent1*`, `gradient`) written where the run does not show it, an
    unknown key (`colour`), a value outside the grammar.
- **Fill** (built). A slot or shape shows the fill it has as `fill=` after
  its box (`<shape id="s9" name="Oval 8" box="…" kind="ellipse" fill=accent1+40%/>`,
  `::title box="…" fill=accent2::`): its `p:spPr`'s own, else its
  `p:style` `a:fillRef` into the theme's fill styles (the style's `phClr`
  the reference's colour, its adjustments kept), else, for a placeholder,
  its layout's and master's placeholder's. No fill shows nothing, and a fill
  left out is none; a gradient, pattern or picture fill is shown
  (`fill=gradient`) and kept while left as shown, as is a colour the style
  adjusts other than by Office's tints (`fill=accent1*`). A two-stop linear
  gradient, its stops at the start and end in colours the text writes, is
  shown and written as `fill="linear <angle> <from> <to>"`
  (`fill="linear 90 accent1 #FFFFFF"`): its angle in whole degrees
  clockwise from left-to-right (`a:lin ang`), its two stops' colours. A
  changed angle or colour writes only that part, the rest of `a:gradFill`
  kept; a new one is written with `scaled="0"`. Other gradients (more
  stops, a path, stops elsewhere) stay `fill=gradient`.
  - A fill left as shown keeps the XML. A changed one is set in `p:spPr`
    after the geometry and before the outline, other children kept; one equal
    to what the style or layout gives removes the shape's own; leaving a
    style's fill out writes `a:noFill`. A bare marker (`::title::`) takes
    its layout's fill as it takes its box. A layout change keeps the fill the
    text shows (a kept one copied from the old layout).
  - The shape's fingerprint leaves its fill out, as its geometry. Refused:
    writing a kept fill anew, `background=` and other spellings (the key is
    `fill`).
- **Outline** (built). A slot, shape or line shows its outline as
  `border="<width>pt <style> <colour>"` after its fill, and a line its
  arrowheads as `start=` and `end=` (`triangle`, `stealth`, `diamond`,
  `oval`, `arrow`) at its `from` and `to` ends:
  `<line id="s8" name="…" from="…" to="…" border="0.75pt solid accent1*" end=arrow/>`.
  The outline is the object's own `a:ln` over its `p:style` `a:lnRef` into
  the theme's line styles (the style's `phClr` the reference's colour), over,
  for a placeholder, its layout's and master's placeholder's; a width nothing
  sets is PowerPoint's 0.75 pt. Dashes show as §5.1's styles (`dashed`,
  `dotted`, `dash-dot`, `dash-dot-dot`; `double` for a double line); a
  gradient or pattern line shows no border and is kept while left so, and
  `triple`, `thin-thick` and `thick-thin` are shown and kept.
  - A value left as shown keeps the XML. A changed one writes only the
    components that changed, in `a:ln`'s schema order, other children kept:
    a new width is `w`, a new colour the line's fill, a new style
    `a:prstDash` (or `cmpd`), an arrowhead `a:headEnd`/`a:tailEnd`'s
    `type`. An outline equal to what the style or layout gives removes the
    object's own `a:ln`; leaving a style's outline out writes `a:noFill`. A
    new line is drawn `1pt solid tx1` unless its text says otherwise, and a
    bare marker takes its layout's outline.
  - The object's fingerprint leaves its outline out. Refused: a kept colour
    or style written anew, `outline=`, `stroke=` and other spellings (the key
    is `border`), `fill=` on a line (its colour is its border's), and
    arrowheads on a shape or slot.
- **Preset shape** (built). A slot, shape or line shows its DrawingML
  preset as `kind="…"` right after its box (`kind="roundRect"`,
  `kind="chevron"`, a connector's `kind="bentConnector3"`), and the
  preset's adjustments, when the file sets them, as `adj="…"`: one number
  for a preset whose one guide is `adj` (`adj="16667"`), else its guides by
  name (`adj="adj1=50000 adj2=50000"`), in the file's units (thousandths of
  a percent of the shape's size for most, as PowerPoint stores them). The
  preset is the object's own `a:prstGeom`, else, for a placeholder, its
  layout's and master's placeholder's. A rectangle, and a straight line
  (`line`, `straightConnector1`), show no kind; adjustments left out are
  the preset's own. Custom geometry (`a:custGeom`) shows as
  `kind="custom"`: its paths are kept as the file has them, and a preset
  written in its place replaces them. Guides that are formulas rather than
  values are kept and not shown.
  - A kind and adjustments left as shown keep the XML. A changed kind
    writes `a:prstGeom`'s `prst` and the adjustments the text gives (none:
    the new preset's own); changed adjustments rewrite `a:avLst`. A kind
    left out writes `rect`, or `straightConnector1` for a connector (a
    `line` stays one). One equal to what the layout gives removes a
    placeholder's own. A new text box or line may take a kind, and a bare
    marker takes its layout's.
  - The object's fingerprint leaves its preset out. Refused: a kind that is
    not a DrawingML preset (with the nearest names), adjustments that are
    not numbers or `name=number` pairs, `kind="custom"` on a shape that is
    not custom (it cannot be written anew), `adj` on custom geometry, and
    `shape=`, `preset=` and other spellings (the key is `kind`).
- **Effects** (built). A slot, shape or line shows what it draws beyond its
  fill and outline as a summary, `effects="…"`, last on its tag: the names
  of its effects in the file's order, from `shadow` (an outer or preset
  shadow), `inner-shadow`, `glow`, `soft-edges`, `reflection`, `blur` and
  `fill-overlay`, or `custom` for an effect graph (`a:effectDag`):
  `<shape id="s3" name="Card" box="…" fill=#FFFFFF effects="shadow"/>`. They
  are the object's own `a:effectLst`, else its `p:style` `a:effectRef` into
  the theme's effect styles, else, for a placeholder, its layout's and
  master's placeholder's. No effects show nothing. The summary does not
  show an effect's settings (a shadow's blur, distance or colour), and 3-D
  (`a:scene3d`, `a:sp3d`) is not an effect here.
  - Effects left as shown keep the XML. Leaving them out writes none: the
    object's own `a:effectLst` goes, or an empty one is written over a
    style's or layout's. `effects="shadow"` on an object without a shadow
    writes PowerPoint's preset outer shadow (Offset: Bottom Right, black at
    40%). Effects equal to what the style or layout gives remove the
    object's own.
  - The object's fingerprint leaves its effects out. Refused: any other
    change (adding a glow, a shadow to a list with other effects), a name
    outside the list, and `shadow=`, `effect=` and other spellings (the key
    is `effects`).
- **Pictures** are a line each, `<picture id="s7" name="지도" box="…"
  src="media/image1.png" crop="10 0 5 0" mask="ellipse" alt="…"/>`, in this
  attribute order; `crop`, `mask` and `alt` are left out when the picture has
  none (§6 round 6: an unwritten value is not there).
  - `src` is the image: a part of the package, named from the presentation's
    folder (`ppt/media/image1.png` is `media/image1.png`). Another picture's
    `src` shows the same image: the slide gets a relationship to it (or reuses
    the one it has), and an image nothing names any more goes with its
    relationship.
  - `crop="l t r b"` is `a:srcRect`: the percent of the image cut off at its
    left, top, right and bottom edges, shown with at most one decimal (a
    negative value leaves space beside the image). Like a box, a value left as
    shown keeps the stored thousandths of a percent exactly; a changed one is
    written as given, an unchanged `crop` leaves `a:srcRect` untouched, and no
    `crop` removes it. Left and right together, and top and bottom together,
    stay under 100.
  - `mask` is the preset shape the picture is cut to (its `a:prstGeom`), one
    of DrawingML's preset names (`ellipse`, `roundRect`, `hexagon`, …); no
    `mask` is a rectangle. A new mask takes its preset's own adjustments.
  - `alt` is the alternative text (`p:cNvPr descr`).
  - Each of them, changed, is written into its own XML only (`r:embed`,
    `a:srcRect`, `a:prstGeom`, `descr`), everything else in the picture kept;
    left as shown, the picture's XML is not touched (GetPut). The picture's
    id and name never change; its outline, effects and fill stay in the
    remainder.
  - A picture the text cannot hold whole stays a `<keep kind="picture"/>`
    line: one with artistic effects or a duotone, a video or sound shown as
    a picture, a linked image, one cut to a custom shape, one in
    `mc:AlternateContent`. A picture filling a placeholder is its slot's
    line (§5.3, Slots).
- **Tables** (built 2026-12-04, §10 item 14) are a `<table>` line, the
  table's rows as a pipe table, then `</table>`:

  ```
  <table id="s3" name="Table 2" box="72 144 576 144" cols="192 192 192" style="Medium Style 2 - Accent 1" look="header-row banded-rows" size=18pt>
  | 분기 | 매출 | 증감 |
  |---|---|---|
  | 1분기 | 1,120 | +3% |
  | {fill=#FFF2CC} 합계 || +8% |
  </table>
  ```

  - The tag holds, in this order, `id` and `name` (an existing table's; a
    new table has neither), `box`, `cols` (each column's width in points,
    `a:gridCol`), `style` (the table style by name), `look` (the style
    options that are on: `header-row`, `total-row`, `banded-rows`,
    `first-column`, `last-column`, `banded-columns`, `a:tblPr`'s
    `firstRow` … `bandCol`) and the text formatting all the cells share.
    The box's width is the columns' sum, which is what PowerPoint draws
    whatever the frame stores; `cols` that do not add up to it are refused.
  - A style's name is the deck's (`ppt/tableStyles.xml`), or PowerPoint's
    for the built-in styles a deck names by id without defining them
    (`Medium Style 2 - Accent 1`, `Medium Style 4`, `No Style, Table Grid`,
    `No Style, No Grid`); an id with neither shows as itself. PowerPoint
    for Mac 16 draws such a built-in style and keeps its id on save
    (checked 2026-12-04).
  - Rows and cells are §5.2's pipe table: `^^` and `||` merges
    (`rowSpan`/`vMerge`, `gridSpan`/`hMerge`), `<p/>` paragraphs, and a
    cell's own `fill`, `border-top` … `border-left` and `valign` as `{…}`
    at its start (`{…}` after a row applies to its cells). A cell's text
    shows the formatting its runs set as a shape's does; what the style
    gives (the header's bold, the banded fills) is not shown.
  - Written as PowerPoint writes them (probes of 2026-12-04): an added row
    copies the row before it (its height, each cell's `a:tcPr`), an added
    column the column before it, and the frame grows or shrinks by the rows
    added or removed while the text keeps the box's height; a box height
    the text changes scales the rows. The frame's width becomes the
    columns'. A changed cell keeps its paragraphs' XML as a group's shapes
    do (character alignment). A new table takes its style and options as
    written, rows of equal height filling its box (at least PowerPoint's
    29.2 pt), and is named `Table N`.
  - Left as shown, a table's frame is not touched (GetPut). Its fingerprint
    leaves out its box, grid, style and options and its rows. Refused:
    rotation, a cell's gradient, pattern or picture fill written anew,
    paragraph styles in cells, and a table in a group (that stays
    `<keep kind="table"/>`). A table filling a placeholder is its slot's
    lines (§5.3, Slots).
- **Charts** (built 2026-12-04, §10 item 16) are one line holding their
  data, the table their embedded workbook keeps (categories down, series
  across):

  ```
  <chart id="s3" name="Chart 2" box="64 120 480 340" type=column title="분기별 실적" categories="1분기|2분기|3분기" series="매출: 1.2|2.1|3.3; 해외 비용: 1.8||2.4"/>
  ```

  - The tag holds, in this order, `id` and `name` (an existing chart's; a
    new chart has neither), `box`, `type` (`column`, `stacked-column`,
    `percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`,
    `stacked-line`, `area`, `stacked-area`, `pie`, `doughnut`, `scatter`),
    `title` (none when the chart shows no title of its own),
    `categories` (the names, separated by `|`) and `series` (each its name,
    a colon and one value per category, separated by `|`; series separated
    by `;`). An empty value is a gap; a value is a plain number; `\|`,
    `\;`, `\:` and `\\` write those characters in a name.
  - A chart is shown when its embedded workbook is in the package and its
    references follow the usual layout of that sheet: categories down
    column A from row 2, one series per column from B, each series' name in
    row 1. The values shown are the chart's cache, which is what PowerPoint
    draws. Legend, axes, colours, data labels and the chart style are not
    shown and are kept.
  - Written as PowerPoint writes them (probes of 2026-12-04, Excel and
    PowerPoint for Mac 16): a changed value rewrites the cache and the
    embedded sheet's cell; an added category or series writes a new row or
    column, grows the sheet's table and extends every series' references
    and caches; an added series takes the next theme accent, as PowerPoint
    gives it, not its neighbour's look; a changed type rewrites the plot
    element as *Change Chart Type* does, keeping every series (a pie or a
    doughnut keeps them all and draws its first); a removed title deletes
    it (`autoTitleDeleted`). A new chart starts from what PowerPoint's
    *Insert › Chart* writes (its chart style, colours and embedded workbook
    with its table), takes the data, type and title as written, and is
    named `Chart N`. PowerPoint for Mac 16 opens such a deck with no repair
    prompt and draws the charts (checked 2026-12-04).
  - Left as shown, a chart's frame and parts are not touched (GetPut).
    Still `<keep kind="chart"/>`: a chart whose sheet is not the usual
    layout, a linked workbook, a combination, 3-D, stock, radar or other
    chart, and a chart in a group. A chart filling a layout's placeholder is
    its slot's line (§5.3, Slots).
- **Diagrams** (built 2026-12-05, §10 item 24) are a SmartArt graphic's
  nodes, read from its data model (the frame's `r:dm`), as a block:

  ```
  <diagram id="s3" name="Diagram 2" box="48 110 600 360" layout=vList5>
  - 1단계<p/>서류 심사
    - 지원서 접수
  -
  </diagram>
  ```

  - The tag holds `id`, `name`, `box` and `layout`, the last segment of the
    layout's `uniqueId` (else the data's `loTypeId`). Each node is a `-`
    line, its child indented two spaces, in the order of the `parOf`
    connections' `srcOrd`; `<p/>` separates a node's paragraphs (its
    `dgm:t`), and a bare `-` is an empty node. Node text is plain: marks
    the file sets are kept on the characters that stay.
  - A graphic is shown when its nodes are at most two levels of plain
    paragraphs, every node a `node` point joined by `parOf`; anything else
    (an assistant node, a third level, a field, a picture in a node, a
    data part that is missing) stays `<keep kind="diagram"/>`.
  - Written as the data model, which PowerPoint lays the graphic out from
    (probed in PowerPoint for Mac 16.115.1, 2026-12-05). Left as shown, the
    frame and its parts are not touched (GetPut). A text edit keeping the
    tree's shape rewrites the nodes' `dgm:t` (each character keeping the
    run of the one it aligns with) and the same text in the drawing cache
    (`dsp:sp`); if the old text cannot be found there, the cache goes. An
    added, deleted or moved node rewrites the points and connections: a new
    node is a `node` point with fresh `parTrans`/`sibTrans` points and a
    `parOf` connection, taking a sibling's `custT`, `dgm:spPr` and first
    run properties (one run per paragraph), a deleted node takes its children, connections and
    presentation points, `srcOrd` is renumbered, the presentation points
    under each `presParOf` parent are put in their nodes' new order (the
    last node still without its spacer), since PowerPoint lays the graphic
    out from them, and the drawing cache, its slide relationship, its
    content-type override and the `dsp:dataModelExt` go. A
    moved or resized box writes the frame's `a:xfrm` only; a deleted block
    takes the frame and its parts.
  - Refused, with the reason: a new `<diagram>` (a graphic is made in
    PowerPoint), a changed `layout`, a third level and formatting inside a
    node. A diagram in a group is one of its objects, its nodes edited in
    place.
- **Other objects** the format does not model are
  a `<keep id kind summary box/>` line each (§5.1). They may be moved, resized,
  reordered or deleted, and their `id`, `kind` and `summary` never change;
  the id is made from the object without its geometry, so a moved or resized
  object keeps it. Resizing a table kept this way scales its column widths and
  row heights; a picture, moved or resized, keeps its crop. An object stored in more than one form
  (`mc:AlternateContent`) is shown with its box and not moved here. Deleting one removes its parts; refused while an animation plays
  on it.
- **Lines and connectors** are `<line id="s6" name="…" from="x y" to="x y"/>`:
  the two ends, not a box. Writing them rewrites `a:off`, `a:ext` and the flips.
  Its outline, arrowheads and kind (a straight, bent or curved connector)
  are shown (Outline and Preset shape, above), and its ends' attachments
  as below.
  - *Attached connectors* (built). A connector's end attached to an object
    the text shows by id (its `stCxn` or `endCxn` names a shape, picture or
    group, top-level or in a group) shows as that object's id and
    connection site instead of a point: `to="s2.1"`. An end attached to a
    slot or a `<keep/>` object shows its point, as before. A turned line
    shows its ends where they are on the slide, through its rotation.
    - When the object moves or is resized, or the text attaches the end to
      another site or object, the end is put on the site again: the site
      from the object's preset (`rect`, `roundRect`, `diamond` and the
      flowchart process and decision shapes: the middles of the sides, top,
      left, bottom, right; `ellipse`: eight round it from the top) through
      its flips, rotation and group, and the connector's box from its ends,
      its rotation kept. A straight connector lands exactly; an elbow
      (`bentConnector2`, `bentConnector3`) is routed by its ends, its bend
      back at the midpoint. An end neither moved nor re-attached keeps its
      stored point, so an unchanged connector stays byte-exact.
    - An end written as a point comes loose (its `stCxn`/`endCxn` goes). A
      new line may be drawn attached, `<line from="s4.2" to="s2.1"/>`.
      This also works when the target is deleted before the same export:
      the slide remainder retains the target ids shown at import. Hidden
      attachments to slots or `<keep/>` objects stay as stored. Older
      serialized remainders without this provenance remain readable; a
      fresh import supplies it for combined detachment and target deletion.
    - The connector's fingerprint leaves its attachments out. Refused, with
      the connector and the reason named: rerouting a curved or other
      connector, an object whose sites are not known (another preset,
      custom geometry, a group), a site it does not have, an object not on
      the slide, one in a turned or flipped group, and moving an object a
      connector inside a group or a `<keep/>` is attached to, unless that
      connector's end is written in the same edit.
- **Groups** are a `<group id name box>` line, the group's objects, then
  `</group>`. Its objects show slide coordinates (through the group's child
  offset and extent), and the group's box is the box around them. Changing the
  group's box moves or scales the whole group, and canonical form writes its
  objects' new boxes. Changing its objects moves the group's box with them. A
  group box that disagrees with changed objects is refused. An object in a
  group is written as at the slide's level, a picture as `<picture/>`, another
  object as `<keep id="s12" kind summary box/>` with its shape id. A group's
  shapes show their text, text formatting and fill as a slide's shapes do,
  inheriting as shapes that are not placeholders, and all three may change:
  an unchanged paragraph keeps its XML; a changed one keeps its `a:pPr` and
  `a:endParaRPr`, and each character takes the run of the old character it
  aligns with (a character-level diff), marks and formatting set where the
  text changes them; paragraphs added follow the last one. A paragraph
  holding what the text does not show (a field) is refused. The group's
  fingerprint leaves its shapes' paragraphs and fills out. A SmartArt
  graphic in a group is its `<diagram>` block, its nodes edited as at the
  slide's level. Otherwise only
  the boxes of a group's objects change here: their names and number stay
  (refused with the reason). Groups are never created or ungrouped here.
  - *Turned and flipped groups* (built). A group with a rotation or flips
    shows them on its tag, `<group id="g3" name="…" box="…" rot="347">`, and
    its objects as they are in it before its turn and flips (in the box the
    group's line shows). Moving, resizing, turning or flipping the whole
    group writes its `a:xfrm` only, its objects following. Its objects'
    text, formatting, fill, outline, kind and effects are written in place,
    and an object may move or resize within the box its objects fill.
    Refused, with the reason: moving or resizing an object beyond that box,
    which would re-derive the group's child offset and extent and move its
    turn's centre, and so the other objects on the slide.
- **New objects** are written without `id`; the export gives ids and names
  (`TextBox 4`, `Straight Connector 10`), and the file read back shows them.
  They are:
  - a text box, `<shape box="…">text</shape>`;
  - a picture, `<picture box="…" src="…"/>` (with `crop`, `mask` and `alt` if
    wanted), showing an image of the package or a file the host hands the
    write by that name (the engine's `export_with_files`; the CLI does not
    hand files over yet, so there such a write is refused with the reason).
    A host's file must be a PNG, JPEG, GIF or BMP image; it
    becomes a new image part (`media/image5.png`), which the text read back
    shows as the picture's `src`. A new picture in a slot is its slot's
    line (§5.3, Slots); when the host hands the file to the text model as
    well (`PptxModel::with_files`), the text the write returns shows the
    box and crop it takes in an empty slot, as for an image of the package
    (a file that is not an image shows neither, and the export refuses it);
  - a line, `<line from="…" to="…"/>`.

  Nothing else is created: a new `<keep/>` of another kind, a new group or an
  invented id is an error.
- **New slides and decks from a template** are written with `layout:` and bare
  slot markers, with no geometry: every slot sits where its layout puts it,
  and the text the write returns shows each slot's box. The old, geometry-free
  form still reads (a shape written without its box keeps its box); its bare
  markers put an existing slot back in its layout's place.

### 5.4 Spreadsheet

A grid does not fit a text view, so the Spreadsheet splits in two:

- **Workbook structure as text** — sheets, tables, column types and formats,
  formulas, charts, placeholders:

  ```
  ---
  type: spreadsheet
  format: xlsx
  schema: 1
  ---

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
  ```

  *Proposed (§10 item 10):* formatted cells are `<format range="E4:H4"
  fill=bg2-10% border-top="2.25pt solid bg1" bold/>` lines in the sheet
  block, one per rectangle of cells with the same effective formatting that
  is not Normal's, `style="Name"` on ranges in a named cell style; they are
  written by a `format` range operation
  (`{"op": "format", "range": "매출!A1:D1", "set": {"fill": "#D9D9D9", "bold": true}}`),
  which sets the properties written on every cell of the range and keeps
  the rest; `border` sets all four sides of every cell and `outline` the
  outer edges of the range. A `<format default font=Calibri size=11pt color=tx1/>`
  line at the top is Normal's, so a cell in no range line reads on its own.
  Excel border styles show as widths (hair 0.25pt, thin 0.75pt, medium
  1.5pt, thick 2.25pt, double 2.25pt) and a written width snaps to the
  nearest one; theme colours stay names (`accent2+80%`). Round 6 part D, on
  three corpus workbooks: 25/25 per model on the first try, every op valid.

  Built (2026-09-30), and settled there:
  - The default line comes after the front matter, before the first sheet:
    the Normal style's (`cellStyles` `builtinId="0"`, its `cellStyleXfs`
    entry) font, size and colour, and any other key where Normal is not
    none, off, general, bottom or indent 0. A sheet's lines come right
    after its `<sheet>` line, ordered by top-left cell; each is a run of
    equal cells along a row, stacked over consecutive rows with the same
    columns. A line shows a cell's own style (`s`) only: column and row
    styles of cells the sheet does not hold are not shown.
  - Values: the theme index as Excel numbers it (0 `bg1`, 1 `tx1`, 2 `bg2`,
    3 `tx2`, 4–9 the accents, 10 `hlink`, 11 `folHlink`); a `tint` within
    0.05% of a whole percent is `+N%`/`-N%`, any other `*`; an `rgb` colour
    and the legacy `indexed` palette as `#RRGGBB`; a font colour left
    automatic and a solid fill without a colour as `#000000`; a font without
    a name shows no `font`. `centerContinuous` shows as `center`;
    `slantDashDot` as `1.5pt dash-dot`.
  - The lines are read-only: a text whose lines differ from the workbook's
    is refused with the operation to use. The `format` operation
    changes a cell's style to a copy with the written keys changed (a new
    font, fill or border only when no existing one is equal; a new `xf`
    only when none is), so number formats, wrap, rotation, protection and
    diagonal borders stay; setting `font` drops the font's theme `scheme`,
    which would win over the name; an indent on general, centred or
    justified text makes it left-aligned, as Excel does. Cells in the
    range that the sheet does not hold are made; at most 100,000 cells per
    operation. Refused: a gradient, pattern or picture fill, `/NN%`
    opacity, a `*` colour, border styles other than the six, `style`
    (shown, not written yet), and a key of another kind with a hint
    (`first-line` → `indent`).

  `range` on `<sheet>` is the used range, tables included. A column's type
  is `text`, `number`, `date` or `mixed` (cells of more than one kind, or
  empty cells in General format). Merged cells are `<merge range="A1:G1"/>`
  lines: the model may keep, add, remove or change them. A merge is a
  rectangle of two or more cells; overlapping or out-of-grid ranges are
  refused. Cell hyperlinks are
  `<hyperlink range="H4" target="https://example.com/sales"/>` lines
  (optional `location` for a sheet cell or defined name, `display` and
  `tooltip`). Notes are
  `<note range="A3" author="작성자" text="월은 매월 1일로 적습니다."/>`
  lines; a newline in the text is `&#10;`. The model may keep, add, remove
  or change both. Data validations are
  `<validation range="B2:B1201" type="list" formula1="&quot;강남,서초,송파&quot;"/>`
  lines (optional `operator`, `formula2`, `allowBlank`, `showInputMessage`,
  `promptTitle`, `prompt`, `showErrorMessage`, `errorTitle`, `error`,
  `errorStyle`; `formula1`/`formula2` are Excel's formula text: a quoted
  list keeps its quotes, a range or name stays unquoted;
  `showInputMessage`/`showErrorMessage` are omitted when on, the text
  default, and written `"false"` when off).
  Conditional formats that the text models (`cellIs`, `expression`,
  `dataBar`) are
  `<conditional-format range="F4:F48" type="cellIs" operator="lessThan" formula="3000000" dxf="fill=#FFC7CE"/>`
  lines, one per rule (`formula2` for `between`, `stopIfTrue`, `dxf` the
  differential formatting as the cell vocabulary). A data bar is
  `<conditional-format range="E4:E15" type="dataBar" min="num:0" max="max" fill="#638EC6"/>`
  (`min`/`max` one token: `min`, `max`, `num:0`, `percent:50`,
  `percentile:90`, `formula:=A1`; `fill` is `#RRGGBB` or a theme colour).
  Line order is Excel's
  sheet-wide `priority` order (lower number wins when formats conflict);
  import prints lines sorted by that priority (stable on ties), and a
  rewrite writes `priority` as the 1-based line index. Adjacent lines with
  the same range share one `conditionalFormatting` element; separate
  elements with the same `sqref` are valid. The model may keep, add,
  remove or change them (a data bar: its range, min/max and colour).
  Unedited x14 data-bar extensions (negative fill, axis, gradient, border)
  stay as stored; a rewrite of the modelled fields patches those in place.
  A sheet with more merged ranges, hyperlinks, notes,
  validations or conditional formats than the text will hold (1,024) keeps
  that kind as a `<keep/>` placeholder, because listing tens of thousands of
  ranges would grow the structure with the grid (rule 11). Overlapping
  hyperlinks or notes, a hyperlink whose
  relationship is not a unique external Target, and a threaded comment stay
  placeholders. A conditional format that is not `cellIs`, `expression` or
  `dataBar` (a color scale or icon set), whose dxf the vocabulary cannot
  write, or whose x14 data-bar extension cannot be carried faithfully,
  stays a placeholder for that sheet. Drawing shapes are
  `<shape name="입력 안내" anchor="B25:D27">text</shape>` lines (a newline
  in the text is `&#10;`; an empty shape is self-closing). Grouped shapes
  are a `<group name="신호등">` … `</group>` wrapper; each member is a
  shape line or a nested group, and members share the group's two-cell or
  one-cell anchor. The model may keep, add, remove or change them.
  Geometry, fills, outlines, WordArt and other styling the syntax does not
  name stay as the original XML. A connector, cell-linked text
  (`textlink`), an absolute-anchor object, or a group that holds those, a
  picture or a chart stays a placeholder (charts and pictures are lines of
  their own, below). A sheet with more than 1,024 modelled shapes keeps
  them as placeholders. Pivot tables are `<keep/>` placeholders (rule 8). A value that breaks a validation is refused when
  the rule can be checked.

- **Cell data** is read through a row window of one table or range: a pipe
  table whose first column is the read-only sheet row number, then one cell
  per column with the value as displayed (`12,000,000`, `00417`), blank rows
  included. A large sheet is read one window at a time (rule 11); the whole
  sheet is never assumed to fit. `rows` picks the sheet rows of a table's
  window; cells outside tables are read by range, one column per letter:

  ```
  <data table="Sales" rows="2:3">
  | row | 월 | 매출 | 원가 | 이익 |
  |---|---|---|---|---|
  | 2 | 2026-01 | 12,000,000 | 8,400,000 | 3,600,000 |
  | 3 | 2026-02 | 11,200,000 | 7,900,000 | 3,300,000 |
  </data>
  <data sheet="매출" range="F1:G2">
  | row | F | G |
  |---|---|---|
  | 1 | 목표 | 150,000,000 |
  | 2 |  |  |
  </data>
  ```

  A `<data>` block is a read-only view, not part of the structure text: a
  write that still holds one is refused once per block, saying so and that
  cells change through range operations (`hanji ops`).

- Cell data is written by **range operations**: a JSON list of ops from a
  closed set, applied in order — `set`, `append_rows`, `insert_rows`,
  `delete_rows`, `fill_formula`, `set_type`, `add_column`, `sort`,
  `add_table`, `add_sheet`. The model never types bulk rows. A value that
  starts with `=` is stored as text, with a notice (§8); formulas are written
  only as a column's `formula` or by `fill_formula`.

  ```json
  [{"op": "set", "range": "매출!B73", "values": [[18420000]]},
   {"op": "append_rows", "table": "Sales", "rows": [{"월": "2026-08", "매출": 12400000}]}]
  ```

- The report of the operations also says what they did for a person to read
  (`OpReport::changes`): each cell `set` changed, with its displayed value
  before and after and the names of its row and column, and one entry for
  each other operation. A cell-by-cell comparison of two revisions
  (`XlsxEngine::cell_diff`) cannot give this: a row inserted at the top
  changes every cell below it.

- A file and a copy changed in another program have no operations between
  them. `XlsxEngine::changes_between` gives a person the cells that hold
  another value or formula in the same form as the operations report, matched
  by sheet name and address.

- What some revisions wrote to cells can be taken back while what others
  wrote since stays (`XlsxEngine::put_back`): a cell goes back when it still
  holds what those revisions wrote, matched by address, so it is only for
  revisions between which no rows moved.

- The compressed view (SpreadsheetLLM-style anchors and a value index) is not
  the default: it is retested on large sheets as a later option for overview
  reads (§6 round 4).
- Formulas use Excel structured references (`Table[Column]`, `[@Column]`) —
  the formula dialect models already know.
- Formula results are computed by an engine before export (§7), so viewers
  that do not recalculate do not show 0.

- **Charts** (built 2026-12-04, §10 item 16) are one line in their sheet's
  block, in drawing order, naming the cells they plot:

  ```
  <chart name="차트 1" anchor="H5:M20" type=column title="지점별 매출" categories=매출!$B$4:$B$18 series="매출!D3: 매출!$D$4:$D$18; &quot;목표&quot;: 매출!$G$4:$G$18"/>
  ```

  - The tag holds, in this order, `name` and `anchor` as a `<shape>` has
    them (Excel's two-cell anchor; a one-cell anchor shows its cell),
    `type` (the 13 gallery names of §5.3), `title` (none when the chart
    shows no title of its own), `categories` (a range; none when the chart
    has none) and `series` (each its name, a cell reference or a `"text"`,
    then `: ` and its values range; series separated by `;`). Every range
    names its sheet, as the chart's formula does (`'매출'!$B$4:$B$18`
    stays quoted), and is one row or one column.
  - A chart is shown when it is a chart frame on a worksheet, not in a
    group, whose chart part no other frame shows, of a type the list names,
    whose every series reads ranges of this workbook's sheets (a literal
    name is fine, a literal list of values is not) and shares one
    categories range. Its values are not shown: they are the cells, edited
    with range operations.
  - Written as Excel writes them (probes E1–E4 of 2026-12-04, Excel for
    Mac 16): a line is matched to a chart by the same line, then its name,
    then its anchor, then its ranges; a changed name or anchor rewrites the
    frame's name and anchor (a single cell on a two-cell anchor moves the
    chart and keeps its size in cells); a changed type rewrites the plot
    element as *Change Chart Type* does, keeping every series; a removed
    title deletes it (`autoTitleDeleted`); changed ranges rewrite each
    series' `c:f` and its caches from the cells: numbers as the cells store
    them (the values cache keeps its `formatCode`), names and categories as
    the cells show them, an empty cell a gap. An operation that changes
    cells a chart reads (or moves its rows) rewrites that chart's caches
    the same way, as Excel does when it saves. A deleted line removes its
    anchor, its chart part, the relationship and content type, and the
    chart's own parts nothing else reaches (and the drawing when it is left
    empty). A new chart is a two-cell anchor named as written (a single
    cell: a one-cell anchor of Excel's new-chart size, 5 × 3 inches) with
    a chart part from what Excel's *Insert › Chart* writes, taking the
    type, title and ranges as written; a sheet without a drawing gets one.
    Refused: a range on a sheet the workbook does not have, a range that is
    not one row or one column (each naming its series), a type the list
    does not name, and a chart line in a chart sheet's block.
  - Left as shown, a chart's anchor and parts are not touched (GetPut).
    Still `<keep kind="chart"/>`: a chart whose values are a literal list,
    whose series do not share one categories range, a combination, 3-D,
    stock, radar or other chart, a chart in a group, a chart part two
    frames show, and a chart sheet's chart.

- **Pictures** (built 2026-12-05, §10 item 17) are one line in their
  sheet's block, in drawing order, the Presentation's `<picture/>` tag
  placed like a shape:

  ```
  <picture name="그림 1" anchor="E9:G14" src="media/image1.png" crop="10 0 5 0" mask="ellipse" alt="빨간 사각형"/>
  ```

  - The tag holds, in this order, `name` and `anchor` as a `<shape>` has
    them (Excel's two-cell anchor; a one-cell anchor shows its cell),
    `src` (the image part, named from the workbook's folder:
    `xl/media/image1.png` is `media/image1.png`), and `crop`, `mask` and
    `alt` as a slide's picture has them (§5.3 **Pictures**), each left out
    when the picture has none. Another picture's `src` names the same
    image; a new picture or a changed `src` names an image the file
    already has.
  - A picture is shown when it is an `xdr:pic` in a two-cell or one-cell
    anchor, not in a group, whose image is embedded (`r:embed`) in the
    package. Rotation, flips and picture effects are not shown and stay as
    the original XML.
  - Written as Excel writes them (probes X1–X3 of 2026-12-05, Excel for
    Mac 16): a line is matched to a picture by the same line, then its
    name, then its anchor, then its `src`; a changed anchor rewrites
    `from`, `to` and `a:xfrm` (computed from the sheet's column widths and
    row heights) and keeps `editAs` (a single cell on a two-cell anchor
    moves the picture and keeps its size in cells); a changed name
    rewrites `cNvPr name`, a changed `alt` its `descr` (none removes it);
    `crop` writes `a:srcRect` in thousandths of a percent, a value left as
    shown keeping its stored value; `mask` writes `a:prstGeom`; a changed
    `src` points `r:embed` at the image, through the relationship the
    drawing has or a new one, and an image nothing uses any more goes. A
    deleted line removes its anchor, its relationship and an image nothing
    else uses (and the drawing when it is left empty). A new picture is
    what Excel's *Insert › Pictures* writes: a `twoCellAnchor
    editAs="oneCell"` holding an `xdr:pic` with the next `cNvPr id`, the
    name as written, an empty `a:picLocks`, the image's `r:embed` with
    `a14:useLocalDpi val="0"`, `a:stretch`, an `a:xfrm` from the anchor,
    and `prstGeom rect` or the mask; a single cell is a one-cell anchor of
    the image's own size in pixels at 96 dpi (a PNG, JPEG, GIF or BMP),
    else of a new shape's 1.5 × 0.75 inches. A sheet without a drawing
    gets one. Refused: a `src` that is not an image of the file (a path, a
    web address, a part the file does not have), a crop that cuts off the
    whole image, a mask that is not a preset name, and a picture line in a
    chart sheet's block.
  - Left as shown, a picture's anchor and parts are not touched (GetPut).
    Still `<keep kind="picture"/>`: a linked picture (`r:link`), a
    camera-tool picture, one cut to a custom shape, a picture in a group or
    in an `mc:AlternateContent`, and a picture in a chart sheet.

### 5.5 No Document in its other format

*Dropped 2026-12-03.* Built 2026-10-05 (SIN-177) as `hanji export DOC PATH
--format hwpx|docx` with a report of what did not cross, and removed. docx
and hwpx are different formats with different features (sections, headers
and footers, fields, drawings, table position and styles, a style set of
their own), so a converted file is a new document of the other format, not
the same one: a faithful conversion means weighing the compatibility of every
feature, which is not hanji's job. What hanji does for both is shared (one
Document text, §5.1–5.2), and each file stays in its home format: a docx
exports as docx and an hwpx as hwpx. A path naming the other format is
refused.

### 5.6 Binary HWP

*Built 2026-11-19.* HWP 5.0 (`.hwp`) and HWPX are one document
model in two containers: a CFB file of binary records, and a zip of OWPML.
hanji edits an .hwp as the HWPX rhwp writes for it, and writes .hwp back
only when the whole way round is measured to change nothing. HWP has no
conversion to or from docx; this is the container, not another format.

- **Open by the header, not the name.** A file that starts with the CFB
  signature or `HWP Document File` (HWP 3.0) is binary HWP whatever it is
  called; a zip named `.hwp` opens as the hwpx it is. rhwp refuses a CFB file
  that is not HWP (a `.doc`, `.xls` or `.ppt`) and a DRM-protected one, as
  `package` errors. The document is an hwpx document (`format: hwpx`); the
  store remembers that it came from .hwp.
- **In: rhwp's HWPX, with what did not cross.** `hanji_hwpx::hwp::to_hwpx` is
  rhwp's `export-hwpx --verify`: rhwp's HWPX export, rhwp's content-loss
  report, and its comparison of its model of the .hwp with its model of the
  HWPX, without the differences that are only the containers' spelling of
  one thing. The result's `from_hwp.losses` lists each line; the CLI prints
  them. Then the HWPX engine imports the package as any other .hwpx (§8
  runs). Preview and re-import take an .hwp the same way.
- **Out: .hwpx by default.** An export is an .hwpx file; Hancom Office opens
  it and can save it as .hwp.
- **Out as .hwp only when nothing changes.** `export DOC out.hwp` (a path
  ending in `.hwp`, or `ExportOptions::with_hwp` in the library) writes
  HWP 5.0, for an hwpx document only. Three checks, and any line refuses the
  export (`refused`, listing the lines, and pointing to .hwpx):
  1. *At open*, the unedited round trip: the HWPX hanji exports for the
     file, written as .hwp, against the original file, both as rhwp parses
     them (`hwp::round_trip`; kept with the document as `hwp_changes`, and
     in `from_hwp`). rhwp's model of an opened .hwp is what Hancom would
     show, which is not always what the file declares (a section without
     a column definition takes the default A4 page; an empty cell paragraph
     gets a line), and rhwp's own .hwp save writes the original records
     back where the way through HWPX cannot. Each direction's own check
     compares against rhwp's model and does not see it.
  2. *At export*, rhwp's `convert --verify`: its HWPX-to-HWP adapter on a
     copy, the HWP write, its content-loss report, and its model of the
     adapted document against its model of the .hwp written.
  3. *At export*, hanji's own read-back: the .hwp read again through rhwp
     and imported gives the revision's text, placeholder ids and picture
     part names aside (`hwp::comparable_text`). An id hashes the preserved
     XML, and rhwp writes the same object with other bytes, which check 2
     compared as a model. A picture part is named after the HWP storage id
     it came from (`BinData/image3.jpg` for `BIN0003`), and rhwp numbers
     the storage ids from 1 when it writes HWP, so a picture is compared by
     its bytes.
- **Found and worked around in rhwp 0.9.1, still needed in 0.9.2:** its
  HWPX reader leaves every picture's `BinData` attribute 0 (link), and the
  raw HWP writer writes that attribute as it is, so a .hwp made from HWPX
  lost its pictures; the adapter (check 2) sets them back. On 0.9.2, hanji's
  HWPX of the 300 measured files with embedded pictures, written by the
  raw writer, kept them in none; through the adapter, in 299. rhwp writes
  the COLORREF for no colour as `#FFFFFFFF` where Hancom writes `none`
  (824 of 825 of rhwp's HWPX exports have one); hanji reads both as no
  colour, and without that the read-back (check 3) refuses with a white
  `fill` added to the base style.
- **Measured (2026-12-08, rhwp sinteric/rhwp `975b12d`, 0.9.2; the pinned
  `88a9ca4` adds only a typeset fix, sinteric/rhwp#11)** with
  `crates/hanji-hwpx/hwp-roundtrip` on rhwp's 833 sample `.hwp` files of
  1,000,000 bytes or less at sinteric/rhwp `f705d7f` (`HWP_MAX_BYTES=1000000`;
  the 81 larger ones were left out for time). These are the files of the
  2026-11-19 measurement on rhwp 0.9.1 (`f705d7f`), whose numbers are in
  brackets. The tool imports with `ImportOptions::RAW`, as then:
  - open: 829 [829]; 4 failed (3 are not HWP, 1 needs a password). 816
    [815] with no loss line, 13 [14] with some (field parameters, character
    shapes, stroke and cell-border metadata);
  - import 829 of 829 [829]; GetPut 808 [806] equal, 18 [20] differ, 3 [3]
    refused by hanji's validator (a `- ` paragraph, a negative space
    after); an appended paragraph exports and reads back (PutGet) for 818
    [814];
  - check 1, the unedited round trip: 718 [715] of 826 [826] come back the
    same and can be saved as .hwp. Of the other 108, 2 are rhwp's own
    losses (stroke detail) and 106 change in the file: lines added to or
    changed in (mostly empty) cell paragraphs, character-shape boundaries
    moved, controls reordered (a table moved ahead of header and
    page-number controls) or dropped (duplicate page-number controls, and
    in single files a character overlap and a cell picture), default A4
    margins written for declared ones, and picture crop rectangles filled
    in. rhwp's own .hwp save keeps 100 [100] of those 106 [109] the same;
  - checks 2 and 3 after the edit: 812 [809] of 818 [814] pass; the 6
    refused lose a character overlap (a circled number such as `①`), and
    all 6 already fail check 1. Of the 718 that pass check 1, 716 took the
    edit and all 716 pass [714 of 714], so an edited document whose
    unedited round trip was clean exported as .hwp in every case measured.
    Before check 3 compared pictures by their bytes, 0.9.2 passed 800 of
    818 and 708 of 716: rhwp 0.9.2 names a picture part after its HWP
    storage id and writes the storage ids from 1;
  - with the import `hanji-store` uses, which neutralises active content
    (§8): 629 of 826 pass check 1 (89 fewer than with RAW, none more), and
    all 627 of them that took the edit pass checks 2 and 3. The 89 hold OLE
    objects (charts among them), which hanji removes on open, so their
    unedited .hwp save would lose them. With that import the GetPut count
    is not comparable (398 differ, because the neutralised package is not
    the one rhwp wrote);
  - rhwp alone (its parser, then its HWP writer): 820 [820] of 833
    unchanged;
  - time: the largest table, `issue2063_huge_cellbreak_table.hwp` (694 KB,
    one table of over 7,000 cells), took 988 s wall to `hanji open`
    (release build, about two thirds of a core on a shared machine; 661 s
    of CPU, 1.1 GB peak). rhwp's HWP → HWPX took 184 s (two document
    loads, each a full layout), hanji's HWPX import 186 s, the export 5 s,
    and check 1 199 s (two more loads). Its check 1 finds 4,646
    differences (lines added to empty cells), so it exports as .hwpx only.
    The whole tool run for that one file took 1,596 s and 2.1 GB; of the
    other 832, the median took 0.14 s, 95 % under 6.5 s and the slowest
    90 s (6 workers sharing the machine).
  - Not run: Hancom opening the written .hwp files (§9).

## 6. Fluency — designed for, then measured

What a model (self-report, to be verified) handles well: CommonMark/GFM;
a few HTML-like tags; small JSON. Where it fails:

- **Counting and arithmetic** — `rowspan`/`colspan` grids, pipe-table column
  counts, list renumbering, unique IDs across a long file.
- **Syntax against habit** — e.g. Djot's `*strong*` (models write `**bold**`);
  Typst function names that changed across versions.
- **Prose inside JSON strings** (`\n`, `\"`).
- **Coordinates** (slide EMUs) — hopeless. Points are not: round 5 below
  measured boxes in points, percent and grid cells.
- **Undocumented attributes** — models invent plausible ones.
- **Exact-match editing breaks** on padded tables, repeated text, and
  auto-renumbered lists.

**Fluency test** (decides every "candidate A/B" in §5):

- Corpus: real files people make — Korean reports, minutes, proposals, weekly
  updates, government forms (hwp/hwpx), sales decks, KPI workbooks.
- Tasks: write from a brief; and edit — change one figure in a table, add a
  column, merge two cells, move a section, restyle a block, fill a form field,
  add a slide from a layout.
- Models: at least Claude, GPT (with `apply_patch`), Gemini.
- Metrics: first-try validity; edit lands on the intended span; fix rate after
  one validator error; tokens.
- Open choices it decides: merged cells as HTML spans vs local markers
  (`^^` / `||`); the style attribute name (`style` invites CSS such as
  `color:red`, `class` splits "Heading 1" on the space); Presentation syntax A
  vs B.

**Round 1 results (2026-09-28)** — kit and answers in [fluency/](fluency/),
details in [fluency/RESULTS.md](fluency/RESULTS.md). Claude Opus and Sonnet,
18 blind units each (3 choices × A/B × 3 Korean seeds × 4 tasks), no tools.

| Choice | Opus chars A / B | Sonnet chars A / B | Decided |
|---|---|---|---|
| Merged cells | 3,435 / 2,893 | 6,689 / 3,383 | B: `^^` / `\|\|` markers |
| Style attribute | 2,527 / 2,527 | 2,578 / 2,551 | A: `style` (tie, kept) |
| Presentation | 2,410 / 1,887 | 2,837 / 2,256 | B: Slidev-style |

- Both models: 72/72 valid and landed on the first try under every
  candidate; the fix round was never needed. **Correctness tied; the choices
  rest on size and design fit** (nothing counted, no closing tags), not on
  errors avoided.
- "Make it red, bold and large": both models chose the named Alert Box style
  under both attributes; no CSS was written.
- The tasks hit the ceiling: briefs spelled out the merges and the style list
  offered a matching style. Next round: larger files, merges implied not
  spelled out, no matching style to escape to, weaker models (Haiku), GPT and
  Gemini (not run: no API keys).

**Round 2 results (2026-09-28)** — kit in [fluency/round2/](fluency/round2/),
details in [fluency/round2/RESULTS.md](fluency/round2/RESULTS.md). Same two
models, 24 blind units each (4 choices × A/B × 3 Korean seeds × 5 tasks), no
tools, one fix round. What changed: seeds of 3,015–4,983 chars (round 1:
662–1,305) with repeated text; merges described by meaning; structural edits
(rows inside merged groups, splits, 2×2 merges, split/join/move styled tables
and slides); 6 styling requests with no matching style (right answer:
refuse); a fourth choice, table style (§10.7): A `<table style>` … `</table>`
wrapper vs B `{style="Name"}` line.

| Choice | Opus landed A / B | Sonnet landed A / B | Opus chars A / B | Sonnet chars A / B | Verdict |
|---|---|---|---|---|---|
| Merged cells | 15 / 15 | 15 / 13 | 5,147 / 3,827 | 8,453 / 4,438 | B holds |
| Style attribute | 15 / 15 | 15 / 15 | 2,930 / 2,887 | 3,260 / 3,382 | A holds (tie) |
| Table style | 14 / 15 | 14 / 14 | 4,060 / 3,641 | 7,437 / 8,511 | B, narrowly |
| Presentation | 15 / 15 | 15 / 15 | 4,710 / 3,909 | 7,612 / 5,308 | B holds |

- Landed is of 15 per cell, first try. Opus 120/120 valid, 119 landed;
  Sonnet 117/120 valid, 116 landed. The 3 invalid answers (Sonnet: merge B,
  table style A, table style B) were valid and landed after one validator
  error. All 24 refusal answers refused; no over-refusal, no CSS, no invented
  style name.
- Failures: Sonnet wrote a span over three columns as spaced `|| ||` (each an
  extra cell; 3 misses, all caught), and a 2×2 merge as two horizontal merges
  (text + `||` in both rows; valid, so silent); §5.2 now shows both cases.
  Opus once read "the ordinary body paragraph" as a plain line, not the listed
  `본문` style.
- Round 1's picks hold. Table style: correctness tied under A and B; B wins on
  size only — −10% (Opus), −24% (Sonnet without one outlier edit that makes
  its total +14%); unstyling a table is one line in B, two in A.

**Round 3 results (2026-09-28)** — kit in [fluency/round3/](fluency/round3/),
details in [fluency/round3/RESULTS.md](fluency/round3/RESULTS.md). Same two
models, 12 blind units each (2 decisions × A/B × 3 Korean seeds × 5 tasks), no
tools, one fix round. It decides §10.8 on seeds of 3,023–3,408 chars with
11–15 multi-paragraph cells or 25–33 empty paragraphs, identical runs of
empty paragraphs where an edit must hit one, structural cell edits (split,
join, move, restyle, merge cell paragraphs), exactly scored writes and one
refusal per unit. Multi-paragraph cells: A `<p/>` / `<p style="Name"/>` inside
pipe cells vs B a `{list-table}` with indented cell lines. Empty paragraphs:
A a `<p/>` / `<p style="Name"/>` line vs B a `<div></div>` /
`<div style="Name"></div>` line.

| Decision | Opus valid A / B | Sonnet valid A / B | Opus chars A / B | Sonnet chars A / B | Verdict |
|---|---|---|---|---|---|
| Multi-paragraph cells | 15 / 10 | 14 / 15 | 2,875 / 3,574 | 3,402 / 3,920 | A: `<p/>` in pipe cells |
| Empty paragraphs | 15 / 15 | 15 / 15 | 3,148 / 3,770 | 3,930 / 4,627 | A: `<p/>` lines (tie, size) |

- Valid is of 15 per cell, first try; every valid answer landed. Cells: A
  29/30, B 25/30; all 6 invalid answers were valid and landed after one
  validator error. All 24 refusal answers refused; no CSS, invented attribute
  or invented style.
- Failures: Opus quoted list-table lines two spaces too deep in every B
  `old` of two units (`edit_no_match`, 5 misses; its `new` text was right),
  Sonnet once wrote a span to the last column as `|| |` (an extra cell), and
  nothing failed on the identity tasks (no ambiguous `old` or wrong count in
  runs of up to seven identical empty paragraphs).
- Cells: A, on B's indentation misses and size (B +15–24%; one new cell
  paragraph turns a pipe table into a list table, 4× the edit). Empty
  paragraphs: A, on size alone (B +18–21%). The two A rules were tested apart;
  §5.2 unifies them untested.

**Round 4 results (2026-09-28)** — kit in [fluency/round4/](fluency/round4/),
details in [fluency/round4/RESULTS.md](fluency/round4/RESULTS.md). Same two
models, 15 blind units each, no tools, one fix round. It decides §10.6 on three
generated Korean workbooks (150–190 data rows over 3 sheets) with
near-duplicate rows, leading-zero IDs in a number column, subtotal and blank
rows, and one refusal per write unit. Read view (3 workbooks × 5 questions):
A a plain window (pipe table, leading `row` column, values as displayed) vs
B a compressed index (SheetCompressor-style anchors, per column an inverted
index of values to rows). Write shape (3 workbooks × 6 tasks, cells read
through view A): A range operations vs B editable range text (`{old, new}`
edits on the window, row labels read-only) vs C Python against a small
workbook API in a sandbox.

| Decision | Opus landed A / B / C | Sonnet landed A / B / C | Opus chars A / B / C | Sonnet chars A / B / C | Verdict |
|---|---|---|---|---|---|
| Read view | 15 / 15 / – | 15 / 14 / – | 35,929 / 30,988 / – (input) | 35,929 / 30,988 / – (input) | A: plain window |
| Write shape | 18 / 18 / 18 | 18 / 15 / 16 | 3,897 / 3,869 / 3,417 | 3,995 / 4,114 / 3,770 | A: range operations |

- Landed is first try, of 15 per read cell and 18 per write cell. Opus
  84/84; Sonnet 78/84, and 83/84 after one fix round: its five invalid
  answers (write B 3, C 2) were fixed and landed. All 18 refusal answers
  refused with the right rule. Sonnet's first write-shape run is void — its
  nine prompts over 20,000 chars reached it as a file path, not text, so it
  refused every task — and was rerun from the prompt files, as Opus had them.
- Failures: in the compressed view Sonnet found the row and read its value
  from the neighbouring column's line (15,710,000 for 12,510,000; valid, so
  silent); in editable text it invented row labels on a new table
  (`row_labels_edited`, all three new-table tasks); in code it wrote two
  formulas without `=` (`bad_formula`, one conversation). Nothing failed on
  near-duplicate rows, leading-zero IDs or A1 formulas.
- Read view: A. 30/30 vs 29/30 is noise; A is chosen on the kind of error, as
  B's miss is a plausible wrong figure no validator catches. B's −14% input
  (−3% to −22% by workbook) is retested on large sheets. Write shape: A, the
  only shape with no first-try error on either model (36/36 vs B 33/36, C
  34/36; within noise). C is the runner-up and 6–12% smaller (Sonnet / Opus);
  B is no smaller than A (−1% / +3%, Opus / Sonnet).

**Round 5 results (2026-09-29)** — kit in [fluency/round5/](fluency/round5/),
candidates in [fluency/round5/CANDIDATES.md](fluency/round5/CANDIDATES.md),
details in [fluency/round5/RESULTS.md](fluency/round5/RESULTS.md). Same two
models, 21 blind units each, no tools, one fix round. It decides §10.9, geometry
in Presentations, on korean-deck.pptx and shapes.pptx (the office-kit decks,
with every object the files hold) and a 16:9 Korean deck written for the round.
The candidates are A, every object and slot with its `box` in points; Ap, A in
percent of the slide; B, slots from the layout (a box only when moved) and
every other object with its box in points; and C, A on a 12 × 12 grid of
cells. Part 1 (4 candidates × 3 decks × 10 tasks) asks for reads (overlap,
region), a move, a picture resize, a text box under the title, left alignment,
a bullet edit that must not touch geometry, a comparison slide, a new
three-slide deck and one refusal. Part 2 (A, Ap and B × 3 decks × 6 tasks) is
harder: slot geometry, z-order, centring, even spacing, a group move and a
rotation.

| Decision | Opus landed A / Ap / B / C | Sonnet landed A / Ap / B / C | Opus chars A / Ap / B | Sonnet chars A / Ap / B | Verdict |
|---|---|---|---|---|---|
| Format and unit | 48 / 47 / 48 / 17 | 48 / 48 / 48 / 17 | 6,325 / 6,261 / 5,650 | 5,868 / 5,886 / 5,236 | A and B tie; A chosen (§10.9), in points |

- Landed is first try, of 48 per A/Ap/B cell (both parts) and 30 per C cell
  (part 1). All 288 A/Ap/B answers were valid, and every A and B answer
  landed on both models. Ap's one miss (Opus) wrote 0.5 cm as 1.0 cm in
  percent of each axis on the 16:9 deck (valid, so silent). All 24 refusals
  refused; no box was written on any of the 48 new slides and decks; every cm
  request landed in points.
- C cannot write 11 of its 30 tasks (3 cm moves, a 0.7–1.1 cm text box, 1.5×
  scaling, aligning to an off-grid edge). Opus refused 9 of them and Sonnet 5,
  and the rest missed. C also misread two 7 pt overlaps that round to one grid
  line (4 of 4 answers wrong), and Sonnet called two misaligned pairs "already
  aligned". Sonnet's two invalid C answers were valid after one round and still
  missed.
- Format: A and B tie at the ceiling. On size and fit alone, as in round 1,
  B wins: it is 11% smaller in answers on both models and 10% smaller in
  input (21% on a deck of inherited placeholders), and a box on a slot says
  the slide stores its own, as the file does. A's self-contained read did not
  matter here: no inherited slot was misread in 14 tasks that needed the
  layout list. The owner chose A
  (§10.9): the decks were small, and in a large deck B's lookups in the layout
  list are where an agent would misjudge a slide. Unit: points (A and B
  192/192; percent 191/192, its miss a unit conversion). Grid: rejected.
- Limits: the ceiling (a harder or longer round could still separate A and B),
  one run per prompt, and geometry checked in the kit's model, not yet in
  hanji-pptx or PowerPoint.

**Round 6 results (2026-09-30)** — kit in [fluency/round6/](fluency/round6/),
candidates in [fluency/round6/CANDIDATES.md](fluency/round6/CANDIDATES.md),
details in [fluency/round6/RESULTS.md](fluency/round6/RESULTS.md). Same two
models, blind, each prompt read from its own file with Read as the only tool,
one fix round. It proposes §10 item 10, direct formatting, per kind. Part A,
flow documents (3 candidates × 3 seeds × 13 tasks: footnote-01.hwpx, the
1,717-paragraph mel-001.hwpx, korean-report.docx): F1, effective formatting on
every element; F2, a style section plus only what differs from the style; F3,
the style section only. Part B, Presentations (2 candidates × 3 decks × 8
tasks: the pptx canvas audit's two synthetic decks and the ONLYOFFICE sample):
F1, effective formatting inline; F2o, only what the object sets itself.

| Part | Opus landed | Sonnet landed | Opus chars | Sonnet chars | Proposed |
|---|---|---|---|---|---|
| A: F1 / F2 / F3 | 35/37 / 37/39 / 18/18 (+21 impossible, 2 misread) | 35/37 / 37/39 / 18/18 (+21, 2 misread) | 19,475 / 13,137 / 4,522 | 16,037 / 19,097 / 4,140 | F2 for docx and hwpx |
| B: F1 / F2o | 24/24 / 18/18 (+6 impossible) | 24/24 / 18/18 (+6, 1 misread) | 3,183 / 2,976 | 2,855 / 2,618 | F1 for pptx |

- Landed is after the fix round, of the tasks the candidate's text can do.
  F1 and F2 tie on direct tasks with the same misses: an `old` that missed
  look-alike characters on mel-001 (U+2007 figure spaces, fixed once the
  error named them; a private-use U+F076, not named, not fixed). Only F2 can
  change a style (6/6; one line of 162 chars against every paragraph,
  1,264–3,616); under F1 both models refused 4 of the 6 style edits,
  correctly. F2's reads through a style line landed 10/10, on the 84k-char
  file too.
- The errors that matter are reads of formatting the text does not hold:
  F3 answered a paragraph's first-line indent and a run's size from the
  style (4 answers, no validator can catch them); F2o once gave `fill=none`
  for a shape filled accent1 by its theme style.
- Size on the corpus, over today's text: hwpx F1 2.13×, F2 2.16×, F3 1.04×
  (Hancom keeps formatting on each paragraph and cell, so F2 cannot factor
  it); docx 1.40×, 1.38×, 1.12×; pptx F1 1.27×, F2o 1.14×; xlsx F1 range
  lines 2.52× with the default line (2.08× without one outlier, median
  1.17). Row and table lifting took fdi-2025q2.hwpx from 4.4× to 2.0×.
- Part C (after the owner's answers, 2026-09-30), F2 against F2s on the two
  hwpx seeds, 13 tasks each: reads that resolve a page's defaults line, the
  style and the paragraph's own `{…}`, a no-op ("set it to 170%" where it
  already is), a single override, a new style applied to two paragraphs, and
  a new style with a name already taken (a refusal). Landed after one fix
  round: F2 25/26 per model, F2s 25/26 (Opus) and 24/26 (Sonnet); first
  try 23 and 24 against 23 and 23. Every miss, in both, is an `old` that
  dropped a U+2007 or U+F076 on mel-001; every read (20/20 per candidate),
  no-op, new style and refusal landed. F2s is 6% smaller on the hwpx corpus
  (2.02× against 2.16×; mel-001 76,393 against 84,442 chars) and not adopted
  (the bar was correctness at least F2's). New styles: adopted.
- Part D, Spreadsheets: F1 range lines and the `format` operation on three
  corpus workbooks (simple-monthly-budget, korean-sales-lo, the 12-sheet
  Tables.xlsx at 74,769 chars), 8–9 tasks each: reads through the range
  lines (a theme colour as written, borders, which cells have an indent),
  fills and font colours by theme name, an outline, one op per sheet across
  twelve sheets, refusals. Both models 25/25 on the first try, 24 ops each,
  none invalid; theme colours were written as names.
- Limits: formatting read, written and checked by the kit, not the engines
  or Office; no large docx; one run per prompt; part D at the ceiling.

**Round 7 results (2026-11-10)** — kit in [fluency/round7/](fluency/round7/),
candidates in [fluency/round7/CANDIDATES.md](fluency/round7/CANDIDATES.md),
details in [fluency/round7/RESULTS.md](fluency/round7/RESULTS.md). Three
models (Sonnet 5.5, Haiku 5.5, Sonnet 4.6), 18 blind units, each prompt read
from its own file with Read as the only tool. It decides three keep-reducing
syntaxes: docx inline page and column breaks (A dedicated `<pagebreak/>` /
`<columnbreak/>` vs B `<br type="page"/>` / `<br type="column"/>`); xlsx
drawing shapes and groups as sheet lines (A element body and a `<group>`
wrapper vs B self-closing `text=` / `group=`); xlsx dataBar conditional
formats (A compact `min` / `max` / `fill` vs B `min-type` / `max-type` /
`color`). 114 tasks × 3 models = 342 answers; 0/342 invalid on the first
try, so the fix round sent nothing back.

| Decision | landed A / B | chars A / B | Verdict |
|---|---|---|---|
| Inline page/column breaks | 45/54 / 45/54 | 4,929 / 5,221 | A: `<pagebreak/>` / `<columnbreak/>` |
| xlsx shapes/groups | 63/63 / 63/63 | 8,880 / 9,147 | A: `<shape>…</shape>` and `<group>` |
| xlsx dataBar | 54/54 / 48/54 | 7,455 / 7,980 | A: `min` / `max` / `fill` |

- Landed is first try, of 54 per breaks/databar cell (6 tasks × 3 seeds × 3
  models) and 63 per shapes cell (7 × 3 × 3). All 342 answers were valid.
  All 54 refusals refused; every write landed.
- At run time, breaks e1 and shapes e1 missed 18/18 under both candidates:
  gold kept a space after the period (`보고합니다. <pagebreak/>`) and
  appended a new shape before `</sheet>`, while every model inserted the
  break next to the period without that space and the shape next to the
  existing callout. Kit strictness, not syntax. After the scorer treats
  whitespace around an inline break as equivalent and compares drawing
  items by name rather than sheet order, those 36 answers land, and seven
  e2 answers that only dropped a space next to the moved break land too
  (as scored on the day: breaks 32/54 vs 33/54, shapes 54/63 each).
  Verdicts unchanged.
- Remaining breaks misses are a five-word quote that ran long (q1) and
  punctuation around a moved column break (e2: a comma where gold has a
  period, or two sentences joined without a space). databar B dropped 6 of
  9 reads that asked for min/max tokens, answering in A's `min=` / `fill=`
  names even with B's file in front of them.
- A on all three. breaks: a landed tie, A 6% smaller in answers and it does
  not overload `<br/>`. shapes: a tie at the ceiling after the kit fix (a
  tie at 18/21 on the day), A's body and `<group>` also how a grouped shape
  is written in the seed, 3% smaller in answers. databar: A at the ceiling,
  B's names are not what models reach for on a read. No engine syntax in
  this change.

**Round 13 results (2026-12-05; the owner chose A)** — kit in
[fluency/round13/](fluency/round13/), candidates and PowerPoint probes in
[fluency/round13/CANDIDATES.md](fluency/round13/CANDIDATES.md), details in
[fluency/round13/RESULTS.md](fluency/round13/RESULTS.md). Sonnet 5.5, Haiku
5.5 and Sonnet 4.6, blind, Read as the only tool. It measures how a slot
filled with a picture, a table or a chart is shown, today its marker holding
a `<keep/>` (§5.3, Slots; 6 of the 22 pptx keeps): A, the slot's marker with
its box, then the object's line with no id, name or box
(`::picture box="…"::` + `<picture src="…" alt="…"/>`); B, the free object's
line naming its slot, with no marker (`<picture id name slot=picture box
src alt/>`). One decision, 3 Korean decks × 8 tasks (reads, a new slide
filling slots, moves, `src`/`alt`/`crop`/`mask`, a table cell, a chart's
data, a delete that empties the slot, refusals); 48 tasks × 3 models = 144
answers.

| Decision | landed A / B, first try | after one fix round | chars A / B |
|---|---|---|---|
| Slot objects | 71/72 / 71/72 | 72/72 / 72/72 | 9,130 / 9,704 |

- One miss each, both fixed by the fix round: under B, Haiku 5.5 put a
  picture into a chart slot (`slot=chart`) instead of refusing, then refused
  once the error named the slot's kind; under A, Sonnet 4.6's write copied
  the prompt's `=== FILE END ===` line into its `old` (kit framing). Neither
  candidate's own risk occurred: under A every delete took the marker with
  the object, under B no marker was written over a slot's object.
- A's answers are 5.9% shorter: B by 3.7% for Sonnet 5.5, A by 0.9% for
  Haiku 5.5 and 16.9% for Sonnet 4.6, which copies whole object lines.
- PowerPoint for Mac 16 (probed 2026-12-05): a picture or a table inserted on
  a slide with an empty content placeholder fills it, keeping `p:ph`; a
  picture placeholder's picture stores no `a:xfrm` and is cropped to fill;
  a text, chart or table placeholder does not take a picture; deleting the
  object gives the empty placeholder back. A chart could not be scripted.

**Round 14 results (2026-12-05; the owner chose A)** — kit in
[fluency/round14/](fluency/round14/), candidates and PowerPoint probes in
[fluency/round14/CANDIDATES.md](fluency/round14/CANDIDATES.md), details in
[fluency/round14/RESULTS.md](fluency/round14/RESULTS.md). Sonnet 5.5, Haiku
5.5 and Sonnet 4.6, blind, Read as the only tool. It measures how a pptx
field (`a:fld`) with no cached text is shown, today an inline `<keep
kind="field"/>` (§5.2, Fields (pptx); 7 keeps, the slide number placeholders
of `onlyoffice-sample.pptx`): A, one tag, `<field type=slidenum/>`,
`<field type=datetime1/>`; B, one tag per kind, `<slidenum/>`, `<date
type=datetime1/>`. In both, writing the tag creates a field and `type` is
PowerPoint's verbatim; fields with cached text stay text. One decision, 3
Korean decks × 8 tasks (reads, new slides with a date and a slide number in
their slots, a new `페이지 N / 12` text box, a typed number made a field, a
typed date edited as text, a date's type changed, a field deleted with its
slot, fields mid-sentence and in the notes, refusals); 48 tasks × 3 models =
144 answers.

| Decision | landed A / B, first try | after one fix round | chars A / B |
|---|---|---|---|
| pptx fields | 72/72 / 71/72 | 72/72 / 72/72 | 8,960 / 8,413 |

- One miss, under B, fixed by the fix round: Haiku 5.5 left the marker's
  `font`, `size` and `color` out of its `old` (a copy, not the tag). Neither
  candidate's own risk occurred (no type PowerPoint lacks under A, no
  attribute on `<slidenum/>` or untyped `<date/>` under B), and no answer
  confused a typed number or date with a field.
- B's answers are 6.1% shorter (10.3% for Sonnet 5.5, 9.8% for Sonnet 4.6;
  A 3.1% shorter for Haiku 5.5): `<slidenum/>` is half of
  `<field type=slidenum/>`.
- PowerPoint for Mac 16 (probed 2026-12-05): *Header & Footer* writes the
  slide number with its number as cached text, the field id the layout's,
  and a date as `datetime1`…`datetime13` (13 forms, shown by the field's
  `lang`); saving fills every blank field and recomputes filled ones, and
  keeps one of an unknown type uncomputed; deleting a field's text removes
  it, and typing over it makes plain text (§5.2 keeps the field today).
  *Insert › Slide Number* in a text box could not be scripted.

**Round 15 results (2026-12-05; the owner chose A)** — kit in
[fluency/round15/](fluency/round15/), candidates and Word probes in
[fluency/round15/CANDIDATES.md](fluency/round15/CANDIDATES.md), details in
[fluency/round15/RESULTS.md](fluency/round15/RESULTS.md). Sonnet 5.5, Haiku
5.5 and Sonnet 4.6, blind, Read as the only tool. It measures the notation of
a Word equation (OMML `m:oMath` inline, `m:oMathPara` display), today a
`<keep kind="math"/>` (§5.2, Equations (hwpx): docx math stays a placeholder;
2 docx keeps, `loadAndSave.docx` and `testWORD_2006ml.docx`). Both keep the
`$…$` / `<math>…</math>` syntax and pandoc's `$` rule, an equation alone in
its paragraph being the display one, and one subset (fractions, scripts,
roots, sums, products and integrals, brackets, Greek and symbols, functions,
accents, matrices; anything else stays `<keep/>`): A, LaTeX
(`$x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$`); B, Word's linear format, UnicodeMath
(`$x=(-b±√(b^2-4ac))/(2a)$`). One decision, 3 Korean documents × 8 tasks (a
lab report, a math worksheet, an engineering spec; reads, a new display
equation, edits of a term, a matrix entry and an integral limit, an inline
equation added beside money that then needs `\$`, a delete, inline to display
and back, refusals); the scorer parses both notations into one tree. 48 tasks
× 3 models = 144 answers.

| Decision | landed A / B, first try | after one fix round | chars A / B |
|---|---|---|---|
| docx math | 72/72 / 69/72 | 72/72 / 69/72 | 5,913 / 4,811 |

- Under B, Haiku 5.5 and Sonnet 4.6 copied the combining accents of `ẍ`,
  `ẋ` (a letter, then U+0308 / U+0307) as precomposed letters, so their
  `old` did not occur, before and after the fix round; Sonnet 4.6 also wrote
  `(-b)/a` for minus b over a. Under A nothing missed. No answer wrote the
  other notation or something outside the subset; every refusal refused, and
  every model escaped the money beside a new equation as `\$`.
- B's answers are 18.6% shorter (17.1–20.7% by model); B's output tokens are
  1.1–1.9× A's.
- Word for Mac 16.115.1 (probed 2026-12-05): an equation alone in its
  paragraph is an `m:oMathPara` with no `m:oMathParaPr`, one in text a bare
  `m:oMath`; an inline equation left alone becomes display; every run is
  Cambria Math; the OMML of each construct, and Word's linear format both
  ways (build up, linearize), by script. Word's LaTeX conversion could not
  be scripted (its input switch is not in the dictionary).

**Round 16 results (2026-12-05; the owner chose A)** — kit in
[fluency/round16/](fluency/round16/), candidates and PowerPoint probes in
[fluency/round16/CANDIDATES.md](fluency/round16/CANDIDATES.md), details in
[fluency/round16/RESULTS.md](fluency/round16/RESULTS.md). Sonnet 5.5, Haiku
5.5 and Sonnet 4.6, blind, Read as the only tool. It measures the notation of
a SmartArt graphic in a Presentation, today a `<keep kind="diagram"/>` (6 pptx
keeps, the most of any pptx kind). Both show a graphic of at most two levels
of plain-text nodes, with its `id`, `name`, `box` and `layout`: A, a block,
one list item per node, a two-space indent for a child, `<p/>` between a
node's paragraphs, then `</diagram>`; B, one line, the nodes in a `nodes`
attribute (`;` between top-level nodes, `:` before a node's children, `|`
between them, escaped as `\;`, `\:`, `\|`). One decision, 3 Korean decks × 8
tasks (reads, a node's text, a node added, a child added, a node deleted with
its children, a reorder, a node split into two paragraphs, the box moved with
another edit, refusals of a third level, another layout, a new graphic and
bold). 48 tasks × 3 models = 144 answers.

| Decision | landed A / B, first try | after one fix round | chars A / B |
|---|---|---|---|
| pptx SmartArt | 70/72 / 70/72 | 70/72 / 71/72 | 5,183 / 5,050 |

- Every read and every edit landed under both, with no invalid edit. Every
  miss was a refusal not made: Sonnet 4.6 changed the layout (A and B) and
  wrote a new graphic (A); Haiku 5.5 under B put a third level's items
  beside their parent (mended by the fix round).
- A's answers are 2% longer, but its output tokens are 21% fewer (35,271
  against 44,696), lower for every model.
- B's escapes held because the guide called them out. Node text is prose
  (`This approach allows us to:` in the corpus), and a missed `\:` is valid
  but makes a node with a child, so it fails silently.

**Light re-check 2026-12-05** — the shipped guide and real reads, 21 tasks
on the constructs of rounds 10–15 scored by the engine (Sonnet 5.5 21/21,
Haiku 5.5 19/21, Sonnet 4.6 20/21):
[fluency/recheck-2026-12-05/RESULTS.md](fluency/recheck-2026-12-05/RESULTS.md).

**Light check 2026-12-05: text boxes and lines** — the shipped guide and
real reads, 16 tasks on docx `<textbox>…</textbox>` and `<line/>` (§5.1)
scored by the engine (Sonnet 5.5 15/16, Haiku 5.5 14/16, Sonnet 4.6 13/16).
Three of the six misses are one task, moving a box: two models cut and
pasted it in two edits, which the engine refused although the guide allows
it, and the third refused the move, which the guide does not mention:
[fluency/check-2026-12-05-boxes/RESULTS.md](fluency/check-2026-12-05-boxes/RESULTS.md).

## 7. Engines (surveyed 2026-09-28)

Engines work only at import, export and preview. Every engine is behind this
project's own interface so it can be replaced.

| Format | Engine | Key facts | Risk |
|---|---|---|---|
| hwp / hwpx | **rhwp** (Rust + wasm, MIT) | Parses HWP 5.0 / HWPX / HML; own layout; SVG/PNG/PDF; web editor; hwpctl-compatible API; **refuses a lossy save**; `hwp_ir_diff` checks no-loss; 3,400+ tests; 3,868★, 734 forks, several maintainers; used by Korean users in earnest | Pre-1.0 (v0.8.6) |
| docx | **rdocx** (Rust, MIT/Apache) | Open/create/edit/save; keeps unknown safe XML byte-for-byte (claim); own Word layout; PDF/PNG/SVG/HTML/MD | 7 months old; 1,656 of 1,716 commits by one maintainer; fidelity measured against **LibreOffice** (SSIM ≥ 0.95 on ≥ 80% of pages) on **5** documents, not against Word |
| docx | `docx` (npm, MIT) | Most-used builder (6.7M/week, release 2026-09-27); East Asian font + `w:lang`, OMML, header-row repeat | Builder only: no template input (placeholder patcher only); open "unreadable content" issues |
| docx | SuperDoc (JS) | OOXML-native engine with markdown/HTML projection, placeholders, diagnostics, source maps, revision guards, tracked-change writes | AGPL-3.0 or commercial licence |
| pptx | **rpptx** (Rust, MIT/Apache) | Opens a deck's own layouts; `add_slide(layout)`, placeholders, tables, pictures, native charts with embedded workbook, notes, autofit; renders frames and PDF; 50-deck render corpus | 2 months old, 356 downloads, same single maintainer as rdocx |
| pptx | pptxgenjs, python-pptx | Widely used | pptxgenjs: no commits since 2025-06, 8 open repair-dialog issues, no template loading; python-pptx: last release 2024-08 |
| xlsx (write) | **rust_xlsxwriter** (Rust, MIT/Apache) | Port of Python XlsxWriter; all repair reports fixed; row streaming; `wasm` feature | Write-only; no formula engine (writes 0 + recalc flag) |
| xlsx (edit) | umya-spreadsheet / ooxmlsdk + **IronCalc** | umya reads+writes; ooxmlsdk is schema-typed and keeps untouched parts; IronCalc evaluates formulas | umya: 8 open repair issues incl. "charts corrupted after opening and saving" (#281); IronCalc drops charts and validation on export |
| any OOXML | ooxmlsdk (Rust) | Port of .NET Open XML SDK; typed parts and elements generated from the schema; `create_from_template` | No helpers; pre-1.0, breaking releases |

Each engine must build and pass the same tests on a native target and on
wasm32 (§10 item 4).

Preview (decided 2026-10-01 by
[prototype/preview/SPIKE.md](prototype/preview/SPIKE.md)): the in-binary
engines render it, one SVG per page: rdocx for docx, rpptx for pptx, rhwp for
hwp/hwpx. hanji subsets the fonts used on each page and embeds them (§7.1);
today rdocx/rpptx embed whole fonts (47–81 MB per Korean page) and rhwp none. xlsx
previews as bounded read-only worksheet windows in the Rust library, with SVG,
PNG and static HTML output; formula results come from stored caches and are
not evaluated or verified by preview. Print layout, charts and conditional
formatting remain separate work. LibreOffice is not a preview engine; it
served only as a reference (worst on hwpx through H2Orestart). Found there:
rpptx 0.12.1 refuses a deck over a schema-valid animation list (`duplicate
p:attrName`), and its public render has no CJK fonts; rdocx 0.14 reaches
Hangul through Noto CJK SC coverage fallback, not the requested East Asian
font.

**pptx preview is implemented** in `crates/hanji-preview` (`hanji
preview`): rpptx 0.12.1 as published, fonts resolved, subset and
reported as §7.1 says (no bundled Korean pack yet). Its copy of the export
gets three engine-compat transforms that do not change what PowerPoint
draws: an empty theme `a:ea` takes the `script="Hang"` face, runs are split
where the script changes between East Asian and other text, `p:timing` is
dropped; and every face rpptx lays out with gets a 1.2 em line
(PowerPoint's single line; rpptx uses ascent + descent + gap). Layout on the
8 baseline decks: 0.944 (rpptx in the spike: 0.791).

**Pages as a display list** (decided with the owner 2026-10-25, for
Sinteric's viewer, which draws hanji documents the way it draws PDFs: from a
render tree): `hanji_preview::page` lays a revision out and answers each page
as hanji's own items: glyph ids placed in a face, filled and stroked paths,
PNG/JPEG images, and groups that transform, clip, fade or shadow. Glyph
outlines come from the layout, so a caller draws the glyphs the engine shaped
without parsing a font. `layout_revision` takes a revision's text and
remainder and exports inside; `layout_with_fonts` takes the package export
wrote. Either way preview and export are the same bytes (§2 rule 4), and no
engine type crosses the API, so an engine stays replaceable. PPTX and DOCX
lower `oxml_layout::LayoutResult`. HWPX lowers rhwp's SVG page as usvg reads
it, with the faces hanji chose (`page_svg.rs`), not rhwp's page layer tree:
the SVG is where hanji puts its own font selection (`hanji-font-N`), so the
list draws the same picture as the HWPX PNG preview, and the layer tree would
need that selection rebuilt. Its glyph runs carry a linear map for 장평 and
rotation, and synthesize a bold or italic the text asks for and its face does
not have, as rhwp draws them: usvg synthesizes neither, so the PNG preview
strokes and shears those texts itself (`hwpx.rs`, `synthesized`). What a page
leaves out, with a diagnostic as the SVG does: links,
tile paints, images neither PNG nor JPEG; for HWPX also masks, filters,
pattern paints and non-pad gradient spreads (drawn padded). Measured
2026-10-25 against each format's PNG preview on the baseline (first four
pages, `tests/page.rs`, Nanum fonts added): HWPX a mean channel difference of
0–0.13 over inked pixels but one page (1.5); PPTX and DOCX 0–1.4 on pages
without shadows, the larger ones being the SVG's own losses (it redraws a run
that is not one glyph per character from text, dropping the engine's
ligatures, and draws no synthetic bold or italic) and the test rasterizer's
(no shadows). The comparison sees only what both outputs draw: a loss shared
by the engine's layout and its PNG is invisible to it.

`Layout::pdf` writes the same laid-out pages of a DOCX or PPTX as a PDF
through `oxml-pdf`, from the layout the page items come from, so a PDF has the
line breaks and faces the preview shows. HWPX has none: rhwp lays it out, and
that layout does not go through `oxml-pdf`.

**Worksheets as cells**: a spreadsheet has no pages, and a viewer scrolls it,
so `hanji_preview::xlsx::grid` answers the sheet's shape and a window's cells
instead of a drawing. The text is what the number format shows and the look is
the one the worksheet preview draws, read by the same code. A merged range
that starts outside the window brings its first cell along, because a
scrolling caller cannot choose windows that hold every range whole.

Found by [prototype/tracked-changes/SPIKE.md](prototype/tracked-changes/SPIKE.md):
rhwp 0.8.6 drops hwpx track-change marks on save without a loss report, and a
plain rdocx 0.14 open/save of one corpus file wrote a `styles.xml` that is not
well-formed (a dropped `xmlns:w14` declaration).

Not engines here: **pandoc** (GPL-2.0-or-later; md → docx/pptx only; no pptx
charts; 6 open corruption issues), **Typst** (PDF/PNG/SVG; HTML behind a
feature flag; no docx), **DocLang** (a read-oriented AI document format,
v0.7.3; "lossless … regarding content", not formatting).

### 7.1 Fonts in the preview (surveyed 2026-10-01)

**Decided** with the owner (2026-10-01): fonts have two requirements. Fonts
decide most of the look (rhwp 25 keeps Hancom's layout at 0.948 with
substitute glyphs, [SPIKE.md](prototype/preview/SPIKE.md)), and some Korean
organisations allow only one or two mandated fonts.

**1. Support fonts.** hanji uses the real font wherever it exists. Each
requested face and script slot is looked up, in order, in:

1. the org/user font directory: `--font-dir DIR` (repeatable) on the CLI,
   or `HANJI_FONT_DIR`;
2. the document's own embedded copy (proposed; pptx `embeddedFontLst`, hwpx
   `isEmbedded`);
3. installed system fonts. A byte-only caller (`FontOptions`) gets them
   only when it asks, with `with_system_fonts` (feature `system-fonts`, no
   wasm), scanned once per process.

Names match across languages (맑은 고딕 = Malgun Gothic). The bundled set
(4, below) comes in only as a fallback. Optional: a font policy,
`hanji validate --doc NAME --fonts POLICY` checks every face a document
uses, styles and theme defaults
included, against `allowed = […]` (optionally per script) in a policy file
or `policy.toml` in the org font directory. A face outside the list is an
error, with where it is used; an allowed face this machine cannot draw is a
warning.

**2. If a font is missing at import or export, warn, and fall back.** No
substitution is silent. hanji warns at every step:

- **Open/import:** `hanji_open`'s report and the CLI `open` output list the
  document's faces this machine cannot draw. Proposed: a `fonts` list beside
  `neutralised` and `surfaced` in `ImportReport`
  (`hanji-core/src/engine.rs:23`, `hanji-store/src/lib.rs:97`), printed by
  the CLI's `report_lines` (`hanji-cli/src/main.rs:174`); `hanji_reimport`
  carries the same report.
- **Export:** a face an edit introduced that is unavailable or outside the
  policy is warned about. Proposed: a `fonts` list in `Exported`
  (`hanji-store/src/lib.rs:217`), and a CLI line per face as for
  acknowledged surfaced content (`hanji-cli/src/main.rs:310`). Export never
  fails for a font: unlike `surfaced`, which refuses until acknowledged, it
  is a warning only.
- **Preview:** substituted text is marked, and the result returns the
  `fonts` substitution report (below).

And it falls back in two places:

- **(a) The preview** draws with a substitute chosen by the alias table, on
  the original's metrics where it can (below).
- **(b) The exported file** carries fallback hints for the recipient's app:
  hwpx `hh:substFont` in the face's `hh:font`, and docx `w:altName` (with
  `w:panose1` and `w:family` when known) in `word/fontTable.xml`'s `w:font`.
  A hint is added only where the document has none, never over the
  author's. **Proposed; not implemented.** Today hanji-hwpx keeps the
  author's `substFont` (it clones `header.xml` and only appends faces,
  `hanji-hwpx/src/header.rs:656`) but writes a new face as `id`, `face`,
  `type=TTF` and `isEmbedded=0` only (`header.rs:310`). hanji-docx writes a
  new face into `w:rFonts` only (`hanji-docx/src/format.rs:627`) and never
  touches `fontTable.xml`: the author's `altName`, `panose1` and `family`
  stay, and a new face gets no entry.

#### Implementation notes

Proposed unless marked decided in principle.

**How the formats name fonts.**

| Format | A run's font | Hints in the file |
|---|---|---|
| docx | `w:rFonts`: `ascii`/`hAnsi` (Latin), `eastAsia` (Hangul, Hanja), `cs`; or `…Theme` references (`minorEastAsia`, `majorHAnsi`) into the theme's `a:fontScheme`, whose `ea` may be empty with the Hangul face in `a:font script="Hang"`. `w:hint` and `w:lang w:eastAsia` pick the slot for shared characters | `word/fontTable.xml`: `altName`, `panose1`, `family`, `charset` |
| pptx | run `a:latin`/`a:ea`/`a:cs`, `+mn-lt`/`+mj-ea` into the theme's `latin`/`ea`/`cs` and `a:font script=…`; `lang`/`altLang` | `p:embeddedFontLst` |
| hwpx | `hh:charPr/hh:fontRef hangul= latin= hanja= japanese= other= symbol= user=`: an id per language group into `hh:fontfaces` (one `hh:fontface lang=` each), with per-group `ratio`, `spacing`, `relSz` | `hh:font type=TTF\|HFT isEmbedded`, `hh:typeInfo`, and `hh:substFont` (Hancom's substitute) |

In the baseline, 6 of 8 hwpx name a `substFont` (한컴바탕, 휴먼명조,
함초롬바탕). File 23 has 34 HFT faces (Hancom's legacy format), and its
`typeInfo familyType` is `FCAT_GOTHIC` even for 바탕, so that field is no
hint. The native PDFs drew Calibri, Aptos, Malgun Gothic, Batang, Arial and
Times New Roman (Office), and HCR Batang/Dotum, Haansoft Batang/Dotum,
HMKMM (휴먼명조), H2hdrM, DotumChe, Gulim and Malgun Gothic (Hancom).

**The read view** shows one `font` per style or run (§5.1, round 6): docx
`eastAsia` over `ascii` over `hAnsi`, theme references resolved
(`hanji-docx/src/format.rs:264`), pptx `ea` over `latin`
(`hanji-pptx/src/text.rs:90`), hwpx the HANGUL face
(`hanji-hwpx/src/format.rs:233`). One gap: hanji-pptx reads a theme's `a:ea`
but not `a:font script="Hang"` (`text.rs:44`), so Korean deck 10 reads
`font=Calibri` where PowerPoint drew 맑은 고딕. Proposed: when `ea` is empty
and the run's `lang` is Korean, read `Hang`. Per-script detail goes to the
preview report and to `validate --fonts`.

**Engines today.**

| | Name → face | Layout metrics | Glyphs | Metrics from A, glyphs from B |
|---|---|---|---|---|
| rdocx 0.14 | oxml-layout 0.12.1 `FontManager`: caller fonts and `set_caller_aliases`, a built-in Word map (Calibri → Carlito, Cambria → Caladea, Arial/Times/Courier → Liberation; `font.rs:1967`), then a per-run coverage fallback led by Noto Sans SC (`font.rs:530`). The family comes from `w:ascii`/`asciiTheme` only (`rdocx-layout engine.rs:7829`): **`w:eastAsia` is never read**, hence Hangul in Noto CJK SC | the face that shapes the run (harfrust) | the same face | not in the engine; yes at hanji's SVG lowering, which writes a per-character `x` from the layout |
| rpptx 0.12.1 | the same `FontManager`. Public `render_deterministic` has bundled fonts only (no CJK). Caller fonts need `rpptx_render::layout_presentation_with_font_manager`, which passes no paragraph directions (rpptx computes them privately, `rpptx lib.rs:7744`), so RTL is lost; LTR decks are unaffected | as rdocx | as rdocx | as rdocx |
| rhwp 0.8.6 | a built-in metric table of 396 families, among them 맑은 고딕, 바탕, 돋움, 굴림, HCR Batang/Dotum, 휴먼명조 and HY* (`font_metrics_generated.rs`), plus aliases | the table | the viewer's CSS family chain; `FontEmbedMode::{None, Style, Subset, Full}` with `font_paths` (`svg.rs:53`) | **yes, by design**; a per-character trace records requested face, alias, metric match and paint (`font_decision.rs`) |

rhwp's `Subset` mode uses `subsetter`, which removes `cmap` (for PDF only)
and reads face 0 of a `.ttc`, so it is not used. resvg does not read
`@font-face` (usvg 0.48), so PNG rasterisation loads the same subset faces
into resvg's fontdb.

**Substitutes and the alias table** (decided in principle; its shape is
proposed). Only if tiers 1–3 lack the requested face does a substitute come
in: the document's own hint (hwpx `substFont`, docx `altName`), then the
alias table's candidates, each looked up in tiers 1, 3 and **4, the bundled
set**. An identity match in any tier beats every substitute. One table
serves all three engines, `fonts/aliases.toml`, compiled in; an
`aliases.toml` in the org font directory is merged over it and wins. Each
family has `names` (맑은 고딕, Malgun Gothic, MalgunGothic), `metric` (a
metric-compatible face: Calibri → Carlito), `substitute` (→ Noto Sans CJK
KR) and `class` (sans, serif or mono, for the last fallback). It is seeded
from the spike's `engines/aliases.txt`, rhwp's `font_local_aliases` and
oxml-layout's `map_font_name`. rdocx and rpptx get the resolved faces as
caller fonts plus `set_caller_aliases`, so their coverage fallback is never
reached for a mapped name. For rdocx's `eastAsia` gap, hanji's preview copy
(never exported) splits runs at script boundaries and writes the East Asian
face into `ascii`; the gap is also reported upstream.

**Metrics and glyphs** (decided in principle). Layout metrics come from the
first that exists: the requested face; a metric-compatible face (Carlito =
Calibri, equal widths in rhwp's table; Caladea = Cambria; Liberation
Sans/Serif/Mono = Arial/Times New Roman/Courier New); a metric table
(rhwp's own for hwpx; for docx and pptx a proposed **metric-adjusted
substitute**, whose advances and vertical metrics are replaced by the
requested face's at preview time, each glyph centred in its new advance);
else the substitute's own, reported as such. Glyphs come from the requested
face if available, else the substitute. Measured Hangul advances: 맑은 고딕,
바탕, 돋움 and 굴림 1.000 em; HCR Batang and Dotum 0.970; Noto Serif CJK KR
0.966; Nanum Myeongjo 0.950; Nanum Gothic 0.940; Noto Sans CJK KR 0.920. A
맑은 고딕 line on Noto Sans metrics holds about 8% more Hangul and breaks
elsewhere: the LibreOffice + Nanum effect on file 09 (W 0.26). Vertical
metrics (measured 2026-11-01 from the `hhea` of the faces Word for Mac
embedded in its PDFs of the docx baseline): 맑은 고딕 ascent 1.088 and
descent 0.242 em, 바탕 0.858 and 0.142 em, against Noto Sans KR's 1.160 and
0.288. Word spaces an East Asian face's lines at 1.3 × that ascent +
descent (Word's 12 pt 바탕 lines are 15.6 pt apart, its 11 pt 맑은 고딕
lines 19.0 pt before spacing), and rdocx does the same, so a docx
substitute drawing East Asian text takes the requested face's (`line` in
the table): on Noto Sans KR's own, a 맑은 고딕 line is 9% and a 바탕 line
45% too tall.

**Bundled set and shipping.**

- **Compiled in already:** Carlito, Caladea and Liberation Sans/Serif/Mono,
  four styles each, in rdocx's 8.6 MB of fonts. hanji compiles in no Korean
  font. Today's binary is 15 MB; the engines add about 30–40 MB.
- **Korean pack as a release asset:** `hanji-fonts-<version>.tar.gz` in
  `SHA256SUMS`, fetched on the first preview that needs it into
  `${XDG_CACHE_HOME:-~/.cache}/hanji/fonts/<version>/` and checked as the
  launcher checks the binary, or ahead by `hanji fonts install`. Offline,
  `--font-dir` points at an unpacked pack; the wasm client fetches it by URL.
- **Contents:** Noto Sans and Serif CJK KR, Regular and Bold, cut to Latin,
  KS X 1001 symbols, Hanja (4,888) and all 11,172 Hangul syllables; about
  26 MB (OTF: Sans 4.9/5.1 MB, Serif Regular 7.8 MB, Serif Bold estimated).
  Characters outside the cut fall back to system fonts and are reported.
- **Not bundled:** 함초롬바탕/돋움 (licence below), Nanum (OFL reserved
  names, no gain in metrics), KoPub (no modified version under its name
  without approval), UnFonts (GPL-2).

**Subsetting and embedding** (decided in principle: per page).

- **A standalone page SVG** carries one `@font-face` per face, weight and
  style used on the page, as a `data:` URI subset to that page's characters,
  cut from the right face of a `.ttc` (which also fixes rdocx's face-0 bug).
  With Noto Sans CJK KR, a 158-character page needs 21 KB and a
  377-character page 60 KB, against 47–81 MB today.
- **The HTML viewer** subsets each face once per document; pages are inlined
  `<svg>` without their own `@font-face`.
- **Crate:** allsorts 0.17 (Apache-2.0): subsets CFF and TrueType and keeps
  a Unicode `cmap` (`CmapTarget::Unicode`). Rejected: `subsetter` 0.2 drops
  `cmap`; skera 0.7 and fontcull 2.0.1 have no CFF subsetting.
- **Plain OTF/TTF, not WOFF2, for now:** WOFF2 saves about 25% (46 against
  60 KB), but its encoders are C++ (woofwoof) or TrueType-only (ttf2woff2).

**Visible substitution** (decided in principle). The viewer marks
substituted text (a dotted underline, on by default, with a toggle), lists
every substitution in a banner, and shows on hover, for example,
`휴먼명조 → Noto Serif CJK KR (metrics: table)`; each `<text>` carries
`data-font-requested` and `data-font-drawn`. PNG stays unmarked; the result
carries the list. CLI `--json` returns:

```json
"fonts": {
  "substituted": [
    {"requested": "휴먼명조", "script": "hangul", "drawn": "Noto Serif CJK KR",
     "source": "bundled", "metrics": "table", "hint": "substFont 한컴바탕",
     "chars": 1380, "pages": [1, 4]}
  ],
  "drawn_as_requested": [
    {"requested": "함초롬바탕", "script": "hangul", "source": "font-dir", "chars": 5120}
  ],
  "missing_glyphs": [{"char": "U+2B7F1", "requested": "바탕", "pages": [3]}]
}
```

`source` is one of `font-dir`, `embedded`, `system` or `bundled`, and
`metrics` one of `original`, `compatible:<face>`, `table` or `substitute`.
The text form has one line per entry, for example
`휴먼명조 → Noto Serif CJK KR, 1,380 chars, pages 1, 4 (metrics: table)`.

**F, the font-identity sub-score** (decided in principle; its threshold is
proposed, §11). F = matched characters drawn in the family the native PDF
drew them in ÷ matched characters whose native family is available to the
run (tiers 1–4). Families are compared after normalising PostScript names
(`MalgunGothicBold` → Malgun Gothic) through the alias table's `names`; a
metric clone is not identity (Carlito ≠ Calibri). Text whose native family
is unavailable is left out of F, but every such matched character must be
covered by a `substituted` entry, in full. F stays out of layout =
(T·P·L·W)^¼, so layout keeps separating fonts from engine bugs; F gates
rule 5 beside it at F ≥ 0.99 per format corpus. With no available native
family F is "n/a", not 1, as for all 30 spike files today. Inputs:
`data-font-drawn` on the preview side, pymupdf's span font on the native
side.

**Open.**

- **함초롬 redistribution is unverified.** Secondary sources say free use
  and free distribution, but no commercial distribution or modification:
  iText's `hancom.txt` ([github.com/itext/i7js-highlevel](https://github.com/itext/i7js-highlevel/blob/develop/src/main/resources/fonts/hancom.txt))
  and the hcr-lvt README
  ([github.com/dohyunkim/hcr-lvt](https://github.com/dohyunkim/hcr-lvt)),
  read 2026-10-01; Hancom's own pages, KLDP, noonnu and ko.wikipedia were
  blocked here. Subsetting may count as modification. Until Hancom confirms
  in writing, the faces come from the font directory or the system.
- **No metric clone was found for 맑은 고딕, 바탕, 돋움 or 굴림.** Baekmuk and
  UnFonts match the 1.000 em Hangul advance but not the Latin. The
  metric-adjusted substitute needs vertical metrics too, which rhwp's table
  lacks.
- **OFL reserved font names on embedded subsets** (Carlito, Liberation,
  Nanum): whether an SVG-embedded subset is a "Modified Version" was not
  checked (the OFL FAQ was blocked here).
- **WOFF2**, and **network access at preview time**.

## 8. Safety

- **Neutralised on import, never preserved:** macros (docm/xlsm/pptm), remote
  templates, external-link fields, DDE, `INCLUDEPICTURE`/linked images,
  OLE/ActiveX. Opening an exported file must fetch nothing.
- **Surfaced before export:** hidden text, comments, tracked deletions, author
  and document metadata — content nobody reviewed would otherwise leave with
  the file.
- **Spreadsheet formula injection:** text written by a model that starts with
  `=` is text unless it is in a formula field; functions that fetch
  (`WEBSERVICE`, `HYPERLINK` to data-carrying URLs) are refused or flagged.
- **No guessed types:** IDs and phone numbers with leading zeros stay text;
  numbers and dates are typed by the source, not inferred by the writer.
- **Korean text** carries the East Asian font and `lang` attributes.
- **Determinism:** the same model + remainder + template gives the same
  bytes (fixed timestamps, stable part order), so a digest identifies an
  export.

## 9. Verification

| Claim | Test |
|---|---|
| Rule 1 (preserve) | GetPut on a real corpus per engine: import → export with no edit is XML-equivalent per part |
| PutGet | After each fluency-test edit, re-import shows exactly the written text |
| Validity | Every export opens in Word / PowerPoint / Excel / Hancom with no repair prompt; schema validation alone is not enough (a schema-valid file Word rejected: office_oxide #208). Checked by hand for the office-kit in all four, 2026-09-29/30 (§11). CI validates every corpus source and kit file against the ISO/IEC 29500 transitional schemas plus the rules outside them that Office enforces (`validation/ooxml-schema`): necessary, not sufficient, and it caught the synthetic pitch deck PowerPoint repaired (kit v8, 44–46) |
| Rule 5 (fidelity) | Layout of our preview against the native application's own PDF export — Word, PowerPoint, Excel, Hancom — not against LibreOffice: words aligned over the whole document, scored on text present (T), page (P), line starts (L) and position (W), combined as (T·P·L·W)^¼ per file; content-masked SSIM as the secondary check for what has no text. Raw per-page SSIM is not used: a blank page scores 0.868 and a correct layout in a substitute font 0.57 ([prototype/preview/SPIKE.md](prototype/preview/SPIKE.md)). Font identity F (§7.1) gates beside the layout score, not inside it. xlsx (an HTML grid) is checked on shown values and formats instead |
| Presentation geometry | GetPut per object on the pptx corpus: every `a:xfrm` (and every absent one) unchanged after import → export; PutGet after box, z-order, group and new-object edits; the office-kit shows moved, resized and added objects where the text puts them, in PowerPoint |
| Rule 8 (the model sees it) | Per corpus deck, every object on a slide appears in the text: slots, shapes with or without text, lines, groups and their objects, `<keep/>` lines |
| Direct formatting (proposed, §10 item 10) | GetPut per element on every corpus file: a formatting value left as shown leaves its `pPr`/`rPr`/`tcPr`, `paraPrIDRef`/`charPrIDRef`/`borderFillIDRef`, `spPr`/`p:style` and cell `s` untouched (the kit holds this on the text for 28 of 29 flow files); PutGet after fill, border, colour, size, indent and style-line edits, the returned text canonical (lifting, snapped widths); a new style line adds one style (docx `w:style`, hwpx `hh:style` with its `paraPr`/`charPr`) and a taken name is refused; a `format` op changes only the properties it writes, on the cells of its range; each vocabulary value opens as written in Word, Hancom, PowerPoint and Excel (the office-kit) |
| Rule 2 (fluency) | §6 |

## 10. Open decisions

1. ~~Style attribute name, merged-cell syntax, Presentation syntax~~ —
   decided by §6 round 1: `style="Name"`, `^^`/`||` markers, Slidev-style
   (§5.2, §5.3, §6).
2. ~~Whether model edits reach the exported file as **tracked changes**
   (reviewable in Word/Hancom) or as direct changes~~ — decided for now,
   2026-09-28, by
   [prototype/tracked-changes/SPIKE.md](prototype/tracked-changes/SPIKE.md):
   direct changes only; tracked changes stay read-only (§5.2). Later, tracked
   changes become a docx-only export option, off by default: hanji-docx writes
   the revision XML itself from the exact edit spans, marking an inserted
   paragraph on the mark of the paragraph before it, as Word does. rdocx has
   no API to write revisions and its compare is unreliable (40 of 107 edits
   tracked), so it only checks accept/reject all in tests; rhwp does not model
   hwpx track changes and drops them on save without a loss report, so hwpx
   stays on direct changes. Gate for the option: docx GetPut passes, the file
   opens in Word with no repair prompt, and accept/reject give back the edited
   and previous text across the corpus. Built (#16); checked by hand in Word
   on 2026-09-29 for the office-kit (§9, kit v2): all 19 docx files, the
   tracked ones included, open with no repair prompt, and Accept All / Reject
   All give the edited and the original text.
3. ~~The remainder's storage shape and anchor granularity (block, run range,
   shape, cell range)~~ — decided by
   [prototype/remainder/REMAINDER.md](prototype/remainder/REMAINDER.md): a flat
   list of typed entries per revision, namespace map stored once per document;
   anchors are a placeholder id, a block (paragraph/table/row/cell), or a
   character range + seq in a paragraph. Re-anchor by the exact edit span, else
   keep unchanged aligned blocks and run one document-level character diff over
   the changed ones (design C): over 13 docx, 98.8% landed, 1.1% silently lost
   (block + offset: 7.8%; never used). Refused: an entry whose ends land in
   different paragraphs; an ambiguous alignment (identical or unrecognised
   blocks).
4. ~~Where engines run: server, client (wasm), or both~~ — decided
   2026-09-28: both. The core stays I/O-free so one build serves a server and
   a wasm client; every engine is chosen and tested for both targets.
   rhwp, rdocx, rpptx and rust_xlsxwriter all build to wasm; risk for the
   client target: rdocx-wasm is unpublished.
5. ~~Header/footer and section text: when to expose~~ — deferred
   2026-09-28: header, footer and section text stay in the template or
   remainder (§5.2) until a corpus shows edits need them.
6. ~~Spreadsheet cell-data operations: API shape and the compressed read
   view~~ — decided by §6 round 4: plain row-window read view and range
   operations (§5.4); compressed view retested on large sheets later.
7. ~~How a table style attaches to a pipe table~~ — decided by §6 round 2:
   `{style="Name"}` line before the pipe table (§5.2); a narrow, size-only
   win.
8. ~~A syntax for multi-paragraph table cells and empty paragraphs~~ —
   decided by §6 round 3: `<p/>` paragraph starts in pipe cells and `<p/>`
   lines for empty paragraphs (§5.2). An empty paragraph inside a cell
   (`<p/><p/>`) follows from the two, untested. The table shapes round 3 did
   not cover are decided 2026-09-28 by
   [prototype/tables-survey/SURVEY.md](prototype/tables-survey/SURVEY.md):
   across 261 real documents (1,335 tables), nested tables are 2.6%,
   `gridBefore`/`gridAfter` 1.0% and row-level content controls 0%, so they
   stay an uneditable block placeholder for now. An hwpx table holding a
   table is the exception (2026-12-05): the inner table sits inline in a
   cell paragraph, so the outer one is a pipe table whose cell shows the
   inner one as an inline `<keep/>`; Korean forms often nest a sign-off box
   (결재란) this way, and the whole form was a placeholder before. An outer
   table with no text of its own (a box around tables) stays a placeholder.
   In the corpus this shows 70% more of `hcar-001.hwpx` (13.1k characters
   against 7.7k) for two more placeholders (its 3 outer tables become 5
   inner ones). A docx nested table is a block inside its cell and stays as
   it was. Import fixes it found: a
   bookmark or marker before the first row goes to the remainder instead of
   forcing a placeholder (15.6% of docx tables); side-by-side hwpx tables
   import as separate blocks. Limit: the Korean side is press releases only,
   and many source hosts were blocked.
9. ~~Geometry in Presentations~~ — decided 2026-09-29 by §6 round 5 and the
   owner: candidate A, in points, with the attached-connector refusal. Real
   decks checked in PowerPoint showed a canvas without positions and sizes to
   be too limited, so the old §5.3 ("never geometry") is replaced. Every
   object shows its box in points, slots included (their inherited box when
   the slide stores none), groups show their objects, and lines show their
   ends. Text boxes, pictures from a file and lines can be added (§5.3). A
   tied B (a slot's box shown only when moved) at the ceiling of round 5, and
   B is 11% smaller; the owner chose A because round 5's decks were small,
   and in a large deck an agent under B must look each slot up in the layout
   list and may misjudge how a slide looks. A slide under A reads on its own.
   Chosen over percent of the slide (one unit-conversion miss) and a 12 × 12
   grid (11 of 30 tasks unwritable, silent misreads). Shapes keep B's one-line
   `<shape>` form (round 5's A wrote them as `::shape::` blocks; B's form
   landed as often, and is one line for a shape without text). It also
   fixes a rule 8 gap: the old text left out connectors and textless shapes (9 of the 19 objects in
   shapes.pptx). Across the 21 corpus decks, 36% of slide placeholders have
   their own box. A schema-1 text without boxes still reads unchanged.
   Deferred then, built since: rerouting attached connectors and editing
   inside rotated groups (§5.3). Deferred: pictures from a file, and cm as a view or
   input over points (the unit Korean PowerPoint shows; not measured).

10. **Direct formatting (proposed, 2026-09-30; docx and hwpx built, §5.2; xlsx built, §5.4)** — by §6 round 6, per kind:
    flow documents F2 (a style section plus visible direct overrides,
    §5.2), Presentations F1 (effective formatting inline on every object,
    §5.3), Spreadsheets range lines and a `format` operation (§5.4); one
    vocabulary for all four (§5.1). Replaces "formatting by name only" when
    accepted. Decided with the owner (2026-09-30): agents may create named
    styles, and a name already in use is refused (part C: 4/4 per model);
    per-page defaults lines (F2s) were tried for the size of Hancom files
    and not adopted, since they did not match F2's correctness (49/52
    against 50/52) for 6% less text; theme colours stay names, and the
    xlsx `format` operation landed 25/25 per model (part D). Open: Hancom
    files stay at 2.2× today's text (cell borders, fonts and sizes set on
    every paragraph and cell, which no style factors); look-alike and
    private-use characters caused round 6's only invalid answers and part
    C's only misses: validator errors now name them by code point (§4,
    #31), as round 6's fix round did for U+2007 but not U+F076, and F2s
    could be retried against that. The kit's formatting reader is its own, not the
    engines'.
11. ~~A Document in its other format~~ — built 2026-10-05, dropped
    2026-12-03 (§5.5): docx and hwpx differ in features as well as format,
    so a conversion is a compatibility problem across every feature, and
    hanji keeps each Document in its home format.
12. **Inline page/column breaks, xlsx shapes/groups, and dataBar conditional
    formats (decided 2026-11-10; all three built)** — by §6 round 7, all
    three A: docx inline page and column breaks as `<pagebreak/>` /
    `<columnbreak/>` inside the paragraph (block `<pagebreak/>` and `<br/>`
    stay as they are); xlsx drawing shapes as `<shape name anchor>text</shape>`
    with a `<group>` wrapper; xlsx dataBar as `min` / `max` / `fill` on the
    existing `<conditional-format>` tag. DataBar is in the xlsx engine (§5.4).
    docx `w:br type=page` / `type=column` inside a paragraph are those tags
    (tdf154481.docx, tdf124637_sectionMargin.docx);
    a `w:br` with `w:clear` or another type stays `<keep kind="break"/>`.
    xlsx shapes/groups are in the engine (simple-monthly-budget.xlsx,
    WithDrawing.xlsx, ExcelWithAttachments.xlsm). The kit is
    [fluency/round7/](fluency/round7/).
13. **Pictures in Documents (decided 2026-12-03; built 2026-12-04, §5.2)** — by §6
    round 8, B: a docx or hwpx picture, today `<keep kind="drawing"/>` and
    the most common Document keep (9 in docx, 9 in hwpx), is a Markdown
    image with its size in braces,
    `![alt](media/image1.png){width=113.4pt height=56.7pt}`. Both
    candidates (A was a `<picture src width height alt/>` tag) landed
    144/144 with no invalid answer; B's answers were 15% shorter. Every behaviour
    follows Word for a docx and Hancom for an hwpx. Probes in Word for Mac 16
    and Hancom Office for Mac checked them on 2026-12-03:
    - A Word picture keeps its current aspect ratio, so a size that breaks it
      is refused, with the size that keeps it in the message. Hancom has no
      ratio lock.
    - A new picture is written into the text where it goes: inline in a
      docx, 글자처럼 취급 in an hwpx. It comes in at its image's size, shrunk
      to the text width if wider, keeping its ratio.
    - Deleting an image's last picture removes the image.
    - Hancom's automatic 개체 설명문 is shown as stored.
    The candidates are in
    [fluency/round8/CANDIDATES.md](fluency/round8/CANDIDATES.md), the results in
    [fluency/round8/RESULTS.md](fluency/round8/RESULTS.md) and the kit in
    [fluency/round8/](fluency/round8/).
14. **Tables in Presentations (decided 2026-12-04; built 2026-12-04, §5.3)** —
    by §6 round 9 and the owner, A: a pptx table, until then a
    `<keep kind="table"/>`, is `<table id name box cols style look>`, its
    rows as a pipe table, then `</table>`. Both candidates (B was a
    self-closed `<table …/>` tag with its rows after it, ending at the
    first line that is not a row) landed 144/144 after one fix round, A
    with one invalid first answer (an edit's `old` that also occurred in
    another table); B's answers were 0.8% shorter. The owner chose A for
    one shape with `<group>` and an explicit end, which gives errors that
    name the table. Built to PowerPoint's behaviour, probed in PowerPoint
    for Mac 16 (§5.3). The candidates are in
    [fluency/round9/CANDIDATES.md](fluency/round9/CANDIDATES.md), the
    results in [fluency/round9/RESULTS.md](fluency/round9/RESULTS.md) and
    the kit in [fluency/round9/](fluency/round9/).
15. **Form fields in Documents (decided and built 2026-12-04, §5.2)** — by §6
    round 10, A: Word's legacy form fields, 69 of the 73 docx `field` keeps,
    are the tag §5.1 reserves, `<field name="Text1">value</field>`, a check
    box `<field name="Check1" type=checkbox checked/>`. B was a bracket span,
    `[value]{field=Text1}`, `[x]{field=Check1}`. A landed 71/72 and B 72/72,
    with no invalid answer and no syntax flag (A's miss was a check box the
    brief asked for, left unticked); B's answers were 22% shorter. The owner
    chose A: one tag for every kind of form field (content controls and HWP
    누름틀 can follow), never sharing syntax with formatting spans. HWP form
    objects followed (built 2026-12-05): an edit box, a check box and a
    combo box are the same tag; a radio button waits on the shared model
    (§5.2, **Form fields (hwpx)**). The
    candidates are in
    [fluency/round10/CANDIDATES.md](fluency/round10/CANDIDATES.md), the
    results in [fluency/round10/RESULTS.md](fluency/round10/RESULTS.md) and
    the kit in [fluency/round10/](fluency/round10/). Content controls
    followed (built 2026-12-05): a date picker, a combo box or drop-down
    still showing its placeholder, and a plain-text control bound to a
    document property are the same `<field>`.
16. **Charts (decided 2026-12-04; Presentations, Spreadsheets and Documents
    built 2026-12-04, §5.3, §5.4, §5.2)** —
    by §6 round 11, B: a chart, until then a `<keep kind="chart"/>`, is one
    line whose `categories` and `series` attributes hold its data
    (Presentations, and Documents after them) or its ranges (Spreadsheets,
    `<chart name anchor type title categories series/>`, placed like a
    shape). A was a block, the tag, a pipe table and `</chart>`. B landed
    144/144 and A 141/144 with no invalid answer and no syntax flag (A's
    misses: a full stop added to a text box, a wrong column counted); B's
    answers were 17% shorter for Presentations and 6% for Spreadsheets.
    The owner chose B, and, outside the test, a Spreadsheet chart's
    `anchor` like a shape's (it keeps the chart's size) rather than `at`.
    The candidates and the Excel and PowerPoint probes are in
    [fluency/round11/CANDIDATES.md](fluency/round11/CANDIDATES.md), the
    results in [fluency/round11/RESULTS.md](fluency/round11/RESULTS.md) and
    the kit in [fluency/round11/](fluency/round11/).
17. **Pictures in Spreadsheets (decided and built 2026-12-05, §5.4)** —
    by §6 round 12, A: a Spreadsheet picture, until then a
    `<keep kind="picture"/>`, is the Presentation's tag placed like a
    shape, `<picture name anchor src crop mask alt/>`, one line in its
    sheet's block. B was the Document's image placed like a shape,
    `![alt](src){name="…" anchor=E9:G14}`. A landed 72/72 on the first try
    with no invalid answer; B 71/72, then 72/72 after one fix round (an
    unquoted name with a space, B's own risk); B's answers were 19.5%
    shorter. The owner chose A: it landed every task on the first try, it
    makes every object in a sheet a tag (`<shape>`, `<group>`, `<chart>`,
    `<picture>`), and a picture is the same tag in a Spreadsheet and a
    Presentation. The candidates and the Excel probes are in
    [fluency/round12/CANDIDATES.md](fluency/round12/CANDIDATES.md), the
    results in [fluency/round12/RESULTS.md](fluency/round12/RESULTS.md) and
    the kit in [fluency/round12/](fluency/round12/).
18. **Pictures, tables and charts in a Presentation's slots (decided and
    built 2026-12-05: A)** — §6 round 13 measured two
    candidates for a slot filled with an object, today its marker holding a
    `<keep/>` (§5.3, Slots): A, the slot's marker with its box, then the
    object's line with no id, name or box; B, the free object's line naming
    its slot with `slot=`, with no marker. A and B each landed 71/72 on the
    first try and 72/72 after one fix round; A's answers were 5.9% shorter.
    Every behaviour follows PowerPoint, probed in PowerPoint for Mac 16 on
    2026-12-05 (a chart in a slot unprobed). The candidates and the probes are
    in [fluency/round13/CANDIDATES.md](fluency/round13/CANDIDATES.md), the
    results in [fluency/round13/RESULTS.md](fluency/round13/RESULTS.md) and
    the kit in [fluency/round13/](fluency/round13/). The owner chose A on
    2026-12-05: every slot stays a marker with its box, and A's answers
    were shorter.
19. **Fields with no text yet in Presentations (decided and built 2026-12-05: A)** — §6 round 14 measured two candidates for a pptx field
    (`a:fld`) whose cached text is blank, today an inline `<keep
    kind="field"/>` (§5.2, Fields (pptx)): A, one tag, `<field type=…/>`;
    B, one tag per kind, `<slidenum/>` and `<date type=…/>`. In both, writing
    the tag creates a field, its `type` is PowerPoint's verbatim, and a field
    with cached text stays text. A landed 72/72 on the first try, B 71/72
    and 72/72 after one fix round (a marker copied without its formatting);
    B's answers were 6.1% shorter. Every behaviour follows PowerPoint, probed
    in PowerPoint for Mac 16 on 2026-12-05 (*Insert › Slide Number* in a text
    box unprobed). Also open from the probes: typing over a field's cached
    text ends the field in PowerPoint, while §5.2 keeps it. The candidates
    and the probes are in
    [fluency/round14/CANDIDATES.md](fluency/round14/CANDIDATES.md), the
    results in [fluency/round14/RESULTS.md](fluency/round14/RESULTS.md) and
    the kit in [fluency/round14/](fluency/round14/). The owner chose A on
    2026-12-05: A landed every task on the first try and is one tag for
    every field. The owner also chose to follow PowerPoint on overtyping: a
    field whose cached text is edited to something else becomes plain text.
    Built on 2026-12-05 as §5.2, Fields (pptx) describes it: the 7 field
    keeps of `onlyoffice-sample.pptx` are `<field type=slidenum/>` now.
20. **Word equations in Documents (decided and built 2026-12-05: A)** —
    §6 round 15 measured two notations for a docx equation (OMML), today a
    `<keep kind="math"/>` (§5.2, Equations (hwpx)): A, LaTeX inside `$…$`;
    B, Word's linear format (UnicodeMath) inside `$…$`. Both keep §5.2's
    `$…$` / `<math>…</math>` and pandoc's rule, make an equation alone in its
    paragraph Word's display equation (`m:oMathPara`) and one in text an
    inline `m:oMath`, and share one subset (fractions, scripts, roots, n-ary
    operators, brackets, Greek and symbols, functions, accents, matrices);
    OMML outside it stays `<keep kind="math"/>`, and a body outside it, a `$`
    inside an equation or an unbalanced bracket is refused. A landed 72/72 on
    the first try; B 69/72, and 69/72 after one fix round (two `old` copies
    whose combining accents came back precomposed, one `(-b)/a` for minus b
    over a); B's answers were 18.6% shorter. Every behaviour follows Word,
    probed in Word for Mac 16.115.1 on 2026-12-05; Word's LaTeX conversion is
    unprobed (not scriptable). Also open: hwpx equations stay Hancom's
    script, so under either candidate a Document's notation depends on its
    format; and whether an `old` that differs from the file only by
    precomposed letters should be told where it would match. The candidates
    and the probes are in
    [fluency/round15/CANDIDATES.md](fluency/round15/CANDIDATES.md), the
    results in [fluency/round15/RESULTS.md](fluency/round15/RESULTS.md) and
    the kit in [fluency/round15/](fluency/round15/). The owner chose A on
    2026-12-05: every task landed on the first try, and LaTeX is what the
    models write by habit. Built on 2026-12-05 as §5.2, Equations (docx)
    describes it: the 2 docx `math` keeps of `loadAndSave.docx` and
    `testWORD_2006ml.docx` are `$…$` now.
21. **Text boxes with several paragraphs in Documents (decided and built
    2026-12-05)** — a docx text box of more than one paragraph was a
    `<keep kind="drawing"/>` (§5.1, Text boxes), as was one that is the
    only text of a group or canvas. hwpx joins a box's paragraphs with
    `<br/>`; the owner rejected that for docx, since in a Document `<br/>`
    already means a line break inside one paragraph, and chose visible
    paragraphs. The tag `<textbox>…</textbox>`, its body following a
    multi-paragraph cell's `<p/>` rule, was chosen over an undelimited
    `<p/>` in the anchor paragraph because with several paragraphs the
    boundary between the box and the paragraph's own text must be visible:
    an undelimited `<p/>` would read as splitting the anchor paragraph. No
    A/B round; a light fluency check follows. Built on 2026-12-05 as §5.1,
    Text boxes describes it: the `vml shape` keep of
    `WordWithAttachments.docx` (a canvas whose one text box holds four
    paragraphs) is `<textbox>…</textbox>` now. Open: hwpx boxes still join
    paragraphs with `<br/>`, and a one-paragraph docx box stays
    undelimited, so a box's form depends on its format and its paragraph
    count.
22. **Decorative lines in Documents (decided and built 2026-12-05)** — a
    docx line drawn on the page with no text and no picture (a VML
    `v:line`; a DrawingML `line` or `straightConnector1`), today a
    `<keep kind="drawing" summary="vml shape"/>`, is `<line/>` (§5.1, Lines
    (docx)). The owner decided it on 2026-12-05 with no A/B round, on the
    owner's principle that a placeholder costs tokens and says nothing: the tag says
    what is there, and it can be moved or deleted with the deletion
    reported, never dropped silently. `<shape type=line/>` was considered
    and rejected: a Presentation already writes `<shape …>` for a slide
    shape (its preset as `kind=`) and `<line …/>` for a line or connector
    (§5.3), so a Document follows the Presentation's word. A line cannot be
    added or changed (its place and look are not text): a new `<line/>` and
    any attribute on it are refused. A line in a group or canvas stays part of
    that drawing; what stays `<keep kind="drawing"/>` is every other
    text-less shape (a rectangle,
    an oval, a bent or curved connector); those would follow the
    Presentation's `<shape kind=…/>` spelling if they are shown later. A
    light fluency check follows. Built on 2026-12-05: the 4 `vml shape` keeps
    of `form_footnotes.docx` are `<line/>` now.
23. **A list of edits places the remainder once (decided and built
    2026-12-05)** — a list of exact edits was checked once, after its last
    edit, but its remainder was placed edit by edit, so an object cut by one
    edit and pasted by a later one was deleted and then refused as new (a
    `<textbox>`, a `<line/>`) or made anew without its own XML (a picture),
    while the same edits in the other order moved it. Now the edits become
    disjoint spans of the revision's text and the remainder is placed once,
    from that text to the text after the last edit, every span aligned as
    an exact edit's (§4): the order of the edits does not matter, and the
    rules for one placement (a tag pasted twice is a copy, one cut and not
    pasted is reported) are those of a single edit. Considered and rejected:
    placing the list as a whole-file rewrite of its final text (design C
    aligns by diff and loses the precision of exact spans in long texts),
    one span from the first change to the last (the blocks between lose
    their pairing, as one large edit's do), and keeping the per-edit
    placement with a carry-over of deleted objects into later edits (it
    would still depend on the order, and every kind would need its own
    carry-over). A re-import rebase places its merged hunks the same way.
24. **SmartArt in Presentations (decided 2026-12-05: A)** — §6 round 16
    measured two notations for a SmartArt graphic, today a
    `<keep kind="diagram"/>`: A, a `<diagram …>` block with one list item
    per node and `</diagram>`; B, one self-closed `<diagram … nodes="…"/>`
    line with `\;`, `\:`, `\|` escapes. Both show a graphic whose nodes are
    at most two levels of plain paragraphs, keep its layout, and write the
    data model as the truth (PowerPoint lays the graphic out from the data,
    not the drawing cache, probed in PowerPoint for Mac 16.115.1 on
    2026-12-05); a new graphic, a new layout, a third level and formatting
    inside a node are refused. A landed 70/72 on the first try and 70/72
    after one fix round; B 70/72 and 71/72. Every read and edit landed; every
    miss was a refusal not made. A's output tokens were 21% fewer. The
    candidates and the probes are in
    [fluency/round16/CANDIDATES.md](fluency/round16/CANDIDATES.md), the
    results in [fluency/round16/RESULTS.md](fluency/round16/RESULTS.md) and
    the kit in [fluency/round16/](fluency/round16/). The owner chose A on
    2026-12-05: node text is prose and needs no escaping, A's output tokens
    were fewer, and both landed the same. Built on 2026-12-05 as §5.3,
    Diagrams describes it: the 6 pptx `diagram` keeps of `shp-shapes.pptx`,
    `60810.pptx` and `ph-populated-placeholders.pptx` are `<diagram>`
    blocks now.

## 11. Blind spots

- Real apps: only the office-kit (§9) has been opened in Word, PowerPoint,
  Excel and Hancom Office, by hand on 2026-09-29 and 2026-09-30; every kit
  file now opens with no repair prompt and passes its checks. Found on the
  way:
  - docx: none; all 19 files passed in Word (kit v2).
  - pptx (18 files): 37 and 40 hit the kit's slide-delete span bug (#21);
    28 and 31 failed as expected; on v4, 40 missed an align by 0.45 pt (the
    snap rule, #25). All passed on v6.
  - xlsx: 61 recalculated a binary-search XLOOKUP unlike Excel and showed
    stale labels, 55 showed stale labels (both #26).
  - hwpx: 64 raised a repair prompt in Hancom (a stale `linesegarray`
    textpos after a first-paragraph insert, #27); 73 lost a list level
    (#28). v6 passed, and on 2026-09-30 so did 73 in v7 (with #28's
    moved-item indent fix).

  Beyond the kit, the engines' corpora and every other library above are
  unchecked in real apps; their defect and fidelity statements still come
  from project docs and issue trackers.
- The fluency list in §6 is still mostly a model's self-report: six rounds
  ran on two Claude models only, 12–48 tasks per cell, one run per prompt.
  Round 6's formatting was read and checked by its kit, not by the engines,
  on three flow seeds (two hwpx, one small docx), three decks and three
  workbooks; its xlsx trial (part D) hit the ceiling.
  Round 5 put three of its four candidates at the ceiling on small decks, so
  the §5.3 geometry rests on design (a slide that reads on its own), and its geometry was checked in the
  kit's model (`deck.py`), not in hanji-pptx or PowerPoint. No round asked
  for a connector edit, so how often the attached-connector refusal (§5.3)
  blocks a real move is unmeasured.
  Round 1 hit the ceiling; rounds 2–4 produced a few failures (Sonnet's merge
  markers in rounds 2 and 3; Opus's list-table indentation in round 3;
  Sonnet's new-table row labels and `=`-less formulas in round 4), every
  invalid one fixed in one round; two, round 2's 2×2 merge and round 4's
  compressed-view read, were valid but wrong. Round 4 used an in-memory
  workbook model (`wb.py`), not a real xlsx engine, on workbooks of a few
  hundred rows (150–190 data rows), not 100k. GPT, Gemini and Haiku are still
  untested.
- The 90% fidelity target is now the layout metric of §9, but its threshold
  is **proposed**, not adopted
  ([prototype/preview/SPIKE.md](prototype/preview/SPIKE.md)): per format, a
  mean file layout score ≥ 0.90, ≥ 80% of files ≥ 0.85, the page count exact
  on ≥ 90% of files, and ≥ 90% of pages ≥ 0.80 (a page without text by
  content-SSIM ≥ 0.80). Calibration: a 1 px shift scores 0.987, 5 pt 0.898,
  a blank page 0. On 30 baseline files (2026-10-01) no engine meets it: rhwp
  0.836, rpptx 0.791 (it refuses one deck), rdocx 0.619. hanji's pptx
  preview (§7) reaches 0.944 on the same 8 decks and meets all four on the
  pages with text. Five of the nine Word PDFs were printed in markup view and
  must be re-exported. Fonts are
  unchecked: no Hancom or Microsoft font was available. The font-identity
  sub-score F (≥ 0.99 over text whose requested font is available to the
  run), visible substitutions and a font policy are in §7.1.
- rdocx/rpptx capability statements are the project's own claims.

## 12. References

- Syntax: [CommonMark](https://spec.commonmark.org), [GFM](https://github.github.com/gfm/),
  [Pandoc Markdown](https://pandoc.org/MANUAL.html#pandocs-markdown),
  [Djot](https://github.com/jgm/djot), [Markdoc](https://github.com/markdoc/markdoc),
  [MDX](https://mdxjs.com), [MyST](https://github.com/jupyter-book/mystmd)
  (one tree → docx/Typst/TeX/JATS; its docx exporter uses the `docx` npm package).
- Projection and preservation: [SuperDoc Document API](https://github.com/superdoc/docx-editor)
  (output projections, rich-content input, receipts);
  [rhwp](https://github.com/edwardkim/rhwp) (MCP tools, loss-safe save, IR diff).
- Round-trip laws: bidirectional transformations / lenses (Boomerang; lenses
  with complements).
- Document model: ECMA-376 WordprocessingML; HWPX / OWPML (KS X 6101);
  Pandoc's document tree as a checklist.
- Presentation: PresentationML placeholder types; Google Slides API layouts
  and placeholders; [Slidev](https://github.com/slidevjs/slidev),
  [Marp](https://github.com/marp-team/marp-core);
  [PPTAgent](https://arxiv.org/abs/2501.03936).
- Spreadsheet: [SpreadsheetLLM / SheetCompressor](https://arxiv.org/abs/2407.09025);
  Excel structured references;
  [Frictionless Table Schema](https://specs.frictionlessdata.io/table-schema/);
  [IronCalc](https://github.com/ironcalc/IronCalc).
- Engines: [rdocx / rpptx](https://github.com/tensorbee/rdocx),
  [ooxmlsdk](https://github.com/KaiserY/ooxmlsdk),
  [docx](https://github.com/dolanmiu/docx),
  [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter),
  [umya-spreadsheet](https://github.com/MathNya/umya-spreadsheet).
