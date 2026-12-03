"""Round 8 syntax guides: a shared part, identical for A and B, and one candidate part each.

The candidate parts have the same structure (what a picture is, its values, what a model may change, what cannot be
written, an example on the same content) and never mention each other. build.py asserts they are the same length.
"""

DOC_BASICS = """\
A file is plain text: a Word (docx) or Hancom (hwpx) document. It begins with a front matter block between two \
`---` lines; keep it as it is. The body is Markdown: `#` headings, one line per paragraph, `- ` list items, \
`**bold**` and `*italic*`. A blank line only separates blocks; it is never a paragraph itself. A footnote is `[^1]` \
at its mark and a line `[^1]: text` after the paragraph. A line holding only `<pagebreak/>` is a page break between \
paragraphs. `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a chart, a shape); leave every \
one exactly as it is. Besides Markdown, only the tags and markers described here exist; there are no other tags \
or attributes.

### Paragraphs and tables

A paragraph in one of the file's styles is `<div style="Name">text</div>`, on one line. `{align=center}` at the \
end of a paragraph's line, after a space, centres that paragraph (`left`, `right`, `justify` also exist); a \
paragraph without it keeps its style's alignment.

A pipe table is a header row, a delimiter row with one `---` per column, then one line per row; every row has one \
cell per column. An empty cell is `|  |`.
"""

PICTURES_A = """
### Pictures

A picture is a `<picture/>` tag, placed in the text where the picture is: alone on its line (a paragraph holding \
only the picture), in the middle of a paragraph's text, or in a table cell. A picture that floats over the page \
in Word or Hancom is shown where it is anchored, the same way.

- `src` is the image: one of the file's own (`media/image1.png` in a docx, `BinData/image1.png` in an hwpx), or a \
file the user hands over, by its name (`지도.png`). Two pictures may show the same image.
- `width` and `height` are its size in points (`200pt`, `56.7pt`, at most one decimal). Write both or neither: \
a new picture without them comes in at its image's own size. To keep a picture's proportions, scale both numbers \
by the same factor.
- `alt` is its alternative text (Word's alt text, Hancom's 개체 설명문), exactly as stored; a line break in it is \
`&#10;`, and `"` is `&quot;`. Leave it out when there is none.
- Write it as `<picture src="…" width="…" height="…" alt="…"/>`, in that order, a single tag closed by `/>`.
- Move a picture by moving its tag, delete it by deleting its tag, add one by writing a new tag. Change its \
image, size or alt text by editing that value only.
- Nothing else can be expressed: cropping, rotation, a border, a shadow or other effect, text wrapping, a \
position on the page. A request for one of those is refused.

Example (a centred chart, a small icon in the text, a logo in a table cell):

```
<picture src="media/image1.png" width="300pt" height="180pt" alt="지역별 매출, 막대 4개"/> {align=center}

수도권 매출은 <picture src="media/image2.png" width="9pt" height="9pt"/> 전년 대비 +12%입니다.

| 기관 | 로고 |
|---|---|
| 해양수산부 | <picture src="BinData/image1.jpg" width="112.5pt" height="29.7pt" alt="그림입니다.&#10;원본 그림의 이름: 로고.jpg"/> |
```
"""

PICTURES_B = """
### Pictures

A picture is a Markdown image, placed in the text where the picture is: alone on its line (a paragraph holding \
only the picture), in the middle of a paragraph's text, or in a table cell. A picture that floats over the page \
in Word or Hancom is shown where it is anchored, the same way.

- `src`, in the parentheses, is the image: one of the file's own (`media/image1.png` in a docx, \
`BinData/image1.png` in an hwpx), or a file the user hands over, by its name (`지도.png`). Two pictures may show \
the same image.
- `width` and `height`, in braces right after the closing parenthesis, are its size in points (`200pt`, \
`56.7pt`, at most one decimal). Write both or neither: a new picture without them comes in at its image's own \
size. To keep a picture's proportions, scale both numbers by the same factor.
- The text in the square brackets is its alternative text (Word's alt text, Hancom's 개체 설명문), exactly as \
stored; a line break in it is `&#10;`, and `[` `]` are `\\[` `\\]`. Leave the brackets empty when there is none.
- Write it as `![alt](src){width=… height=…}`, with no space before the braces and nothing else inside them.
- Move a picture by moving its image, delete it by deleting its image, add one by writing a new image. Change \
its image, size or alt text by editing that value only.
- Nothing else can be expressed: cropping, rotation, a border, a shadow or other effect, text wrapping, a \
position on the page. A request for one of those is refused.

Example (a centred chart, a small icon in the text, a logo in a table cell):

```
![지역별 매출, 막대 4개](media/image1.png){width=300pt height=180pt} {align=center}

수도권 매출은 ![](media/image2.png){width=9pt height=9pt} 전년 대비 +12%입니다.

| 기관 | 로고 |
|---|---|
| 해양수산부 | ![그림입니다.&#10;원본 그림의 이름: 로고.jpg](BinData/image1.jpg){width=112.5pt height=29.7pt} |
```
"""

GUIDES = {
    'A': DOC_BASICS + PICTURES_A,
    'B': DOC_BASICS + PICTURES_B,
}


def _balance():
    """Pad the shorter candidate with a trailing sentence and spaces so A and B are the same length."""
    a, b = GUIDES['A'], GUIDES['B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nThe picture is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[key] = GUIDES[key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES['A']) == len(GUIDES['B'])


_balance()
