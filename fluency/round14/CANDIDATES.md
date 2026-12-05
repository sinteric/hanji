# Round 14 candidates: slide numbers and dates with no text yet (pptx fields)

A DrawingML text field (`a:fld`: a slide number, a date/time) whose cached `a:t` is not blank is read as that
text (§5.2, Fields (pptx)); one whose cached text is blank stays an inline `<keep kind="field"/>`
(`crates/hanji-pptx/src/import.rs`, `shown_field`, `keep_kind` `"fld"`). In the corpus that is 7 pptx keeps
([docs/keep-census.md](../../docs/keep-census.md), 2026-12-05), all in
`crates/hanji-pptx/corpus/audit/onlyoffice-sample.pptx`: on each of its 7 slides, `Slide Number Placeholder 5`
(`<p:ph type="sldNum" sz="quarter" idx="12"/>`) holds `<a:fld type="slidenum"><a:rPr lang="en-US"/><a:t></a:t></a:fld>`,
read today as

```
::number box="678 501 216 29"::
<keep id="kau0q" kind="field" summary="slidenum:"/>
```

The owner approved two candidates on 2026-12-05. In both, a field with no cached text is an inline tag, writing
the tag creates a field, and its `type` is PowerPoint's `a:fld type` verbatim. A is the `<field>` tag (as round
10's Document form fields use `<field>`), B one tag per kind. Fields with cached text are shown as that text and
stay so. This file shows them; the kit is this folder.

**Rule for every behaviour below: do what PowerPoint does.** The probes (P1–P5) ran in PowerPoint for Mac 16
(16.115.1) on 2026-12-05, system locale `ko_KR`, through its scripting interface (`headers and footers` of a
slide, `content` of a text range, `copy text range` / `paste text range`, `open`, `save`), on new decks of
PowerPoint's default template, on decks made from them with fields added to the XML, and on a copy of
`onlyoffice-sample.pptx`. What the scripting interface cannot do is marked *unprobed*, with what the corpus shows
instead. The probe files were deleted afterwards.

## What the corpus holds

| where | files | types | cached `a:t` |
|---|---|---|---|
| a slide's `sldNum` placeholder | `onlyoffice-sample` (7 slides, written by ONLYOFFICE) | `slidenum` | **blank** |
| a slide's `sldNum` placeholder | `60810` (slides 21, 24), `layouts` (slide 10) | `slidenum` | the number |
| a text box on a slide | `txt-text` (slide 1, after a line break; saved by PowerPoint, `smtClean="0"`) | `slidenum` | `1` |
| a notes page's `sldNum` placeholder | `45545_Comment`, `60810`, `layouts`, `prs-notes`, `sld-notes`, `SampleShow`, `o09_Performance_typical`, `onlyoffice-sample` | `slidenum` | the number |
| masters and layouts | every deck | `slidenum`, `datetimeFigureOut`, `datetime1` | `‹#›`, a date |

Only `slidenum`, `datetime1` and `datetimeFigureOut` occur; the only blank cached texts are ONLYOFFICE's. The
`a:rPr` of every slide field holds `lang` (and `smtClean="0"` when PowerPoint saved it), sometimes a fill; some
carry an `a:pPr`.

## The probes

- **P1, *Header & Footer* (probed).** Turning on the slide number of a slide (`visible of slide number of
  headers and footers`) gave it the layout's slide number placeholder: a `p:sp` named `슬라이드 번호 개체 틀 3`
  (Slide Number Placeholder 3) with `<p:ph type="sldNum" sz="quarter" idx="12"/>`, an empty `p:spPr`, and one
  paragraph holding
  `<a:fld id="{E13D72F6-…}" type="slidenum"><a:rPr kumimoji="1" lang="ko-KR" altLang="en-US" smtClean="0"/><a:t>1</a:t></a:fld>`.
  **The cached text is the number, not blank**, and the field's `id` is the layout's own slide number field's id
  (every layout and the master share it). Turning on the date with *Update automatically* (`use date format`)
  gave `날짜 개체 틀 4` (Date Placeholder 4), `<p:ph type="dt" sz="half" idx="10"/>`, and
  `<a:fld id="{3B703C81-…}" type="datetime1">` with the same `a:rPr` and `<a:t>2026. 12. 5.</a:t>`: a new id,
  not the layout's (`datetimeFigureOut`). A *Fixed* date (`use date format` false, text `2026년 12월`) is plain
  runs, no field.
