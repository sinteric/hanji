# Round 16 candidates: SmartArt in Presentations

A SmartArt graphic (a `p:graphicFrame` whose `a:graphicData` is `dgm:relIds`) is a `<keep kind="diagram"/>`
today: 6 pptx keeps in the corpus ([docs/keep-census.md](../../docs/keep-census.md)), the most of any pptx kind.
The owner's guidance (2026-12-05): hanji's purpose is to let a model handle Office files through text as fully
as it can, so text behind a `<keep/>` is a real cost; SmartArt text should be shown and editable, with new
syntax measured by a fluency round.

| file | where | layout (`dgm:layoutDef uniqueId`) | nodes | levels | paragraphs in a node |
|---|---|---|---:|---:|---|
| `60810.pptx` slide 9 | a content slot | `hProcess9` | 7 | 1 | 1 |
| `60810.pptx` slide 11 | free, `Diagram 1` | `lProcess2` | 3 + 8 | 2 | 1 |
| `60810.pptx` slide 15 | free, `Diagram 2` | `vList5` | 3 + 9 | 2 | 2 at level 1 (`RN/1` · `Ready in …`) |
| `60810.pptx` slide 15 | free, `Diagram 7` | `vList5` | 1 + 3 | 2 | 2 at level 1 |
| `ph-populated-placeholders.pptx` | a SmartArt slot | `AlternatingHexagons` | 3 + 3 | 2 | 1, every node empty |
| `shp-shapes.pptx` | free, `Diagram 7` | `process1` | 3 | 1 | 1 (one node is a single space) |

Every one holds only `doc`, `node`, `pres`, `parTrans` and `sibTrans` points; no `asst`, no connector text, no
third level. Each has its five parts: data, layout, quick style, colours and the drawing cache
(`dsp:drawing`, linked from the data's `dsp:dataModelExt relId`).

## The probes

PowerPoint for Mac 16.115.1, 2026-12-05, by script (`open`, `save … as save as PDF`, `save … as save as Open XML
presentation`), on copies of `shp-shapes.pptx` (`process1`, three nodes). The text in the PDF was read with
`pdftotext`, the layout from the rendered page. Probe files are in the owner's `~/hanji-verify/smartart/`.

- **P1, data only (probed).** A node's `a:t` changed in `data1.xml` only (`shapes[5]` → `DATAONLY`): the slide
  shows `DATAONLY`. PowerPoint lays the graphic out from the data model on open.
- **P2, drawing only (probed).** The same change in `drawing1.xml` only: the slide shows the old `shapes[5]`.
  The drawing cache is not what PowerPoint shows.
- **P3, longer text (probed).** Data and drawing both given a 44-character label: PowerPoint grew every box of
  the process to fit it, as its own layout does.
- **P4, no drawing (probed).** The drawing part, its relationship, its content type and `dsp:dataModelExt`
  removed, a node changed in the data: the slide shows the new text in the full layout.
- **P5, a new node (probed).** A `node` point and one `parOf` connection added in the data (no `pres` points, no
  transitions, no `parTransId` / `sibTransId`), the drawing removed: the slide shows a fourth box with its arrow.
  Saving the file wrote the missing transition and presentation points and a new `drawing1.xml` holding the
  four labels.
- **Unprobed:** a repair prompt cannot be seen through scripting, but each probe opened as a presentation and
  exported without an error. Keynote, Google Slides and LibreOffice draw from the cache when it is there.

## The behaviour (both candidates)

- A graphic is shown when its points are only `doc`, `node`, `pres`, `parTrans` and `sibTrans`, its nodes are at
  most two levels deep, and each node's text is plain paragraphs (runs, no fields, no line breaks). Otherwise it
  stays `<keep kind="diagram"/>`.
- The tag holds, in this order, `id`, `name`, `box` and `layout` (the layout's short name, the last segment of
  its `uniqueId`; shown, never changed). In a slot it follows the slot marker (`::diagram box=…::` or
  `::body box=…::`), as a slot's picture, table or chart does (round 13).
- A node's paragraphs are its text; a node with no text is an empty item.
- Edits: a node's text (a character diff keeps its runs, as a group's shapes do), a node added after or before
  another at the same level, a child added to a level-1 node, a node deleted (its children with it), nodes
  reordered, the box moved or resized, the graphic deleted. A new graphic, a new layout, a third level and
  formatting inside a node are refused with the reason.
- Writing back: the data model is the truth (P1, P2). A text-only edit rewrites the node's `a:t` in the data and
  in the cache shape that shows it (the `dsp:sp` whose `modelId` is the node's `presOf` presentation point), so
  other applications show it too. An edit that adds, deletes or reorders nodes writes the data (a new node gets
  its `parOf` connection with fresh `parTrans` / `sibTrans` points, as PowerPoint writes them, P5) and removes the
  stale cache (P4); PowerPoint lays it out on open and writes a new cache on save.

## The candidates

**A, a block with a list.** Consistent with `<table>…</table>`: the opening tag, one Markdown list item per node,
a two-space indent for a child, `<p/>` between a node's paragraphs (as a shape's text), then `</diagram>`.

```
<diagram id="s3" name="Diagram 2" box="18 52 675 240" layout=vList5>
- RN/1<p/>Ready in the immediate/very short term
  - Likely to be ready to move into the role should it become available immediately
  - There are few, if any, development gaps which are required to be closed.
- R2<p/>Ready in the short term
  - Likely to be ready to move into the role should it become available within the next 2 years
</diagram>
```

**B, one line.** Consistent with `<chart … series="…"/>`: the nodes in one `nodes` attribute, level-1 nodes
separated by `;`, a node's children after a colon separated by `|`, `&#10;` between a node's paragraphs, and `\;`,
`\|`, `\:`, `\\` for those characters in a node's text.

```
<diagram id="s3" name="Diagram 2" box="18 52 675 240" layout=vList5 nodes="RN/1&#10;Ready in the immediate/very short term: Likely to be ready to move into the role should it become available immediately|There are few, if any, development gaps which are required to be closed.; R2&#10;Ready in the short term: Likely to be ready to move into the role should it become available within the next 2 years"/>
```

A's risks are length, the indent and the closing tag. B's risks are escaping (`:` and `;` are common in node
text: `This approach allows us to:`), long lines, and a child list that lands on the wrong parent.
