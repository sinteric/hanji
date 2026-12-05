from content import DATE_SHOWS

BASICS = """\
A file is plain text: a PowerPoint (pptx) presentation. It begins with a front matter block between two `---` \
lines; keep it as it is. Slides follow, separated by a line `---`. A slide's first line is `layout: Name`, one of \
the file's layouts (they are listed after the file, with their slots). Then its objects, one after another in their \
order on the slide (the later one is drawn on top):

- A slot is a placeholder of the slide's layout: a marker line, `::title::`, `::body::`, `::date::`, \
`::footer::`, `::number::`, followed by its text, one line per paragraph (`- ` for a list item, `<p/>` for an empty \
paragraph, `<br/>` for a line break inside one). A marker shows the slot's box and the formatting its text shares \
(`::title box="66 29 828 104" size=36pt::`). `::notes::` is the slide's speaker notes and comes last. A slot that \
holds nothing is not written: leaving a slot out leaves it empty, and a marker with no text after it is an error.
- `<shape …>text</shape>` is a text box, its text on one line (`<p/>` starts its next paragraph). `<picture …/>` \
is a picture and `<keep …/>` stands for content kept for you. Leave their attributes as they are; you may move or \
delete one. A new text box is `<shape box="…">text</shape>`, with no `id` or `name`.

A box is `x y width height` in points from the slide's top-left corner. Every object of the file has an `id` and \
a `name`; keep them. There are no other tags, markers or attributes.

### Slide numbers and dates

The `date`, `footer` and `number` slots sit at the foot of a slide. A slide number or a date there, or anywhere \
else in text, is a field: text PowerPoint fills in itself (the slide's own number, or today's date) and keeps up \
to date.

- A field PowerPoint has already filled in shows its text as ordinary text (`3`, `2026. 12. 5.`): change or \
delete it as any text. Typed over, it becomes plain text and no longer updates, as in PowerPoint.
- A field with no text yet is a tag, written as shown below. Writing the tag makes a new field; PowerPoint fills \
it in when it next saves the file. The tag goes wherever text goes: alone in a slot (the `::number::` marker, then \
the tag on the next line), in a slot's paragraph, in a text box or in the notes, also in the middle of a sentence, \
with the spaces around it that the text needs.
- Delete a field by deleting its tag; move it by moving its tag within the text. To empty a slot, delete its \
marker with its text.
- A date's type is the form it shows, PowerPoint's own name for it. In this file (Korean text), on 5 December 2026 \
at 9:10:05 in the morning, each type shows:

{dates}

  Change a date's form by changing its type.
- Refused: a field PowerPoint does not have (it has the slide number and the dates above only: not the number of \
slides, a file name or an author), a date in a form the list does not have, and a field inside an attribute (a \
picture's alt text, a name): a field is text.
""".format(dates='\n'.join('  - `%s`: %s' % (t, s) for t, s in DATE_SHOWS))

FIELD_A = """
### Writing a field

A field with no text is one tag, `<field type=…/>`, its `type` the kind of field: `slidenum` for the slide's \
number, or a date type from the list above.

- The slide number is `<field type=slidenum/>`; a date is `<field type=datetime1/>` (or another date type).
- Change a date's form by changing its `type`. The tag has no other attribute, and it closes with `/>`.

Example (a body paragraph holding a date mid-sentence, then a date slot and a number slot, then a text box \
holding the slide number):

```
layout: Title and Content
::body box="66 144 828 343" size=24pt::
- 이 자료는 <field type=datetime4/> 기준입니다.
::date box="66 500 216 29"::
<field type=datetime1/>
::number box="678 500 216 29"::
<field type=slidenum/>
<shape id="s6" name="TextBox 5" box="780 470 150 29">페이지 <field type=slidenum/> / 12</shape>
```
"""

FIELD_B = """
### Writing a field

A field with no text is one tag named for its kind: `<slidenum/>` for the slide's number, `<date type=…/>` for \
a date, its `type` a date type from the list above.

- The slide number is `<slidenum/>`, with no attribute; a date is `<date type=datetime1/>` (or another date type).
- Change a date's form by changing its `type`. A date has no other attribute, and each tag closes with `/>`.

Example (a body paragraph holding a date mid-sentence, then a date slot and a number slot, then a text box \
holding the slide number):

```
layout: Title and Content
::body box="66 144 828 343" size=24pt::
- 이 자료는 <date type=datetime4/> 기준입니다.
::date box="66 500 216 29"::
<date type=datetime1/>
::number box="678 500 216 29"::
<slidenum/>
<shape id="s6" name="TextBox 5" box="780 470 150 29">페이지 <slidenum/> / 12</shape>
```
"""

GUIDES = {
    ('pres-fields', 'A'): BASICS + FIELD_A,
    ('pres-fields', 'B'): BASICS + FIELD_B,
}

EXAMPLE_IMAGES = ['media/image1.png']

EXAMPLE_OBJECTS = [[], [['s6', 'TextBox 5']]]


def example(dec, cand):
    g = GUIDES[dec, cand]
    k = g.index('```\nlayout: Title and Content')
    return g[k + 4:g.index('```', k + 4)]


def _balance(dec):
    a, b = GUIDES[dec, 'A'], GUIDES[dec, 'B']
    if len(a) == len(b):
        return
    key = 'A' if len(a) < len(b) else 'B'
    n = abs(len(a) - len(b))
    pad = '\nThe tag is written exactly as shown.'
    if n < len(pad):
        pad = ' ' * n
    GUIDES[dec, key] = GUIDES[dec, key] + pad + ' ' * (n - len(pad))
    assert len(GUIDES[dec, 'A']) == len(GUIDES[dec, 'B'])


_balance('pres-fields')
