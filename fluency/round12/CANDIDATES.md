# Round 12 candidates: Spreadsheet pictures

Every picture in a Spreadsheet is still a `<keep kind="picture"/>` ([docs/keep-census.md](../../docs/keep-census.md),
2026-12-05): 7 in 3 files (`rx_image01`, `rx_table05`, `WithDrawing`), the most common xlsx placeholder left.
Documents show pictures as `![alt](src){width=… height=…}` (round 8) and Presentations as `<picture id name box
src crop mask alt/>` (rounds 5–6); a Spreadsheet's drawings are placed by `name` and `anchor` (round 7, kept for
charts in round 11). The owner asked on 2026-12-05 for a fluency round rather than taking a form unchanged:
A is the Presentation tag placed like a shape, B the Document image placed like a shape. This file shows them;
the kit is this folder. The owner approved these candidates on 2026-12-05.

**Rule for every behaviour below: do what Excel does.** The probes (X1–X3) ran in Excel for Mac 16 on
2026-12-05 through its scripting interface, on a 32 × 32 PNG inserted into a new workbook.

## What the corpus holds

| file | pictures | anchor | name, alt text |
|---|---|---|---|
| `rx_image01` | 1 (png) | two-cell, `editAs="oneCell"` | `Picture 1`, `red.png` |
| `rx_table05` | 1 (png) | two-cell, `editAs="oneCell"` | `Picture 1`, `blue.png` |
| `WithDrawing` | 5 (jpg, pict, png, emf, wmf) | two-cell, `editAs="oneCell"` | `Picture 1`–`7`, the file names |

None is cropped or cut to a shape; every one is a rectangle.

## Both candidates

- **The picture is an object** in its sheet's block, where its placeholder is today (drawing order), with
  `name` and `anchor` exactly as a `<shape>`'s (§5.4): `anchor="E9:G14"`, the cells its corners are in.
- **`src`** is the image, a part of the package named from the workbook's folder (`xl/media/image1.png` is
  `media/image1.png`), as in a Presentation. Another picture's `src` shows the same image; a new picture uses an
  image the file already has.
- **`alt`** is the alternative text (`xdr:cNvPr descr`); none when the picture has none.
- **`crop="l t r b"`** is the percent cut off each edge (`a:srcRect`), and **`mask`** the preset shape it is cut
  to, as in a Presentation; both left out when the picture has none.

**A.** The Presentation's tag, placed like a shape:

```
<picture name="그림 1" anchor="E9:G14" src="media/image1.png" alt="빨간 사각형"/>
```

**B.** The Document's image, placed like a shape, on a line of its own:

```
![빨간 사각형](media/image1.png){name="그림 1" anchor=E9:G14}
```

A is the same tag in a Spreadsheet and a Presentation, and its attributes come in a fixed order; B is the same
image syntax in a Spreadsheet and a Document, and puts the alt text first, where a reader looks for it. B's risk
is a `]` or `)` in alt text or a source; A's is a `"` in alt text.

## Decisions (the same under A and B)

1. **Moving or resizing** rewrites the anchor's `from` and `to` and the picture's `a:xfrm`, keeping
   `editAs="oneCell"`. *Probe X2:* the picture moved right by 100 pt and widened to 200 pt rewrote `from`, `to`
   and `a:off`/`a:ext`, nothing else.
2. **Cropping** writes `a:srcRect` in thousandths of a percent, as in a Presentation. *Probe X3:* setting the picture's
   `crop left` to 10 wrote `<a:srcRect l="62500"/>` and narrowed `a:ext`; nothing else changed.
3. **A new picture** is written where its line goes as Excel inserts one. *Probe X1:* a `twoCellAnchor
   editAs="oneCell"` holding an `xdr:pic` named `그림 N` (N one less than its `cNvPr id`) with no `descr`, an
   empty `a:picLocks`, the image's `r:embed` with `a14:useLocalDpi val="0"`, `a:stretch`, an `a:xfrm`, and
   `prstGeom rect`; the drawing's relationship of type `…/image` to `../media/imageN.ext`; and a `Default`
   content type for the extension. A sheet with no drawing gets one, as for a shape. Excel's script reads the
   name back as `Picture 2`: it localises its own default names, as it does `차트 1`.
4. **Changing `src`** to another image of the file points `r:embed` at it (the drawing gets a relationship or
   reuses one), and an image nothing names any more goes; **changing `alt`** writes `descr`. Left as shown, the
   picture's XML is not touched (GetPut).
5. **Deleting** the line removes the anchor, its relationship and an image nothing else uses, and the drawing
   when it is left empty, as for a chart.
6. **Still `<keep/>`**: a picture in a group (until the group shows it), a linked picture (`r:link`), a picture
   a cell's formula feeds (the camera tool), and a picture in a chart sheet or a header.

## Not decided here

- Rotation, flips, picture effects (shadows, borders, recolouring) are not shown and are kept.
- An image that is not in the file (a path, a URL) is refused under either candidate, as elsewhere.
