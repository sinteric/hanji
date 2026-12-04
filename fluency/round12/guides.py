SHEET_BASICS = """\
A file is plain text: an Excel (xlsx) workbook. It begins with a front matter block between two `---` lines; \
keep it as it is. The text is the workbook's structure; the cells' values are not part of it. Each sheet is a \
`<sheet name="…" range="A1:F13">` … `</sheet>` block, `range` its used range. Inside a sheet, one item after \
another with a blank line between them:

- `<format …/>` lines give cell formatting. `<merge …/>`, `<note …/>`, `<hyperlink …/>`, `<validation …/>` and \
`<conditional-format …/>` are one line each.
- A table is a `<table name="…" range="B3:F13">` block whose rows list its columns: column, type, format, \
formula. The columns fill the range left to right; its first row holds the column names (the headers) and the \
data rows follow.
- The sheet's drawings come last, in drawing order (a later one is drawn on top of an earlier one). \
`<shape name="…" anchor="D40:H42">text</shape>` is a drawing shape, `<chart name="…" anchor="…" type=… …/>` a \
chart, and `<keep id="…" kind="…" summary="…"/>` stands for content kept for you (a group of pictures). Leave \
each of these exactly as it is; you may move or delete one, and add a shape.
- A picture, described below.

After the sheets, each `<data table="…">` block shows a table's cells as they are now, one row per sheet row, \
its row number first. It is for reading: cells are changed by range operations, never in this text. There are \
no other tags or attributes.

### Pictures

A picture is a drawing of its sheet, placed like a shape: one line in the sheet's block, among its shapes and \
charts.

- `name` is its name, as a shape's (`그림 1`). Keep a picture's name unless a task renames it; a new picture \
takes the name the task gives it.
- `anchor` is the cells its corners are in, as a shape's: the top-left cell, a colon and the bottom-right cell \
(`E9:G14`), with no sheet name. Move a picture by changing both cells; resize it by changing the bottom-right \
one.
- `src` is the image, named from the workbook's folder (`media/image1.png`). It is always one of the file's \
images, which are listed with the file. Two pictures may show the same image: a new picture, or a picture given \
another image, names one of the file's images.
- `crop` is the percent of the image cut off its left, top, right and bottom edges: four numbers in that order, \
separated by spaces (`10 0 5 0`), each with at most one decimal. Left and right together, and top and bottom \
together, stay under 100.
- `mask` is the shape the picture is cut to, one of DrawingML's preset names (`ellipse`, `roundRect`, \
`hexagon`, …).
- `alt` is its alternative text, exactly as stored.
- An attribute left out means there is none: no crop, no mask (a rectangle), no alt text. Remove one by \
leaving it out.
- Delete a picture by deleting its line. Rotation, flips, borders, shadows and other effects are not shown and \
are kept as they are.
- Nothing else about a picture can be written: an image that is not in the file (a path on a computer, a web \
address), a picture inside a chart or in a group, a rotation or an effect. A request for one of those is \
refused.
"""

PICTURE_A = """
### Writing a picture

A picture is one tag, `<picture …/>`, on its own line, closed by `/>`.

- Write it as `<picture name="…" anchor="…" src="…" crop="…" mask="…" alt="…"/>`, closed by `/>` and the \
attributes in that order. Leave out `crop`, `mask` and `alt` when the picture has none.
- Every value is written in double quotes, whether or not it holds a space (`name="그림 1"`, \
`anchor="E9:G14"`). Inside a value, a `"` is written `&quot;`.
- Change a value by editing it in the tag. Add a picture by writing a new tag line in its sheet's block.

Example (a shape, a picture with alt text, then a cropped picture cut to an ellipse, with no alt text):

```
<shape name="안내" anchor="B20:E22">사진은 바꾸지 않습니다.</shape>

<picture name="그림 1" anchor="E9:G14" src="media/image1.png" alt="회사 로고 &quot;한빛&quot; [컬러]"/>

<picture name="대표 사진" anchor="H9:K18" src="media/image2.png" crop="10 0 5 0" mask="ellipse"/>
```
"""

PICTURE_B = """
### Writing a picture

A picture is one image on its own line, `![alt](src)`, with its other attributes in braces right after it.

- Write it as `![alt](src){name=… anchor=… crop=… mask=…}`, with no space before the braces and the \
attributes in that order. Leave out `crop` and `mask` when the picture has none, and leave the brackets empty \
when it has no alt text.
- In the braces a value is written as it is, or in double quotes when it holds a space (`name="그림 1"`, \
`crop="10 0 5 0"`). In the alt text, `[` and `]` are written `\\[` and `\\]`.
- Change a value by editing it on the line. Add a picture by writing a new image line in its sheet's block.

Example (a shape, a picture with alt text, then a cropped picture cut to an ellipse, with no alt text):

```
<shape name="안내" anchor="B20:E22">사진은 바꾸지 않습니다.</shape>

![회사 로고 "한빛" \\[컬러\\]](media/image1.png){name="그림 1" anchor=E9:G14}

![](media/image2.png){name="대표 사진" anchor=H9:K18 crop="10 0 5 0" mask=ellipse}
```
"""

EXAMPLE_IMAGES = ['media/image1.png', 'media/image2.png']

GUIDES = {
    ('sheet-pictures', 'A'): SHEET_BASICS + PICTURE_A,
    ('sheet-pictures', 'B'): SHEET_BASICS + PICTURE_B,
}


def balance(dec):
    a, b = GUIDES[dec, 'A'], GUIDES[dec, 'B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nThe picture is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[dec, key] = GUIDES[dec, key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES[dec, 'A']) == len(GUIDES[dec, 'B'])


def example(dec, cand):
    g = GUIDES[dec, cand]
    start = g.index('```\n', g.index('Example (')) + 4
    return g[start:g.index('```', start)]


balance('sheet-pictures')
