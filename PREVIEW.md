# Preview support

Hanji previews the bytes its selected revision would export. File-path previews
stay unstored and leave the input file unchanged. `--rev N` selects a stored
revision; a file path is previewed as supplied. All formats below offer HTML,
SVG and PNG. A successful render does not establish the design's native
application fidelity target.

| Input | Native CLI | Portable library | Fidelity and limits |
|---|---|---|---|
| PPTX | `hanji preview deck.pptx --format png --out DIR` | `render_pptx_with_fonts`, `render_pptx_with_resolver`, or `render_document_with_fonts(DocumentKind::Pptx, ...)` | Every slide. Groups retain engine line breaks/origins; ordinary glyphs use the selected drawing font and preserve compatible authored spacing. Rich group runs retain their original font/cluster positioning with a warning. Charts and other advanced visuals can be placeholders or approximations. Rendering diagnostics identify reported omissions. |
| DOCX | `hanji preview report.docx --format svg --out DIR` | `docx::render_with_fonts` or `render_document_with_fonts(DocumentKind::Docx, ...)` | Experimental, every page. Paragraphs, tables, images, headings, sections and headers/footers are exercised by actual files. Word pagination, vertical text, OfficeMath and legacy VML features can differ or be omitted. |
| HWPX | `hanji preview plan.hwpx --format html --out DIR` | `hwpx::render_with_fonts` or `render_document_with_fonts(DocumentKind::Hwpx, ...)`, with feature `hwpx` | Experimental, every page. rhwp supplies source/table geometry, images and controls; Hanji selects drawing fonts and embeds subsets. Substitution does not trigger exact-font reflow. Table overflow/overlap counters are reported; the integration does not have comprehensive diagnostics for every unsupported Hancom control. |
| XLSX/XLSM | `hanji preview book.xlsx --sheet NAME --range A1:H40 --format png --out DIR` | `xlsx::open_xlsx`, then `render_window_with_fonts` / `render_window_with_resolver` | One bounded worksheet window, not printed pages. Cached formula values only. No formula calculation, macros or external-link refresh. Charts, images, conditional formatting and print layout are omitted with diagnostics. |
| Binary HWP | `hanji preview plan.hwp --format html --out DIR` | Convert with `hanji_hwpx::hwp::to_hwpx` (feature `hwp`), then as HWPX | As HWPX: the .hwp is opened as the HWPX rhwp writes for it (DESIGN.md §5.6), so the preview is of what hanji would export. Known by its header, whatever the file is called. |
| HML, legacy DOC/PPT/XLS, ODF | No preview entry point | No document-kind variant | These input formats are outside this preview integration. |

rhwp itself can open HML. Hanji's HWPX adapter requires the ZIP/XML header;
binary HWP reaches it only as the HWPX rhwp converts it to, at the store's
open path.

Output names retain `<doc>-r<rev>-slide-N` for PPTX and use
`<doc>-r<rev>-page-N` for DOCX/HWPX. HTML has one viewer file. The JSON result
retains `slides` for PPTX and adds `pages`; DOCX/HWPX omit `slides`. XLSX names
include the sheet number and canonical window range.

## Library jobs and dependencies

`render_document_with_fonts(kind, document_bytes, &FontOptions)` returns an
owned `DocumentPreview`. It exposes `page_count`, `page_info`, `render_page`,
`html`, `fonts`, `warnings` and `diagnostics`. `render_page` returns an owned
SVG string or PNG buffer and stable page diagnostics. Indexes are zero-based;
PNG DPI must be finite and positive. The native CLI is an adapter over these
library jobs. Existing PPTX entry points remain available.

`page::layout_with_fonts(kind, package_bytes, &FontOptions)` and
`page::layout_revision(engine, text, remainder, &FontOptions)` return an owned
`page::Layout` for PPTX, DOCX and HWPX (HWPX needs the `hwpx` feature):
`page(i)` answers a page as display-list items (placed glyph ids, paths,
PNG/JPEG images, groups), `outline(face, glyph)` a glyph's path and
`advance(face, glyph)` its width, both in em, and the same `fonts`, `warnings`
and `diagnostics` as a preview job. No font is subset for it. DESIGN.md §7 "Pages as a display list" says what it leaves out.

