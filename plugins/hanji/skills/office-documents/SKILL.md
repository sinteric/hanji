---
name: office-documents
description: Read, edit, fill or create Word, PowerPoint, Excel and Hancom files (.docx, .pptx, .xlsx, .hwpx) with the hanji command line, keeping their formatting, pictures and comments. Use when the person asks to summarise, review, change, translate, fill in or produce an office file, or when a task's input or output is one.
---

# Office files with hanji

The `hanji` command turns an office file into text you can read and edit
exactly; everything the text does not show (layout, formatting, pictures,
comments) is kept and put back on export. This skill is the workflow around
its commands.

Formats: `.docx`, `.pptx`, `.xlsx`, `.hwpx`. A `.hwp` (HWP 5.0), `.doc`,
`.ppt` or `.xls` file is not supported: ask the person to save it as the
newer format first, rather than converting it another way.

## Running it

Run hanji through this skill's launcher, `scripts/hanji` in the directory
that holds this `SKILL.md`:

```sh
sh "${CLAUDE_SKILL_DIR}/scripts/hanji" guide
```

Claude Code fills in `${CLAUDE_SKILL_DIR}`. If you see the variable's name
instead of a path, put the absolute path of this file's directory in its
place. Below, `hanji` stands for that whole command. The launcher runs a
`hanji` on `PATH` if there is one; otherwise its first run downloads the
release binary for this machine (a few seconds; it says so on stderr), and
later runs start at once.

- Run `hanji guide` once before the first edit: it prints the format (front
  matter, styles, tables, slides, spreadsheet operations). Follow it.
- Add `--json` to any command (before or after the subcommand) for
  machine-readable output: `doc_id`, `revision`, the `report`, and
  `{"error": …}` on a refusal. For `read`, plain output is easier to copy
  `old` from: the text alone is on stdout, the revision, line range, outline
  and where to read on are on stderr.
- Give every file path as an absolute path.
- Run every command from the same working directory, the project's.
  Documents and their revisions are kept in `.hanji/` there (or in
  `$HANJI_STORE`, or `--store DIR`); `hanji list` shows them. `.hanji/` is
  hanji's working store, not part of the person's project: do not commit it.
- Pass text and JSON through files or stdin, never as shell-quoted
  arguments: write it to a file with your file-writing tool and give the
  path, or use a quoted heredoc (`<<'HANJI'`) with `-` for stdin. Markers,
  quotes, `$`, backslashes and line breaks then arrive exactly.

## Workflow

1. `hanji --json open /abs/file.docx`, or `hanji --json new document`
   (`presentation`, `spreadsheet`; `--format hwpx`, `--template
   /abs/template.docx`). Note the `doc_id`. Tell the person what
   `report.neutralised` lists (macros, remote content, embedded objects:
   removed) and what `report.surfaced` lists (comments, hidden text, tracked
   deletions, author metadata).
2. `hanji read DOC` before every edit, and note the revision it reports.
   Large files come in parts: follow the outline and `read on:`, and read by
   `--lines 120:180`, `--section "heading text"` or `--slides 3:5`. For a
   spreadsheet, read the structure, then a row window: `--table Sales --rows
   2:101`, or `--sheet 매출 --range A1:F50`.
3. Change it, always against the revision you read (`--rev N`):
   - small changes: `hanji edit DOC --rev N --edits /abs/edits.json`, a JSON
     list of `{"old": …, "new": …}` applied in order (or `--edits -` with the
     list on stdin; `--old-file` and `--new-file` for one edit). Copy each
     `old` exactly from the read, and make it unique in the text the edits
     before it leave; the text is checked once, after the last edit;
   - large changes or a new document: `hanji write DOC --rev N
     /abs/text.md` (or `-` for stdin), the whole text;
   - spreadsheet cells: `hanji ops DOC --rev N /abs/ops.json`, range
     operations only.
   Check a large text first with `hanji validate /abs/text.md --doc DOC`.
   If the result says the text was stored in canonical form, read again
   before the next edit.
4. A refusal changes nothing, exits with status 1 and says why (line,
   column, the allowed names, or how often `old` occurs). Fix that and retry;
   never resend it unchanged. If the revision is stale, read again.
