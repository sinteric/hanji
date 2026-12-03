# Round 8 candidates: pictures in Documents (docx, hwpx)

Pictures are the `<keep/>` most widespread across Documents ([docs/keep-census.md](../../docs/keep-census.md), 2026-12-03): 9 in docx
and 9 in hwpx, in 11 of the 29 docx and hwpx corpus files, in the reports and government documents people
edit. A Presentation already has a `<picture/>` line (DESIGN.md §5.3); a Document has no image syntax
(§5.2, "Text boxes"). This file shows the candidates on the corpus pictures. A fluency test decides
between them (rule 2, §6); the kit is this folder ([README.md](README.md)). The owner approved the
candidates and the decisions on 2026-12-03.

Since 2026-12-03 a Document is not converted to its other format (§5.5), so each format only has to hold
its own pictures. The syntax is still one for both, as everything else in the Document text is.

**Rule for every behaviour below: do what Word does for a docx and what Hancom does for an hwpx.** Where
the two differ, each format follows its own application. What has not been checked in the application yet
is marked *to verify* and goes on the Office check kit's list (`validation/office-kit`).

## What the corpus holds

| file | picture | size (pt) | placement | alt as stored |
|---|---|---|---|---|
| korean-report.docx | 조직도, `media/image1.png` | 113.4 × 56.7 | inline | 조직도, 상자 5개 |
| sample-docx.docx | 3 pictures, jpeg / gif / png | 255.0 × 186.0, 221.2 × 430.9, 337.5 × 263.2 | inline | a file path or URL |
| docx4j-tables.docx | logo, `media/image1.png` | 171.0 × 101.4 | inline | a file path |
| fdo76098, loadAndSave, testWORD_2006ml, form_footnotes .docx | one each | 41.2 – 288.0 wide | inline | none, or "Badge Tick1 with solid fill" |
| fdi-2025q2, field-multipara-clickhere ×2, hy-002, issue1948 ×2 .hwpx | 6 | 56.7 × 56.7 – 112.5 × 29.7 | as a character (`treatAsChar="1"`) | Hancom's "그림입니다. 원본 그림의 이름: …", or none |
| hy-002, mel-001, tb-img-03 .hwpx | 3 | 481.9 × 43.3, 481.9 × 699.1, 203.1 × 166.5 | floating (top and bottom) | Hancom's |

Every docx picture is inline (`wp:inline`). None is cropped. Staying `<keep/>`: charts, shapes, groups, VML
(`w:pict`), and the hwpx `rect` filled with a picture.

## The candidates

