PRES_BASICS = """\
A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` \
lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`. Then \
its objects, one after another in their order on the slide (the later one is drawn on top):

- A slot of the layout is a marker line, `::title::`, `::subtitle::`, `::body::`, `::diagram::`, followed by its \
text, one line per paragraph. A marker may show the slot's box and the formatting its text shares \
(`::title box="48 24 864 80" size=36pt::`). A slot may hold one object instead of text: the object's line comes \
right after the marker, without id, name or box, and the marker's box is the object's. `::notes::` is the slide's \
speaker notes and comes last.
- `<shape …>text</shape>` is a text box or a shape (`<p/>` starts its next paragraph), `<picture …/>` a picture, \
`<chart …/>` a chart, a `<table …>` line with its pipe rows and a closing `</table>` line a table, a `<group …>` \
line with its objects and a closing `</group>` line a group, and `<keep id="…" kind="…" summary="…" box="…"/>` \
stands for content kept for you (an image, a video). Leave each of these exactly as it is; you may move or delete \
one (a table or a group with all its lines).
- A diagram, described below.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and \
a `name`; keep them. There are no other tags, markers or attributes.

### Diagrams

A diagram is a SmartArt graphic: boxes, arrows or shapes that PowerPoint draws from a list of nodes. The text shows \
that list. PowerPoint lays the graphic out again from it when the file opens, so its boxes grow, shrink and are \
added or removed to fit the nodes.

- The diagram's tag holds, in this order:
  - `id` and `name`: keep them.
  - `box`: its place and size. Move or resize a diagram by changing its box. A diagram that fills a slot has no \
id, name or box: its slot's marker holds its box.
  - `layout`: the name of its SmartArt layout (`hProcess9`, `vList5`, `process1`, …). It is shown, never changed.
- The nodes are in order, at one or two levels: a top-level node (a step of a process, an item of a list) may have \
children, and a child has none.
- A node's text is one or more plain paragraphs. A node with no text is an empty box; it stays a node until it is \
deleted.
- You may change a node's text, add a node before or after another at the same level, add a child to a top-level \
node, delete a node (its children go with it), reorder nodes, move or resize the diagram, or delete it.
- Nothing else about a diagram can be written: a new diagram, another layout, a third level (a child of a child), \
formatting inside a node (bold, colour, size). A request for one of those is refused.
"""

PRES_A = """
### Writing a diagram

A diagram is a block. Its tag `<diagram …>` stands on its own line, a list of its nodes follows, and a line \
`</diagram>` closes it right after the last node.

- Write the tag as `<diagram id="…" name="…" box="…" layout=…>`; in a slot, `<diagram layout=…>`.
- Each node is a list item, `- ` and its text, on its own line, in order. A child is indented by two spaces under \
its parent: `  - text`. An empty node is a `-` alone.
- `<p/>` separates a node's paragraphs. Every other character of a node's text, `:`, `;`, `|` and `/` included, \
is written as it is.
- The block ends only at `</diagram>`: the next object starts on the line after it.

Example (a slide with a title, a diagram of two steps whose last child is empty, and a text box after it):

```
layout: Title Only
::title::
채용 절차
<diagram id="s3" name="Diagram 2" box="48 110 600 360" layout=vList5>
- 1단계<p/>서류 심사
  - 지원서: 경력|자격 확인
  - 결과는 2주 안에 알린다
- 2단계<p/>면접
  - 실무 면접; 임원 면접
  -
</diagram>
<shape id="s4" name="TextBox 3" box="680 140 240 40" size=16pt>채용팀 · 2026년</shape>
```
"""

PRES_B = """
### Writing a diagram

A diagram is one line. Its tag `<diagram …/>` stands on its own line, closed by `/>`, and holds its nodes in one \
attribute.

- Write the tag as `<diagram id="…" name="…" box="…" layout=… nodes="…"/>`; in a slot, \
`<diagram layout=… nodes="…"/>`.
- `nodes` holds the top-level nodes in order, separated by `;`. A node with children is its text, a colon, then \
its children separated by `|`. An empty node is nothing between its separators.
- `&#10;` separates a node's paragraphs. In a node's text, `;`, `|`, `:` and `\\` are written `\\;`, `\\|`, `\\:` \
and `\\\\`.
- The line is the whole diagram: the next object starts on the line after it.

Example (a slide with a title, a diagram of two steps whose last child is empty, and a text box after it):

```
layout: Title Only
::title::
채용 절차
<diagram id="s3" name="Diagram 2" box="48 110 600 360" layout=vList5 nodes="1단계&#10;서류 심사: 지원서\\: 경력\\|자격 확인|결과는 2주 안에 알린다; 2단계&#10;면접: 실무 면접\\; 임원 면접|"/>
<shape id="s4" name="TextBox 3" box="680 140 240 40" size=16pt>채용팀 · 2026년</shape>
```
"""

GUIDES = {
    ('pres-diagrams', 'A'): PRES_BASICS + PRES_A,
    ('pres-diagrams', 'B'): PRES_BASICS + PRES_B,
}


def example(cand):
    g = PRES_A if cand == 'A' else PRES_B
    return g.split('```\n')[1]


def _balance(dec):
    a, b = GUIDES[dec, 'A'], GUIDES[dec, 'B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nThe diagram is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[dec, key] = GUIDES[dec, key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES[dec, 'A']) == len(GUIDES[dec, 'B'])


_balance('pres-diagrams')