5. For a presentation, check the look: `hanji preview DOC --format png --out
   /abs/scratch/dir` writes one PNG per slide (`<doc>-r<rev>-slide-<n>.png`)
   and says which fonts it substituted. Open the slides you need with your
   file or image reader. Without `--out` the files go next to the original,
   so pass a scratch directory. Mention substituted fonts that change the
   look.
   For a Word or HWPX document, the same command writes one PNG per page
   (`<doc>-r<rev>-page-<n>.png`). These page renderers are experimental:
   inspect tables, page breaks, headers/footers and any rendering diagnostics;
   do not treat a successful render as native Word/Hancom fidelity.
   For a spreadsheet, `hanji preview DOC --sheet NAME --range A1:H40
   --format png --out /abs/scratch/dir` writes one bounded worksheet window.
   `--sheet-index N` is 1-based; the default is the first visible worksheet
   and A1:L40. File paths are accepted and stay unstored. Formula results are
   stored caches only; missing caches show #UNEVALUATED. Use `--json` for
   cell cache status, fonts and unsupported-feature diagnostics. A range
   cutting a merged cell is refused with the complete merge address. Mention
   omitted charts, images, conditional formatting and print layout when those
   diagnostics occur.
6. `hanji export DOC /abs/out.docx` to a path the person chose, next to the
   original unless they said otherwise; do not overwrite the original
   without asking. If export is refused over surfaced items (comments,
   hidden text, tracked deletions, metadata), show them and export again
   with `--acknowledge-surfaced` only once the person agrees. For a Word
   file a person will review, offer `--tracked-changes`. A document exports
   in its own format only: hanji does not turn a Word file into a Hancom one
   or the reverse. Keep the revision printed by export for a later
   re-import.
7. If the person edits the exported file in Office or Hancom and wants you to
   continue, run `hanji reimport DOC /abs/edited.docx --base-rev N`, using that
   export's revision, and read again. A newer committed revision causes a
   refusal: reconcile the file with a fresh export; do not substitute the
   current revision to bypass the check. Use `--replace-head` only for a
   deliberate replacement of the current text and remainder. Already
   committed changes are not merged; only pending text edits submitted after
   re-import can be rebased.

`hanji history DOC` lists the revisions and `hanji diff DOC 1 4` diffs any
two of them: use them to show the person what changed.

## Leave alone

`<keep …/>` lines stand for charts, footnotes and other objects the text does
not model. Keep them as they are; you may move a line or delete it when the
person asks, never write a new one.