A worksheet can also be read as data, for a caller that draws the grid
itself: `xlsx::open_xlsx`, then `Workbook::shape(sheet)` for the sheet's reach
and its row and column sizes, and `Workbook::cells(sheet, range)` for a
window's cells with their shown text, alignment and look and the merged ranges
that reach into it. `Workbook::texts(sheet, most_bytes)` gives the text of
every cell, for a search. None of them needs a font. What a look leaves out is
in the same `diagnostics` as in a worksheet preview.

The default features are `host-fonts` and `hwpx`. Use
`default-features = false` for PPTX/DOCX/XLSX jobs with caller font bytes and
bundled fallbacks; add `features = ["hwpx"]` for portable HWPX. The byte APIs
do not discover host fonts. Native `Options` can load `--font-dir`,
`HANJI_FONT_DIR` and installed fonts. Korean text needs an appropriate font;
the output reports actual missing characters when one is unavailable.

PPTX/DOCX share one immutable git source for rdocx 0.16.4 and the rpptx /
oxml-layout 0.14.4 family. The pinned `944ce696e90125dc0a14bf76728cf54c74bb423e`
(sinteric/rdocx#22, on main `73894d2`) adds Word header and footer frames and
contextual spacing, PowerPoint placeholder inheritance by type and chart text
defaults to main, which merges upstream S95.4 on top of S95.2, S95.3, S95.11,
S94 (zip 9.0.3), S93 and the chart-legend-omitted layout diagnostic
(sinteric/rdocx#20).
This is a renderer-family update, not an isolated syntax patch. HWPX uses rhwp 0.9.2 from sinteric/rhwp main
(`88a9ca4171d419e3e7daf0d47cc63d0d5fc27c07`, sinteric/rhwp#9, #10 and #11, zip 9.0.4).
`Cargo.toml` records exact revision pins and `Cargo.lock` records the resolved
source. A crate's version alone does not identify these fork patches.

Native and WASM compile/runtime checks have separate purposes. Browser WASM
requires JavaScript glue for wasm-bindgen dependencies and an application
adapter; compilation or a WASI test does not validate browser or Flutter Web
integration. No platform bridge is shipped by this change.
Local release validation uses Rust 1.99.1. The declared crate minimum Rust
versions are retained and were not separately validated by these runs.

## Resource guards and renderer limitations

PPTX/DOCX/HWPX have no product page-count or image-size cap. They retain the
complete layout or SVG pages and fonts in memory. PNG output must fit valid
raster dimensions and available memory. HWPX output preparation obtains every
page from rhwp; it is not incremental. PPTX timing is removed on a preview
copy: previews are static, and animations are not played.

PPTX/DOCX validate font subsets and SVG lowering before output. Their 16 MiB
subset cache is a performance budget: uncached validated subsets are recreated
on demand, without refusing pages. HWPX prepares page and whole-viewer subsets.
DOCX embedded GIFs with a full-canvas first frame are normalized to PNG after
image, page and document decoded-byte checks. SVG, HTML and PNG draw that same
static first frame, including binary transparency. Animated GIFs report
`svg.image-approximation`: animation is not played, and later frames are neither
decoded nor validated. Only the next frame's metadata is inspected to detect
animation. Malformed first frames or unreadable next-frame metadata and first
frames requiring offset/background compositing are omitted with structured
image-loss diagnostics. Source packages, image positions and text stay intact.
PPTX GIF admission remains a separate renderer limitation.

DOCX font discovery includes ordinary text and literal CDATA in `w:t` for
source glyph coverage and run-script selection. Ordinary XML entities are
decoded once. Entity spellings inside CDATA stay literal, and discovery leaves
the source package unchanged. The pinned rdocx run parser now uses XML events
to preserve the same character-data semantics. For example,
`<![CDATA[&amp; &#xAC00;]]>` remains the literal `&amp; &#xAC00;`, without CDATA
delimiters or another entity-decoding pass. A leading U+FEFF remains element
content. A byte-only library regression compares parsed text, page and font
reports, SVG, PNG and HTML against equivalent escaped-text controls while
keeping input bytes intact. These checks do not establish native Word fidelity
or browser/Flutter integration.

A subset failure is a diagnostic; affected text can be missing. The missing
character list shows at most 100 distinct characters, while
`missing_glyphs_total` preserves the full distinct-character count. This is a
report-size limit, not a rendering limit.

XLSX default library budgets are 512 rows, 128 columns, 32,768 cells, 2 MiB of
window text and 16,777,216 PNG pixels. The CLI adds a 64 MiB raw/unpacked
package limit and defaults to the first visible worksheet and `A1:L40`.
Library callers can set budgets explicitly. Budget overruns refuse with a
reason rather than silently truncating. A window cutting a merged cell is
refused with the full merge address. These guards protect sparse-sheet and
raster allocations; removing them does not implement Excel print layout.

XLSX cell indentation is applied for explicit left/right horizontal alignment.
Each level reserves three space advances in the workbook's Normal style font,
identified by built-in style ID 0 through `cellStyleXfs`, including its size and
bold/italic face. This follows the [SpreadsheetML alignment semantics](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.spreadsheet.alignment).
Indentation moves the text origin and reduces the wrapping width; it does not
insert spaces into cell values. Zero indentation and `applyAlignment="0"` retain
the existing layout. Numeric/date and missing-formula overflow indicators still
replace the entire visible value when indentation leaves insufficient space.
Malformed indentation, unresolved Normal font metrics, and indentation for
general, center or unsupported distributed alignment are diagnosed. Missing
Normal records use font 0 or the default font with a diagnostic. Reading order,
bidirectional reordering, rotation, shrink-to-fit and relative indentation remain
unsupported and diagnosed; explicit left/right indentation does not swap sides
for RTL text. Existing cell, text, font-metadata and PNG budgets still apply.

Worksheet font, solid-fill and border colors resolve the workbook's internal
theme relationship, including `srgbClr` and system `lastClr` values. Finite
SpreadsheetML tints adjust HLS luminance for theme and direct RGB colors.
Indexed colors, unavailable or malformed themes, theme color transforms and
invalid tints retain their default-color diagnostics. External themes are not
fetched. These colors do not add chart, conditional-formatting or print support.

Inspect `fonts`, `warnings` and `diagnostics` before relying on a preview.
Diagnostics are nonfatal reported approximations, not a completeness guarantee
for all document features. Missing fonts, engine layout differences and
unsupported controls are renderer/integration work; accepting a format at the
CLI cannot fix their appearance.

## Validation evidence

The local release candidate rendered eight real DOCX/PPTX/XLSX corpus files
and four real HWPX files in all three output formats. Input hashes were checked
before and after. Visual inspection included Korean text, tables, images,
headers/footers, section/page breaks, headings, spacing and reported warnings.
The HWPX set includes an edited document and a newly created Korean plan.

These are actual renders, not fresh native Office comparisons. The connected
Mac's Word automation timed out before opening the temporary fixture, and no
native PDF was produced. The old spike's checked-in measurements remain
historical evidence: DOCX `05` had three native reference pages; the current
candidate renders five. HWPX `28` had seven native reference pages; the current
candidate renders six. The unavailable source PDFs cannot be rescored locally.
Those pagination differences prevent a blanket native-fidelity claim.

DOCX `02` and edited DOCX `07` each restore their formerly omitted GIF picture.
Their five/four pages each retain all three images. Every 96-DPI PNG page exactly
matches a source-only PNG control decoded independently by macOS ImageIO.
SVG geometry and all 218/217 positioned text elements match those controls,
with only encoded image carriers differing. Font reports and embedded font
bytes remain equal, input hashes are unchanged and shaping diagnostics remain.
Owned tests cover DOCX packages, first-frame pixels, transparency, malformed
frames and repeated image/page/document budgets on native, byte-only and WASI.
These checks do not establish native Word fidelity or general animated-image
and partial-frame compositing support.

The monthly-budget XLSX `19` window `A1:H23` preserves its dark theme text,
green accent text and tinted light fills. SVG, 96-DPI PNG and HTML exactly match
an independent control replacing only style theme/tint colors with explicit RGB.
All 60 cell records, window dimensions, 80 positioned text elements apart from
color, font reports and embedded font bytes remain unchanged. Only 34 color
fallback diagnostics disappear. Other styling, clipping, formula-cache and
unsupported-feature diagnostics remain. Owned worksheet regressions cover
relocated/prefixed themes, direct RGB tints, malformed values and external themes.
These controls do not establish native Excel fidelity.

Observed limitations include missing Symbol/Gothic characters in DOCX `04`,
OfficeMath diagnostics in DOCX `05`, an unsupported chart placeholder in
PPTX `12`, and clipping/missing formula caches in XLSX `18`. PPTX `14`, slide
6, now draws the 55/30/15 doughnut wedges in three theme colors and shows
구독, 라이선스 and 서비스 in the chart’s own legend. A real-file regression
checks the curved wedges and category labels separately from the slide’s
manual percentage legend. The legend’s Korean glyph IDs and 7.785-point advances now match its actual
9-point drawing font. Regressions cover mixed Latin/Korean labels, explicit
font/fallback cases and extra word spacing. When a pie or doughnut category
legend does not fit, preview keeps the source bytes unchanged, still draws the
plot, and reports `chart-legend-omitted` through the existing diagnostics
channel plus a warning: "chart too small, legend omitted; enlarge the chart to
show it". Group line breaks/origins remain
engine geometry; rich multilingual clusters retain their original engine font
and positioning when substitution cannot preserve that contract. A coverage-based
Latin fallback restores digits and punctuation in HWPX `24`, reducing its
missing-character count from 17 to three (`U+FF62`, `U+FF63`, `U+FF65`). HWPX
`26` and `28` each retain four missing symbols; `30` has none. The drawing-font
correction preserves rhwp's geometry and page counts. These remaining issues
are acceptance evidence for keeping DOCX/HWPX experimental and addressing
targeted renderer issues next.

An additional DOCX regression exercises nine vertical table-alignment and
page-alignment combinations with tall headers and footers. A vertical (tbRl)
body keeps its written margin band, as rdocx's default does after its Word
16.114 comparison, so the rendered table spans exactly that band even under a
taller header. Hanji no longer turns on the fork's opt-in header/footer
clearance reservation. Continuations retain logical text and objects once.
Six source-owned API cases check the written band on every page, seven-page
overflow with all 4,000 words preserved, and unchanged horizontal output. The
renderer also checks split table cells, numbering, source ranges and cold/warm
equality. Split cells carry percentage spacing to the selected page measure.
An owned fractional landscape case keeps the written 72 to 540 pt band on both
pages, with all body labels preserved.
These checks do not establish native Word fidelity. Existing whole-row
limits for merged, rotated, anchored, nested or exactly clipped cells remain.

DOCX `05` now renders its `#e00` VML text watermarks through the shared renderer.
Three-digit RGB expands by duplicating each digit. The unchanged real input
remains five pages, with SAMPLE on pages one through four and none on page five.
Its SVG, 96-DPI PNG and HTML exactly match a control changing only the three
header colors to `#ee0000`. Ordinary text, coordinates and resolved font bytes
are unchanged, and the OfficeMath and shaping diagnostics remain. An owned
first/default header regression verifies all three output formats on native,
byte-only and WASI paths. This does not establish general VML support or native
Word fidelity.

PPTX `12` retains its default `round2SameRect` rounded corners.
The renderer accepts finite arcs with both radii zero as
point no-ops, preserving the remaining curved corners. An owned byte-input
API regression distinguishes the two curved and two square corners of both
`round2SameRect` and `round2DiagRect` in PNG.
Invalid or single-zero-radius arcs and positive-arc budgets retain their
existing guards. Circular-arrow presets and advanced chart gradients retain
their reported limitations. This does not establish native PowerPoint fidelity.

The real six-page HWPX footnote document `26` reuses clip IDs across pages
with different rectangle geometry. The HTML viewer namespaces page IDs and
local fragment references; a regression checks global ID uniqueness and
resolves each clip back to its page's original rectangle. Standalone SVG/PNG
pages retain their original identifiers and drawing behavior. Browser visual
validation of the combined viewer remains pending: this execution environment
exposes no supported browser preview workflow, and restricted file navigation
has not been bypassed.


## Structured diagnostic and quality contract (v1)

CLI preview JSON adds `quality` beside the existing fields. The existing
`diagnostics[].path` and `message`, warnings, fonts, cell display values and
legacy Rust result/diagnostic structs remain unchanged. Library jobs expose
`Window::quality()`, `hwpx::Preview::quality()` and
`Preview::quality(DocumentKind)` / `DocumentPreview::quality(DocumentKind)`;
supply the same input kind used to construct a PPTX/DOCX job. The legacy page
methods retain their signatures and permissive behavior.

A report has `version: 1`, `source`, `rendering`, `status`, `coverage` and
structured `diagnostics`. Rendering is `ready` for prepared jobs, `rendered`
only after output succeeds, or `refused` in an opt-in strictness refusal.
Quality status is `no-known-issues`, `degraded` or `unsupported-content`.
A successful render can have degraded/unsupported content. `no-known-issues`
means the implemented checks found none; it never certifies native fidelity.
`coverage.complete` is always false in v1. The checked/unchecked lists make
that boundary explicit, including unreported renderer losses and exhaustive
Hancom control detection. No fidelity score is calculated.

Each structured entry retains `path`/`message` and adds a stable `code`,
`severity` (`info`, `warning`, `error`), `source`, `location` and `consequence`.
Location indices are zero-based: `page_index`/`page_indices`, `sheet_index`,
`cell` and `object_path` are present only when source evidence establishes
that location. Missing-font legacy page numbers remain one-based in `fonts`;
the structured report translates them to zero-based indices. Unknown upstream
messages use `renderer.layout-report` or
`preview.diagnostic-unclassified`; arbitrary message keywords are not used to
invent a critical loss or an object location. Consumers must tolerate additional
codes/fields. `quality::DiagnosticCode` documents the code catalogue.

Initial signals include font embedding/character losses and substitutions,
owned SVG omissions/approximations, XLSX numeric overflow/cache states/listed
worksheet features, and HWPX external images/reported table overflow/overlap.
The HWPX checks do not claim comprehensive unsupported-control detection.

Opt-in library strictness is additive:

```rust,ignore
use hanji_preview::{PageFormat, quality::Strictness};
let quality = window.quality();
quality.enforce(Strictness::CriticalLosses)?; // before rendering or writing
let page = window.render(PageFormat::Svg)?;
let report = quality.rendered(); // only after output buffers are produced
```

`CriticalLosses` refuses detected error-severity losses with typed
`QualityRefusal { code: "preview.critical-loss-refused", quality }`.
Font substitutions, approximation/opaque upstream warnings and experimental
status alone do not refuse. Default `AllowKnownLosses` preserves behavior.
Strictness is not proof of complete detection. Package/window/raster budget
and invalid-input errors keep their existing Result/CLI error contract; they
never produce a successful rendered report. No CLI strictness flag is added
in this initial API slice.

## XLSX numeric overflow and complete values

Numeric values (including inherited currency/percent/scientific/date formats)
and ISO date cells are drawn completely or replaced as a whole with a visible
`#` overflow indicator. A stored wrap style cannot expose only part of a
number. The indicator fits actual font ink bounds; tiny visible cells retain
an indicator rather than readable numeric fragments. If the drawing font lacks
the marker, a vector cross supplies an unambiguous fallback. Hidden zero-size
rows/columns remain hidden.

Missing formula caches retain `#UNEVALUATED` and `formula_result: "missing"`,
unless the caller asks `Workbook::compute_missing` for their values first;
a narrow uncached marker uses `?`, separately from numeric overflow. A cached
zero remains `0`, with its existing unverified/possibly-stale cache state.
`xlsx.numeric-overflow` and `xlsx.formula-cache-missing` have distinct codes
and consequences. Overflow retains the complete `cells[].display`; SVG title/
description metadata and an accessible HTML “Complete cell values” table also
retain the original value/cache state. PNG paints the same indicator layout;
its machine result retains complete cell values. XML-invalid characters are replaced with U+FFFD in XML/HTML and reported;
the machine cell display remains unchanged. The source workbook is not
modified, widths are not silently expanded, and formulas are not calculated.

## Character coverage and available fallback faces

`FontResolver::resolve_font_for_text` is an additive method. Existing custom
resolvers retain their `resolve_font` behavior through its default implementation.
The built-in resolver checks every visible character against the selected face,
keeps a complete requested face/style, and otherwise selects a complete available
face. It does not trade one missing character for another. Supplied, embedded,
system and bundled font sources remain distinct; no new fonts are distributed.
Some bundled Noto faces are deliberately small fixture subsets, not full families.

Worksheet face caches check each later cell's repertoire before reuse. HWPX
selection checks the complete repertoire of each font/script/style request while
preserving rhwp's page and text geometry. DOCX supplies available supplemental
faces to rdocx when source characters are absent from its current font inputs;
rdocx continues to own shaping, source spans and pagination. DOCX's supplemental
substitution entries name the engine fallback family, which does not establish
the original Word run's authored typeface.

Generic LastResort cmap entries are not proof of character support. The resolver
excludes fonts with OpenType `head.flags` bit 14, as defined in the
[OpenType specification](https://learn.microsoft.com/en-us/typography/opentype/spec/head).
If an older custom resolver explicitly returns such a face, the job reports
`font.generic-symbols` and missing usable glyphs; critical-loss strictness refuses.
Private-use symbols are not rescued by scanning unrelated font families.

One DOCX legacy encoding bridge is independently verified: an explicit Symbol
numbering bullet `U+F0B7` with Symbol charset `02`. If the selected physical
Symbol face lacks that Unicode entry, but its Macintosh encoding `0xB7` and
Unicode `U+2022` point to the same real glyph named `bullet`, the preview font
receives a `U+F0B7` cmap alias to that glyph. Original text, outlines and metrics
are retained; no document character is replaced. The full-repertoire Unicode
subtable preserves existing mappings and the original subtables are retained.
The [OpenType encoding description](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap#windows-platform-platform-id--3)
and [Adobe Symbol mapping](https://www.unicode.org/Public/MAPPINGS/VENDORS/ADOBE/symbol.txt)
explain the legacy code. A family name alone, a missing face, a conflicting
mapping or other private-use text does not activate this bridge. This does not
implement general symbol-font encoding or certify native Word layout.

On the connected Mac's existing fonts, the targeted synthetic XLSX has zero
missing characters after previously missing ten ASCII characters. HWPX `24`,
`26` and `28` also have zero reported/embedded missing characters after previously
missing three/four/four. DOCX `04` recovers its Gothic and CJK characters. S92
may substitute an uncovered Symbol numbering bullet as `U+2022`; Hanji's cmap
alias still requires the verified bridge above, and other private-use text
remains missing.
Input hashes, drawn character
counts and page enumeration are preserved. This is character-coverage evidence,
not a native Office/Hancom visual approval or a golden update. Other font
environments can still have genuine unavailable characters; structured diagnostics
and the experimental/native-fidelity boundary remain in force.
