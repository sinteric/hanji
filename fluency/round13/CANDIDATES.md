# Round 13 candidates: pictures, tables and charts in a Presentation's slots

A layout placeholder filled with a picture, a table or a chart (a `p:pic` or `p:graphicFrame` carrying
`p:nvPr/p:ph`) is still its slot's marker holding a `<keep/>` (§5.3, Slots: "A placeholder filled with a picture,
chart or table is its slot's text"), while the same objects outside a slot are `<picture …/>`, `<table …>…</table>`
and `<chart …/>` lines (rounds 5–6, 9, 11). In the corpus that is 6 of the 22 pptx keeps
([docs/keep-census.md](../../docs/keep-census.md), 2026-12-05): `ph-populated-placeholders` (a picture, a clip
art picture, a table and a chart), `layouts` (a picture) and `o09_Performance_typical` (a clip art picture). A
SmartArt filling a slot stays a `<keep kind="diagram"/>`. The owner approved these two candidates on 2026-12-05:
A puts the object's line in its slot, B writes the object as a free one that names its slot. This file shows
them; the kit is this folder.

**Rule for every behaviour below: do what PowerPoint does.** The probes (P1–P3) ran in PowerPoint for Mac 16
(16.115.1) on 2026-12-05 through its scripting interface (`make new picture`, `make new shape table`, `delete`),
on new decks of PowerPoint's default template and on a copy of `ph-populated-placeholders.pptx`, with a 400 × 300
PNG. What the scripting interface cannot do is marked *unprobed*, with what the OOXML schema and the corpus show
instead.

## What the corpus holds