- **P2, the date types (probed).** The dialog's 13 date formats (the scripting enumeration's values 1–13) are
  written as `type="datetime1"` … `"datetime13"`, in order. With `lang="ko-KR"`, at 09:10:05 on 2026-12-05,
  they showed:

  | type | shows | type | shows |
  |---|---|---|---|
  | `datetime1` | 2026. 12. 5. | `datetime8` | 26년 12월 5일 9시 10분 5초 |
  | `datetime2` | 2026년 December 5일 토요일 | `datetime9` | 2026년 12월 5일 오전 9시 10분 |
  | `datetime3` | 단기 4359년 12월 5일 | `datetime10` | 09:10 |
  | `datetime4` | 2026년 12월 5일 | `datetime11` | 09:10:05 |
  | `datetime5` | 2026/12/5 | `datetime12` | 오전 9시 10분 |
  | `datetime6` | 2026년 12월 | `datetime13` | 오전 9시 10분 5초 |
  | `datetime7` | 단기 4359년 12월 | | |

  `datetime2` shows the month in English: PowerPoint's own output, kept as it is. The form follows the field's
  `lang`: `datetime1` with `lang="en-US"` showed `12/5/26` (P3).
- **P3, PowerPoint fills a blank field when it saves (probed).** Opening and saving a deck whose fields had a
  blank `a:t` (inline in a text box mid-sentence, alone in the number slot, in a table cell, in the notes body)
  wrote the text of every one: `slidenum` the slide's number, `datetime` (no number) and `datetimeFigureOut` as
  `datetime1` (`2026. 12. 5.`), `datetime4` `2026년 12월 5일`. It recomputes a filled one too: a `slidenum` cached
  as `99` became `1`, a `datetime1` cached as `옛날` became the date. A type it does not know is kept, not
  computed: `type="foo"` came back with `a:t` U+200B, `type="datetime14"` with `14`. The field in the table cell
  and the one in the notes body were kept and filled. `onlyoffice-sample.pptx` saved by PowerPoint came back with
  `<a:t>1</a:t>` … `<a:t>7</a:t>` on its 7 slides.
- **P4, deleting and typing over a field (probed).** Setting the slide number placeholder's whole text to empty
  removed the `a:fld` and left the empty placeholder (`<a:p><a:endParaRPr …/></a:p>`). Deleting the field's
  word in `페이지 1 / 12` removed the `a:fld` (`페이지 / 12`, one run). Replacing a field's text with `9` (a
  `slidenum`) or `7` (a `datetime14`) left a plain run `<a:r><a:t>9</a:t></a:r>`: **typing over a field's text
  ends the field.** (§5.2 says today that editing a field's cached text keeps the field; see *Not decided
  here*.)
- **P5, a field pasted mid-sentence (probed).** Copying the text of a field and pasting it over a word of another
  text box inserted an `a:fld` there with the same `id` and `type`, its full `a:rPr` and an `a:pPr`.
- **Unprobed:** *Insert › Slide Number* and *Insert › Date & Time* with the cursor in a text box, a table cell or
  the notes. The scripting dictionary has no command for them, and they are reached only through the menus (UI
  scripting, not used). The corpus shows a PowerPoint-saved `slidenum` field inline in a text box (`txt-text`),
  and P3 shows PowerPoint keeps and fills one in a table cell and in the notes body.

## Both candidates

- **Shown as a tag:** an `a:fld` of a known type (`slidenum`, `datetime`, `datetime1`–`datetime13`,
  `datetimeFigureOut`) whose `a:t` is missing, empty or only spaces, wherever its paragraph is: a slot, a text
  box, the notes, a table cell, a group's shape. A field whose cached text is not blank is that text, as today.
  A blank field of an unknown type stays a `<keep kind="field"/>` (P3: PowerPoint does not compute it).