In a `.docx` or `.hwpx`, a picture is `![alt](media/image1.png){width=113.4pt
height=56.7pt}`: change its alt text, its size or its image (another of the
file's images, by `src`), move it, or delete it. A new picture uses an image
the file already has; `hanji guide` has the rules.

In a `.pptx`, a table is `<table id name box cols style look>`, its rows as a
pipe table, then `</table>`: edit its cells, rows, columns, merges, style and
style options; a new table has no id or name. `hanji guide` has the rules.

In a `.pptx`, a chart is one line holding its data, `<chart id name box
type=column title="…" categories="1분기|2분기" series="매출: 1.2|2.1; 비용: 1.8|2.0"/>`:
change a value, add or delete a category or a series (a name and one value per
category), change its type or title, move it; a new chart has no id or name.
`hanji guide` has the rules.

In a `.pptx`, a picture, table or chart filling a slot of the layout is its
slot's marker with the box, then the object's line with no id, name or box:
`::picture box="36 126 648 360"::` then `<picture src="media/image2.png"
alt="지도"/>`. Edit it as a free one, move it with the marker's box, write a
bare marker and a line into an empty slot to fill it, or delete both lines to
empty the slot. A slot holds its text or one object, never both.

In a `.pptx`, a SmartArt graphic is a `<diagram id name box layout=vList5>`
block, one `- text` line per node (a child two spaces in, `<p/>` between a
node's paragraphs, a bare `-` for an empty node), then `</diagram>`: edit,
add, delete or reorder its nodes, move it or delete it. Node text is plain,
at most two levels, and the layout stays; a new graphic is made in
PowerPoint. In a slot it is the marker, then `<diagram layout=…>` with no id,
name or box. `hanji guide` has the rules.

In a `.pptx`, a slide number or a date PowerPoint fills in is
`<field type=slidenum/>` or `<field type=datetime1/>` (`datetime1` …
`datetime13`, `datetime`, `datetimeFigureOut`) where it stands: `::number::`
then `<field type=slidenum/>`, or `페이지 <field type=slidenum/> / 12` in a
shape, a table cell or the notes. Write the tag to add one, delete it to
remove the field, change `type` to change what it shows: another date form is
another type (`datetime4` shows 2026년 12월 5일), never typed text. A field whose number
or date shows as text stays a field while its text is left as it is; typing
over that text makes it plain text, as in PowerPoint. `hanji guide` has the
rules.

In a `.xlsx`, a chart is one line naming its cells, `<chart name="차트 1"
anchor="H5:M20" type=column title="…" categories=매출!$B$4:$B$18
series="매출!D3: 매출!$D$4:$D$18"/>`: change its ranges, add or delete a
series, change its type or title, move or rename it, or write a new one. Its
values are the cells: change them with range operations. `hanji guide` has the
rules.

In a `.xlsx`, a picture is one line, `<picture name="그림 1" anchor="E9:G14"
src="media/image1.png" alt="…"/>` (with `crop` and `mask` when it has them):
move, resize or rename it, change its alt text, crop or mask, give it another
of the file's images (`src`), delete it, or write a new one. `src` is always
one of the file's images, never a path or a web address. `hanji guide` has the
rules.

In a `.docx`, a line drawn on the page is `<line/>` where its run is: move
it or delete it (deleting is reported); one cannot be added or changed.

In a `.docx`, a chart alone in its paragraph is a line of its own,
`<chart width=432pt height=252pt type=pie title="…" categories="1분기|2분기"
series="매출: 8.2|3.2"/>`: change its data, type, title or size as a slide
chart's, move or delete its line, or write a new line (leave the size out for
Word's) to add one. `hanji guide` has the rules.

In a `.docx`, a form field is `<field name="Text1">value</field>`, a check box
`<field name="Check1" type=checkbox checked/>`: fill it in by changing only
its value (or `checked`); its name, limits and options stay as read. Word's
content controls are fields too: a date picker
`<field type=date format="M/d/yyyy">4/16/2013</field>` takes a date written in
its format, an empty `<field options="…"></field>` one of its options, and
`<field name="Author">…</field>` the document property it shows (every field
of that property takes the same value).

In a `.docx`, a Word equation is LaTeX between two `$` where it stands:
`근의 공식은 $x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$ 이다.` Alone in its paragraph
it is a display equation, inside a sentence an inline one. Edit its LaTeX,
move it, delete it with its `$`, or write a new one; money beside an equation
is written `\$12`. A brace with cases, aligned lines, an equation number or a
colour is refused, and an equation holding one stays a `<keep kind="math"/>`.
`hanji guide` has the commands.

In an `.hwpx`, an edit box, check box or combo box (양식 개체) is the same
`<field …>`, filled in the same way; push buttons and radio buttons stay
placeholders.

## If the launcher fails

The launcher says on stderr, in one line, what failed and how to fix it.
Show that line to the person as it is, and do not work around it. Most often
the first run could not download the binary. For HTTP 404, the plugin's
release or the requested asset is unavailable: use a matching source
checkout with `HANJI_BIN` as described in the plugin README, or a plugin
version with published release assets. For connection failures, the network
may be off (Codex's default sandbox) or the release host blocked. If your
tool can rerun a command with network access, ask the person and rerun it
once that way; otherwise the fixes are theirs: allow github.com and
release-assets.githubusercontent.com, set `HANJI_BIN` to a `hanji` binary,
or install hanji on `PATH` (`cargo install --locked --git
https://github.com/sinteric/hanji hanji-cli`).

Point the person to https://github.com/sinteric/hanji/tree/main/plugins/hanji
for details. Do not fall back to unzipping and rewriting the XML yourself.
