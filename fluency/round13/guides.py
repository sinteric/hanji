BASICS = """\
A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` \
lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`, one of \
the file's layouts (they are listed after the file, with their slots). Then its objects, one after another in their \
order on the slide (the later one is drawn on top):

- A slot is a placeholder of the slide's layout. A slot holding text is a marker line, `::title::`, \
`::subtitle::`, `::body::`, followed by its text, one line per paragraph (`- ` for a list item, `<p/>` for an \
empty paragraph). A marker shows the slot's box and the formatting its text shares \
(`::title box="66 29 828 104" size=36pt::`). `::notes::` is the slide's speaker notes and comes last. A slot that \
holds nothing is not written; leaving a slot out leaves it empty.
- `<shape …>text</shape>` is a text box and `<keep …/>` stands for content kept for you. Leave these exactly as \
they are; you may move or delete one.
- A picture, a table and a chart are written as below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and \
a `name`; keep them. There are no other tags, markers or attributes.

### Pictures, tables and charts

- A picture is one tag, `<picture id="s7" name="Picture 6" box="…" src="media/image1.png" crop="10 0 5 0" \
mask="ellipse" alt="…"/>`, its attributes in this order. `src` is one of the file's images (listed after the \
file), never a path on a computer or a web address. `crop` is the percent of the image cut off its left, top, right \
and bottom edges, each with at most one decimal; left and right together, and top and bottom together, stay under \
100. `mask` is the shape it is cut to, a DrawingML preset name (`ellipse`, `roundRect`, `hexagon`, …). `alt` is \
its alternative text. Leave `crop`, `mask` and `alt` out when the picture has none; remove one by leaving it out.
- A table is a `<table id="s3" name="Table 2" box="…" cols="192 192 192" style="Medium Style 2 - Accent 1" \
look="header-row banded-rows">` line, its header row, a delimiter row `|---|---|---|`, one line per row, then \
`</table>` on its own line. `cols` is each column's width in points; they add up to the box's width. `style` is \
the table style by name. `look` lists the style options that are on (`header-row`, `total-row`, `banded-rows`, \
`first-column`, `last-column`, `banded-columns`). To add or delete a row, add or delete its line and leave the box.
- A chart is one tag holding its data, `<chart id="s3" name="Chart 2" box="…" type=column title="…" \
categories="1분기|2분기" series="매출: 1.2|2.1; 비용: 0.8|"/>`. `type` is one of `column`, `stacked-column`, \
`percent-column`, `bar`, `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`, `stacked-area`, `pie`, \
`doughnut`, `scatter`. Leave `title` out when the chart has none. `categories` lists the category names separated \
by `|`; `series` lists each series as its name, a colon and one value per category, separated by `|`, the series \
separated by `;`. A value is a plain number; an empty value is a gap.
- Move or resize an object by changing its box; delete one by deleting its line (a table's lines). A new picture, \
table or chart has no `id` or `name` (PowerPoint names it); on the slide it needs a box.

### Slots that hold a picture, a table or a chart

A slot may hold a picture, a table or a chart instead of text. The layout list says what each slot takes: `text`; \
`content` (text, a picture, a table or a chart); `picture`, `table` or `chart` (that kind of object only).

- A slot holds one thing: its text, or one object. An object in a slot is written with the attributes above, and \
it is where the slot is in the slide's order.
- Its box is always shown. Change the box to move or resize the object; an object written into a slot without a \
box takes the place its layout gives it.
- Deleting the object empties its slot: PowerPoint puts the layout's empty placeholder back.
- To fill an empty slot, write a new object (no `id` or `name`) into it.
- Refused: an image that is not one of the file's, text and an object in one slot, two objects in one slot, an \
object in a slot that does not take it (a picture in a chart slot).
"""

SLOT_A = """
### Writing an object in a slot

A slot that holds an object is its marker line followed by the object's line. The marker holds the slot's box; \
the object's line holds no `id`, `name` or `box`.

- Write the marker as `::picture box="…"::`, and on the very next line the object: `<picture src="…" \
crop="…" mask="…" alt="…"/>`, or `<table cols="…" style="…" look="…">` with its rows and `</table>`, or \
`<chart type=… title="…" categories="…" series="…"/>`.
- Move or resize the object by changing the box on its marker. A marker without a box puts the object where \
the layout puts the slot.
- To empty the slot, delete the marker and the object's line (a table's lines). To fill an empty slot, write its marker and the \
new object's line.
- The slot ends with its object: the next object starts on the line after it.

Example (a slide whose left slot holds text and whose right slot holds a picture, then a free text box; a second \
slide whose chart slot holds a chart):

```
layout: Two Content
::left box="66 144 408 343" size=24pt::
- 수도권 21곳
::right box="510 170 360 270"::
<picture src="media/image2.jpeg" alt="본사 &quot;판교&quot; 전경"/>
<shape id="s6" name="TextBox 5" box="486 440 408 40" size=14pt>9월 말 기준</shape>

---

layout: Title and Chart
::chart box="66 144 828 343"::
<chart type=column title="분기별 매출" categories="1분기|2분기" series="국내: 12.4|13.1"/>
```
"""

SLOT_B = """
### Writing an object in a slot

An object in a slot is one object written as on the slide, with `slot=` naming its slot. No marker line is \
written for a slot that holds an object.

- Write `slot=` right after the name: `<picture id="…" name="…" slot=picture box="…" src="…" crop="…" \
mask="…" alt="…"/>`, `<table id="…" name="…" slot=table box="…" cols="…" style="…" look="…">` with its rows and \
`</table>`, `<chart id="…" name="…" slot=chart box="…" type=… …/>`.
- `slot=` is the slot's name in the layout (`body`, `left`, `picture2`, …). Move or resize the object by \
changing its box. Without a box, it is where the layout puts the slot.
- To empty the slot, delete the object's line (a table's lines). To fill an empty slot, write a new object (no `id` or `name`) \
with `slot=`.
- An object without `slot=` is on the slide itself, in no slot.

Example (a slide whose left slot holds text and whose right slot holds a picture, then a free text box; a second \
slide whose chart slot holds a chart):

```
layout: Two Content
::left box="66 144 408 343" size=24pt::
- 수도권 21곳
<picture id="s4" name="Content Placeholder 3" slot=right box="510 170 360 270" src="media/image2.jpeg" alt="본사 &quot;판교&quot; 전경"/>
<shape id="s6" name="TextBox 5" box="486 440 408 40" size=14pt>9월 말 기준</shape>

---

layout: Title and Chart
<chart id="s3" name="Chart Placeholder 2" slot=chart box="66 144 828 343" type=column title="분기별 매출" categories="1분기|2분기" series="국내: 12.4|13.1"/>
```
"""

GUIDES = {
    ('pres-slots', 'A'): BASICS + SLOT_A,
    ('pres-slots', 'B'): BASICS + SLOT_B,
}

EXAMPLE_IMAGES = ['media/image2.jpeg']

EXAMPLE_OBJECTS = [[], [['s4', 'Content Placeholder 3'], ['s6', 'TextBox 5']], [['s3', 'Chart Placeholder 2']]]


def example(dec, cand):
    g = GUIDES[dec, cand]
    k = g.index('```\nlayout: Two Content')
    return g[k + 4:g.index('```', k + 4)]


def _balance(dec):
    a, b = GUIDES[dec, 'A'], GUIDES[dec, 'B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nThe object is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[dec, key] = GUIDES[dec, key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES[dec, 'A']) == len(GUIDES[dec, 'B'])


_balance('pres-slots')