| file | slot | object | its box | name, alt text |
|---|---|---|---|---|
| `ph-populated-placeholders` | `picture` (`type="pic"`) | `p:pic`, `srcRect t/b 23715` | none stored (the layout's) | `Picture Placeholder 2`, `monty-truth.png` |
| `ph-populated-placeholders` | `clipart` (`type="clipArt"`) | `p:pic`, `srcRect l/r 23333` | none stored | `ClipArt Placeholder 2`, `python-powered.png` |
| `ph-populated-placeholders` | `table` (`type="tbl"`) | `p:graphicFrame`, 3 × 2, Medium Style 2 - Accent 1 | `p:xfrm` (the slot's place, its own height) | `Table Placeholder 2` |
| `ph-populated-placeholders` | `chart` (`type="chart"`) | `p:graphicFrame`, `c:chart r:id` | `p:xfrm` (the slot's box) | `Chart Placeholder 2` |
| `layouts` | `picture` (`type="pic"`) | `p:pic`, `srcRect t/b 9091` | none stored | `Picture Placeholder 4` |
| `o09_Performance_typical` | `clipart` (`type="clipArt"`) | `p:pic`, an empty `srcRect` | `a:xfrm` (its own) | `Picture 5`, a file path |

Every picture keeps `p:ph` with the layout placeholder's type and index and `a:picLocks noGrp="1"`; three of the
four store no `a:xfrm` and are cropped to fill the slot; `o09`'s clip art stores its own. A graphic frame always
stores its `p:xfrm` (the schema requires one).

## The probes

- **P1, a picture into an empty slot (probed).**
  - *Content placeholder* (Title and Content, `<p:ph idx="1"/>`): the picture took the placeholder's place in the
    shape tree, a `p:pic` keeping `<p:ph idx="1"/>`, with `a:picLocks noGrp="1"`, a new id and the placeholder's
    kind of name in the interface's language (`내용 개체 틀 6`, Content Placeholder 6), its own `a:xfrm`: the image
    at its own size (200 × 150 pt) centred in the slot's box (`380 240 200 150` in `66 144 828 343`), no
    `a:prstGeom`, no `descr`.
  - *Picture placeholder* (Picture with Caption, `<p:ph type="pic" idx="1"/>`): a `p:pic` in the placeholder's
    place keeping its `p:ph`, named `그림 개체 틀 8` (Picture Placeholder 8), with an empty `p:spPr` (the layout's
    box) and the image cropped to fill it, `<a:srcRect l="2508" r="2508"/>`, its aspect kept.
  - *Which slot takes it:* a content placeholder and a picture placeholder do. A text placeholder
    (`type="body"`, Title and Text), a chart placeholder (`type="chart"`) and a table placeholder (`type="tbl"`)
    do not: the picture went on the slide as a free picture (`그림 5`, no `p:ph`, `prstGeom rect`) and the
    placeholder stayed empty. On a slide whose one content placeholder was filled, a second picture went free; on
    Two Content, the first picture filled `left`, the second `right`, the third went free.
- **P2, deleting it (probed).** Deleting the picture gave the slot's empty placeholder back: a `p:sp` with the
  same `p:ph` (`idx="1"`; `type="pic" idx="1"`), a new id and name (`내용 개체 틀 8`; `그림 개체 틀 10`), an empty
  `p:spPr` (the layout's box, though the content placeholder's picture had its own `a:xfrm`), an empty text body
  (`<a:p><a:endParaRPr/></a:p>`) for the content placeholder and none for the picture placeholder. The placeholder
  went at the end of the shape tree (on top), not where the picture was. The image part and its relationship went,
  as no other picture used them. Nothing is latent: an empty placeholder is not shown in the text (§5.3).
- **P3, a table and a chart (table probed, chart unprobed).**
  - *Table (probed):* `make new shape table` on a slide with an empty content placeholder filled it: a
    `p:graphicFrame` keeping `<p:ph idx="1"/>`, with `a:graphicFrameLocks noGrp="1"`, named `내용 개체 틀 5`, its
    own `p:xfrm`, the deck's default style (Medium Style 2 - Accent 1, `firstRow`, `bandRow`). A table placeholder
    (`type="tbl"`) took a table (`표 개체 틀 4`, `p:ph type="tbl" … idx="10"`); a picture placeholder did not (a
    free `표 4`). Deleting the table gave the empty placeholder back as P2 did (`내용 개체 틀 7`, empty `p:spPr`,
    an empty text body). The frame the script made sits 25 pt from the corner with rows of `h="0"`, the scripting
    interface's own geometry: *unprobed* is where *Insert › Table* puts a table in a slot (the corpus table frame
    sits at the slot's place, its width the slot's and its height its rows').
  - *Chart (unprobed):* PowerPoint for Mac's dictionary has no chart class or command, and *Insert › Chart* is
    reached only through the menus (UI scripting, not used). From the schema and the corpus: a chart in a slot is
    a `p:graphicFrame` keeping `p:ph` (`type="chart"`, or none for a content placeholder), with
    `a:graphicFrameLocks noGrp="1"`, its own `p:xfrm` (the slot's box in the corpus) and `c:chart r:id` to its
    chart part, which is the free chart's (§5.3, Charts). Deleting it is expected to give the placeholder back as
    P2 does; *to verify*.

## Both candidates

- **The object is shown** wherever it is in z-order, as a slot's object always was, with the attributes of its
  free form (§5.3): a picture's `src`, `crop`, `mask`, `alt`; a table's `cols`, `style`, `look` and rows; a chart's
  `type`, `title`, `categories` and `series`. Its box is always shown: its own `a:xfrm` / `p:xfrm`, else the
  layout's (a picture placeholder's picture). The rules of each kind are the free object's, unchanged.
- **Slot names** are today's (§5.3): `body` (a content or a text placeholder), `left`, `right`, `body2`, `picture`,
  `picture2`, `chart`, `table`, `clipart`, `media`, ….

**A.** The slot holds the object's line. The slot's box stays on its marker, as for every slot; the line has no
id, name or box:

```
::picture box="408 78 486 384"::
<picture src="media/image2.png" crop="0 6.2 0 6.2" alt="지도"/>

::table box="486 144 408 120"::
<table cols="204 204" style="Medium Style 2 - Accent 1" look="header-row banded-rows">
| 공장 | 가동률 |
|---|---|
| 평택 | 92% |
</table>

::chart box="66 144 828 343"::
<chart type=column title="분기별 매출" categories="1분기|2분기" series="국내: 12.4|13.1"/>
```

**B.** The object is a free object's line naming its slot. No marker is written for that slot; `slot=` follows
`name`:

```
<picture id="s5" name="Picture Placeholder 4" slot=picture box="408 78 486 384" src="media/image2.png" crop="0 6.2 0 6.2" alt="지도"/>

<table id="s4" name="Content Placeholder 3" slot=right box="486 144 408 120" cols="204 204" style="Medium Style 2 - Accent 1" look="header-row banded-rows">
| 공장 | 가동률 |
|---|---|
| 평택 | 92% |
</table>

<chart id="s3" name="Chart Placeholder 2" slot=chart box="66 144 828 343" type=column title="분기별 매출" categories="1분기|2분기" series="국내: 12.4|13.1"/>
```

A keeps one rule for every slot (a marker, then what the slot holds) and hides the placeholder's id and name,
which never change; B keeps one line per object, the same tag inside and outside a slot. A's risks: a box written
on the object's line, two objects or text and an object under one marker. B's risks: a marker written as well as
`slot=`, a `slot=` that is not the layout's, two objects naming one slot.

## Decisions (the same under A and B)

1. **Moving or resizing** writes the object's own box, as for a slot's text: an `a:xfrm` in the picture's
   `p:spPr`, the frame's `p:xfrm` for a table or a chart. A box left as shown keeps what the slide stores (none for
   a picture placeholder's picture: GetPut). *Probe P1:* PowerPoint stores the content placeholder's picture's own
   `a:xfrm` and none for the picture placeholder's.
2. **Changing `src`, `alt`, `crop` or `mask`** writes `r:embed`, `descr`, `a:srcRect` or `a:prstGeom` as for a
   free picture, the `p:ph` kept. A picture placeholder's picture shows the crop PowerPoint gave it to fill the
   slot (*P1*: `srcRect l="2508" r="2508"`); removing it stretches the image to the slot.
3. **Editing a table's cells, rows or columns** is the free table's (§5.3, Tables, round 9), the frame keeping its
   `p:ph`.
4. **Editing a chart's data, type or title** is the free chart's (§5.3, Charts, round 11), the frame keeping its
   `p:ph`.
5. **Deleting the object** empties the slot as PowerPoint does (*P2*): the empty placeholder comes back, a `p:sp`
   with the slot's `p:ph`, a new id and name, an empty `p:spPr`, an empty text body for a content or text
   placeholder and none for a picture placeholder, at the end of the shape tree; an image nothing else shows goes
   with its relationship, a chart with its parts. The text no longer shows the slot (an empty slot is left out).
   Under A the marker and the object's line go; under B the object's line.
6. **Filling an empty slot** with a new object writes it as PowerPoint inserts one (*P1*, *P3*): a `p:pic` or
   `p:graphicFrame` with the layout placeholder's `p:ph`, `noGrp` locks and a name of the placeholder's kind
   (`Content Placeholder N`, `Picture Placeholder N`, `Table Placeholder N`, `Chart Placeholder N`). Without a box,
   a picture in a content slot comes in at its image's size centred in the slot (shrunk to fit), a picture in a
   picture slot fills the slot cropped to fill with no `a:xfrm`, and a table or a chart takes the slot's box (its
   rows' height for a table); the text read back shows the box. With a box, the box as written. A table and a
   chart are written as new free ones are (§5.3), and a new slide may fill its slots so.
7. **Refused, with the reason:**
   - an image that is not in the file (a path on a computer, a web address), as for a free picture;
   - text and an object in one slot (a caption under a photo in its slot): a slot holds one or the other;
   - two objects in one slot: *P1*, a second picture goes free;
   - an object in a slot that does not take it: a picture or a table in a chart slot, a picture or a chart in a
     table slot, a table or a chart in a picture slot, any object in a text slot (*P1*, *P3*: PowerPoint puts it
     on the slide as a free object and leaves the slot empty).
8. **Still `<keep/>`:** a SmartArt or a media object in a slot, and a slot object the free form cannot show (a
   picture with artistic effects, a linked image, a chart whose workbook is not the usual layout; §5.3).

## Not decided here

- Moving an object from one slot to another (a picture from `left` to `right`) and changing a slide's layout with
  objects in its slots: neither is in this round's tasks.
- What *Insert › Table* and *Insert › Chart* store for a new object's box in a slot (*P3*, unprobed).
