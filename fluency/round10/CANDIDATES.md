# Round 10 candidates: form fields in Documents (docx)

Word's legacy form fields are the largest group of Document placeholders
([docs/keep-census.md](../../docs/keep-census.md), 2026-12-04): 69 of the 73 docx `field` keeps are form
fields (40 empty text fields and 29 check boxes, in `form_footnotes.docx`). A form is filled in, so these
are the content people most want changed. Today a text field that already holds text shows as that text, with
nothing to say it is a field; an empty one, a check box and a drop-down are `<keep kind="field"/>`. This file
shows the candidates. A fluency test decides between them (rule 2, §6); the kit is this folder. The owner
approved the candidates on 2026-12-04, and the same day chose for A the `<field>` tag §5.1 already reserves for
form fields over new `<input>`, `<checkbox>` and `<select>` tags.

**Rule for every behaviour below: do what Word does.** The probes were run in Word for Mac 16 on 2026-12-04
through its scripting interface (`form field result`, `check box value`, `drop down value`), on a document
with one field of each kind (`probe10`). What has not been checked in Word yet is marked *to verify*.

## What Word stores

| kind | `w:ffData` | the field's result |
|---|---|---|
| text (`FORMTEXT`) | `w:name`, and in `w:textInput`: `w:maxLength`, `w:type` (regular, number, date, …), `w:format` (UPPERCASE, `0`, a date picture), `w:default` | the runs between `separate` and `end`; empty is five U+2002 EN SPACEs |
| check box (`FORMCHECKBOX`) | `w:checkBox`: `w:default`, `w:checked` | none |
| drop-down (`FORMDROPDOWN`) | `w:ddList`: `w:listEntry` each, `w:result` (the chosen entry's index, from 0) | the chosen entry's text |

Any of them may carry `w:statusText` or `w:helpText`, a line Word shows while the field is active.

## Both candidates

- **Every form field shows as one**, empty or not, with its `name` (the bookmark Word gives it), so an agent
  can find the fields to fill and the text reads back the same way after it fills them. A text field already
  holding text, plain text today, gains its marker.
- **Only the value is written.** The name, the kind, the limits and the choices are shown so the value can
  respect them, and they never change here. Adding a form field is refused; deleting one removes it.
- **What a field takes** is shown where Word sets it: `max` (`w:maxLength`), `type` for a number or a date,
  `format` (the case or picture Word applies), `hint` (the status text), and a drop-down's `options`.

**A.** The tag §5.1 reserves for form fields, `<field name=…>value</field>`, for every kind; a check box closes
itself.

```
이름: <field name="Text1"></field>
코드: <field name="Text2" max=5 hint="Five letters">ABCDE</field>
나이: <field name="Text3" type=number format="0"></field>
동의: <field name="Check1" type=checkbox checked/>  완료: <field name="Check2" type=checkbox/>
크기: <field name="Dropdown1" options="Small|Medium|Large">Medium</field>
```

**B.** A bracket span with its field in braces, as a Document already writes a run's formatting
(`[text]{…}`), and a check box as a task list writes one.

```
이름: []{field=Text1}
코드: [ABCDE]{field=Text2 max=5 hint="Five letters"}
나이: []{field=Text3 type=number format="0"}
동의: [x]{field=Check1}  완료: [ ]{field=Check2}
크기: [Medium]{field=Dropdown1 options="Small|Medium|Large"}
```

A is one tag for every kind, the one §5.1 names, and is longer. B is shorter and reuses the span the formatting
uses; its risk is a field written as formatting, or `[x]` read as text.

## Decisions (the same under A and B)

1. **A text value is written as one run** with the first result run's formatting, as Word writes it. *Probe:*
   setting `홍길동` replaced the five EN SPACE runs with one `<w:r><w:t>홍길동</w:t></w:r>`.
2. **An empty value is written as five EN SPACEs**, five runs, as Word writes it, and reads back empty. The
   default (`w:default`) is not put in. *Probe:* clearing a field with a default wrote the five spaces.
3. **Longer than `max` is refused**, with the limit. Word cuts it (*probe:* `ABCDEFGH` became `ABCDE`); hanji
   refuses instead, as it refuses a picture size Word's aspect lock would change (§10 item 13), so nothing is
   lost without the writer knowing.
4. **A number field takes a number** and a date field a date; anything else is refused with what the field
   takes. *Probe:* `abc` in a number field with format `0` became `0`. A number or date is written as given
   (*to verify*: whether Word reformats `1,500` to its `format` on open or on exit only).
5. **A case format is applied**: `UPPERCASE`, `LOWERCASE`, `FIRST CAPITAL`, `TITLE CASE`, and the text read
   back shows the result. *Probe:* `busan` in an UPPERCASE field became `BUSAN`.
6. **A check box** is checked or not: `w:checked` (on) or `w:checked w:val="0"` (off), `w:default` kept.
   *Probe:* Word wrote exactly these, and added an empty `separate` to the field.
7. **A drop-down's value is one of its options**, else refused with the options. Writing it sets
   `w:result` to the option's index and the cached text to the option. *Probe:* Word set `w:result` to 2 and
   left the cached text `Medium`; it shows the entry `w:result` names, so hanji reads that and writes both.
8. **A field in a table cell, a header or a footer** is shown and written where the text shows that place
   today (cells: yes; headers and footers stay in the remainder, §10 item 5).
9. **A disabled field** (`w:enabled w:val="0"`, which Word does not let a reader fill) is shown with
   `disabled`, and a change to its value is refused (*to verify* in a protected form). A field with
   `w:calcOnExit` is shown, its value written as given.
10. **A field Word left unnamed** (`w:name` empty; the corpus form has 7) is shown without `name` and filled
   the same way. Built with the winner, 2026-12-04.
11. **Still `<keep/>`**: a form field whose parts share a run with other text, or whose result holds
   something other than text (a nested field, a picture).

## Not decided here

- Content controls (`w:sdt`) are a separate kind; their text is already shown (§5.2).
- Document protection (filling in forms only) is kept as it is; Word enforces it, the text does not.
- hwpx 누름틀 and form objects (5 `form-control` keeps) would follow the winner, after a Hancom probe.