- **`type`** is the `a:fld type` verbatim.

**A.** One tag, `<field type=…/>`:

```
::number box="612 500 72 30"::
<field type=slidenum/>

::date box="36 500 160 30"::
<field type=datetime1/>

<shape id="s4" name="TextBox 3" box="780 500 150 29">페이지 <field type=slidenum/> / 12</shape>
```

**B.** One tag per kind, `<slidenum/>` and `<date type=…/>`:

```
::number box="612 500 72 30"::
<slidenum/>

::date box="36 500 160 30"::
<date type=datetime1/>

<shape id="s4" name="TextBox 3" box="780 500 150 29">페이지 <slidenum/> / 12</shape>
```

A is one tag for every field, as a Document's form fields are, and a new field type would be a new `type`. B
names what the field is, so a reader needs no type for a slide number, and has a second tag. A's risk: a type
that is not PowerPoint's (`type=page`, `type=slidecount`). B's risks: a type on `<slidenum/>`, `<date/>` without
a type, a tag for a field PowerPoint does not have (`<slidecount/>`).

## Decisions (the same under A and B)

1. **Reading** shows the tag where the field is in its paragraph; its `id`, `a:rPr` and `a:pPr` stay in the
   remainder around it (the `Wrap` entry fields with text have today). A slot holding only the field is its
   marker with its box and the tag on the next line, so the `onlyoffice-sample` keeps become the tag.
2. **Moving** the tag within its paragraph, or to another paragraph of the same slide, moves the `a:fld` with its
   `id` and `a:rPr` (P5 keeps them on paste).
3. **Deleting** the tag removes the `a:fld` (P4). A slot left with no text is left out of the text, its empty
   placeholder kept, as P4 leaves it.
4. **Creating:** a new tag writes `<a:fld id="{…}" type="…">` with the `a:rPr` of the text it is written in
   (its `lang` deciding the date's form, P2) and an empty `<a:t/>`, so the text read back shows the tag again;
   PowerPoint fills it when it next saves the file (P3). A new slide number in a `number` slot takes the layout's
   slide number field id, a new date a new id (P1). A new `::date::` or `::number::` marker on a slide that does
   not have that placeholder adds it as *Header & Footer* does (P1: `<p:ph type="dt" sz="half" idx="10"/>`,
   `<p:ph type="sldNum" sz="quarter" idx="12"/>`, named `Date Placeholder N`, `Slide Number Placeholder N`), as
   any bare marker adds its layout's placeholder (§5.3, Slots).
5. **Changing a date's form** rewrites `type`, keeping the `id` and `a:rPr`. A slide number becomes a date (or
   back) the same way under A; under B by replacing the tag.
6. **Mid-sentence** (`페이지 <tag> / 12`, `이 자료는 <tag> 기준입니다.`): the run around it is split, each part
   keeping its `a:rPr`, as P5's paste does.
7. **Where a tag may go:** a slot's text, a text box, the notes, a table cell (P3 keeps and fills all four).
8. **Refused, with the reason:**
   - a type PowerPoint does not compute (P3): anything but `slidenum`, `datetime`, `datetime1`–`datetime13` and
     `datetimeFigureOut` (a total slide count, a file name, an author: PowerPoint has no such field);
   - a tag inside an attribute (a picture's `alt`, a `name`) or a marker: a field is text;
   - under B, `<slidenum/>` with any attribute and `<date/>` without a type; under A, `<field/>` without one.
9. **Still `<keep kind="field"/>`:** a blank field of an unknown type, and a field holding more than `a:rPr`,
   `a:pPr` and `a:t` (as today).

## Not decided here

- **Typing over a field's cached text.** §5.2 keeps the field and replaces its cached result; PowerPoint ends the
  field (P4). Following PowerPoint would turn an edited `3` into plain text. Not in this round's tasks; recorded
  for the decision that follows it.
- What *Insert › Slide Number* writes with the cursor in a text box, a table cell or the notes (unprobed); the
  file forms are P3's.