Both put the picture where it is anchored (alone on its line, in a paragraph's text, or in a table cell), and
carry the same values:

- `src`: the image part, named from the document's folder as a Presentation names it: docx
  `word/media/image1.png` is `media/image1.png`; hwpx `BinData/image1.png` is `BinData/image1.png`. A new picture
  from a file the host hands over is named by that file's name.
- `width` and `height`: the size in points, at most one decimal, written as every Document length is (`12pt`,
  guide.md "Formatting"). Both or neither; a new picture without them gets its image's own size (decision 5).
  Left as shown, the stored EMU / HWPUNIT is kept exactly (the keep rule of `box`, §5.3).
- `alt`: the alternative text as stored (docx `descr`, hwpx `hp:shapeComment`); a line break is `&#10;`.
  Left out when there is none.

No `id`: a Document's comments, notes and text boxes carry none, and the picture's XML stays anchored the same
way. Nothing to invent when adding one, and nothing to copy wrong. A picture moved to another paragraph keeps
its XML (*checked in Hancom for Mac, probe H3:* a cut and paste kept every place, size and wrap value; Hancom
gave the pasted picture a new `id` and `instid`, which hanji need not do for a move, as nothing else is
pasted).

**A.** A tag, like a Presentation picture:

```
아래 표는 지점별 매출을 정리한 것이다.

<picture src="media/image1.png" width="113.4pt" height="56.7pt" alt="조직도, 상자 5개"/> {align=center}

수도권 매출은 <picture src="media/image2.png" width="9pt" height="9pt"/> 전년 대비 12% 늘었다.
```

**B.** A Markdown image with its size in braces right after it, which is Pandoc's image form. A Document
already puts properties in braces: `[text]{size=14pt}` for a stretch of text, and `{…}` at the end of a line
for a paragraph.

```
아래 표는 지점별 매출을 정리한 것이다.

![조직도, 상자 5개](media/image1.png){width=113.4pt height=56.7pt} {align=center}

수도권 매출은 ![](media/image2.png){width=9pt height=9pt} 전년 대비 12% 늘었다.
```

The braces after the image are the picture's and the braces after a space are the paragraph's.

**Result:** B ([RESULTS.md](RESULTS.md): both 144/144, B 15% shorter). **Expected:** B. Models write Markdown images by habit, and round 7's `databar` showed that habit wins:
models wrote `min=` / `fill=` even when the file used other names. B also follows the Document's rule of using
Markdown where Markdown has the thing (footnotes, emphasis). Its risks are the braces: a model may drop them
when adding a picture, put a space before them (which makes them the paragraph's), or write `size=`. A's risk
is the reverse: a model asked to add a picture writes `![…](…)` by habit. The test measures both: reads, writes,
and edits that add, move, resize, re-alt and delete a picture ([README.md](README.md)).

## What a model may do, under either

- Change `src` (another image of the package, or a host file, as a Presentation's new picture takes one),
  `width` / `height` and `alt`. Each changed value is written into its own XML only (`a:blip r:embed` /
  `hc:img binaryItemIDRef`; `wp:extent` and `a:ext` / `hp:sz`, `hp:curSz` and the scale of
  `hp:renderingInfo`; `descr` / `hp:shapeComment`), the rest kept.
- Move a picture within or across paragraphs, and delete it.
- Add a picture.

## Decisions, each as the application behaves

1. **Floating hwpx pictures: shown, like the others.** In Hancom a floating picture belongs to the paragraph
   it is anchored to, and moves with it; its offsets are from that anchor (`vertRelTo="PARA"` in all three).
   So it is shown at its anchor, its place and wrap kept as stored and not shown, and moving the picture moves
   the anchor, as cutting and pasting it in Hancom does. *Checked in Hancom for Mac (probe H3):* the strip cut
   from the bottom of page 2 and pasted at the start of a paragraph went into that paragraph's run, at the
   cursor, with `hp:pos` (`vertRelTo="PARA"`, offsets 0), `hp:sz`, `textWrap` and `zOrder` unchanged. It was
   inside a text box (`hp:rect` with text), so a picture in a text box's paragraphs is shown there too; the
   paragraph it left stayed, empty.
2. **Alt text: what the file stores, shown as stored.** Word's Alt Text pane shows `descr` as it is, a file
   path included; Hancom's object properties show `hp:shapeComment` (개체 설명문) as it is, its automatic
   "그림입니다. …" included. A new picture gets what the application gives one: Hancom writes that automatic
   comment ("그림입니다.", "원본 그림의 이름: name", "원본 그림의 크기: 가로 W pixel, 세로 H pixel"; *to verify*
   the exact form on insert) unless `alt` is given; Word writes no `descr` unless `alt` is given.
   *Checked in Word for Mac 16 (probes W2, W3):* the Alt Text pane shows a stored file path as it is; a picture
   inserted from a file gets no `descr` (Word offers "대체 텍스트 생성" but does not run it).
3. **Size: both numbers, and the aspect lock as the application keeps it.** A Word picture locks its aspect
   ratio (`a:picLocks noChangeAspect="1"`, on by default): Word's Size dialog changes the height when the
   width changes. hanji cannot change a number the model wrote (the text must read back as written,
   PutGet), so a size that breaks a locked ratio is refused, with the size that keeps it in the message
   (`this picture keeps its aspect ratio, as Word does: width="200pt" height="100pt"`). An unlocked picture takes any size.
   Every docx picture in the corpus is locked. *Checked in Word for Mac 16 (2026-12-03, probe W1):* Word keeps
   the picture's **current** ratio, not the image's: a 2:1 picture set to 4 in wide became 4 × 2 in, and a
   picture stretched to 1:1 became 4 × 4 in (its scale 96 % wide, 192 % high). Word wrote the same EMU into
   `wp:extent` and `a:ext`. So the size that keeps the ratio is computed from the picture's size as stored.
   Hancom's 크기 고정 (`hp:sz protect="1"`) refuses a size change, as Hancom does; any other hwpx picture
   takes the size as written. *Checked in Hancom for Mac (probe H1):* there is no ratio option, and width
   71.63 → 100 mm left the height at 58.74 mm. Hancom wrote `hp:sz` as given, the scale as `sz / orgSz` to
   six decimals (`0.652532`), `hp:curSz` as `orgSz × scale` cut to a whole number (28345; the unchanged height
   was rewritten 16652 → 16651 the same way) and `rotationInfo` `centerX` / `centerY` as half of `curSz`,
   rounded. hanji writes them the same way. Hancom's 개체 설명문 is not in the Mac properties sidebar; the file
   kept `hp:shapeComment` as it was.
4. **Crop: kept.** Both applications keep a picture's crop when it is resized or moved. A cropped picture is
   shown like any other, its crop kept as stored and not shown; changing the crop is not offered yet.
5. **A new picture goes where it is written, in the line, and keeps its image's ratio** (owner's decision,
   2026-12-03). docx: `wp:inline`, as Word inserts at the cursor. hwpx: as a character (글자처럼 취급,
   `treatAsChar="1"`), as 6 of the 9 corpus hwpx pictures are; Hancom for Mac's click-to-place (probe H2:
   floating, placed from the page where clicked) has no counterpart in text.
   - Without `width` and `height`: the image's own size, at its stored DPI or else 96 px per inch (Hancom's, probe H2;
     Windows Word's, *to verify*; Word for Mac used 144), shrunk to the text width where it lands (the
     column, or the table cell) if wider, keeping its ratio. The text read back shows the size, as it shows
     the ids and names the export gives a new Presentation object.
   - With them: it must keep the image's ratio, within the rounding of one decimal; another is refused with
     the size that keeps it (`a new picture keeps its image's ratio: width="200pt" height="100pt"`). A picture once added
     then follows decision 3 like any other.
   - *Checked in Word for Mac 16 (probe W2):* `wp:inline` with zero distances; `wp:docPr` a large random id
     (`1555150109`) and the UI language's name (`그림 1`; `pic:cNvPr` `그림 1555150109`); `noChangeAspect="1"`
     on `a:graphicFrameLocks` only; and an image with the same bytes as one already in the package **reuses
     that part** (the new picture pointed at `media/image1.png`, no new part).
   - *To verify in Hancom:* the automatic 개체 설명문 of a new picture (`H-insert.hwpx`), and whether Hancom
     shrinks an image wider than the text.
6. **Deleting the last use of an image removes the image**, as both applications do on save
   (the relationship and part in a docx; the manifest item and `BinData` file in an hwpx). *Checked in Word
   for Mac 16 (probe W4):* deleting Picture D dropped `media/image2.png` and its relationship; the paragraph
   that held it stayed. *Checked in Hancom for Mac (probe H4):* deleting the logo dropped `BinData/image1.jpg`
   and its `content.hpf` item; the paragraph that held it (`광`) stayed. Hancom also renumbered the image left
   (`image2.bmp` → `image1.bmp`, its item and `binaryItemIDRef` with it) on save. hanji does not: the names
   are the `src` the text shows, and renaming them would change pictures the model did not touch.
