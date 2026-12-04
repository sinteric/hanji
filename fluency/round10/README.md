# hanji fluency test, round 10: form fields in Documents (DESIGN.md §6)

Word's legacy form fields are the largest group of Document placeholders: 69 of the 73 docx `field` keeps are form
fields (40 empty text fields and 29 check boxes, all in `form_footnotes.docx`). Today an empty field, a check box
and a drop-down are each a `<keep kind="field"/>`, and a text field that holds text shows only that text. The owner
approved giving them a syntax, and the candidates and the behaviours behind them are in
[CANDIDATES.md](CANDIDATES.md). The probes in Word for Mac 16 settled those behaviours. Round 10 measures the two
candidates; A landed 71/72 and B 72/72, the owner chose A, and the results are in [RESULTS.md](RESULTS.md).

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `forms` | `<field name="Text1">value</field>`, `<field name="Check1" type=checkbox checked/>`, `<field name="D1" options="…">option</field>` | `[value]{field=Text1}`, `[x]{field=Check1}` / `[ ]{field=Check1}`, `[option]{field=D1 options="…"}` | a docx scholarship application form (text fields, check boxes and two drop-downs in a table, 성별 boxes side by side in one cell, a cell merged down, date and number fields), a docx customer survey (check boxes and drop-downs in paragraphs and list items under Word's default names `Check1`, `Dropdown1`, `Text1`, a text field with a hint), a docx purchase order (number and date fields, `max`, hints, an `UPPERCASE` field, disabled fields Word computes, a disabled check box) | 8 each: a read (which box is checked, a `max`, the chosen option, a drop-down's options), a write from a brief (the whole form filled in), fill several empty fields / check and uncheck / choose an option / clear a field / fill a field in a table cell / change a number, a refusal (longer than `max`, an option not offered, a disabled field) |

The two candidate guides are the same length and never mention each other. Both share the Document basics a docx
text already has, including formatting spans `[text]{color=…}`, and what a form field is, what never changes and
what is refused. Every seed puts fields right next to formatting spans (`[필수]{color=#C00000}`,
`[(500자 이내)]{size=9pt}`) and next to literal brackets in prose or cells (`[별표 1]`, `[필수]`, `[복수]`,
`[검정]`, `[고객센터]`). That is B's risk: a field written as formatting, `[x]` without its braces read as text,
and braces after a space read as a paragraph's. A's risk is length and closing: every text field and drop-down
needs its `</field>`, and a check box must close itself.

## The kit

- `content.py`: the seed forms, the task wording and the intended results, written once in a form that belongs
  to neither syntax. Each edit task is a small function that sets field values on a copy of the seed.
- `guides.py`: the syntax guide for each candidate. The shared part is identical for A and B. The two
  candidate parts have the same structure and the same length. They are rendered into `guides/*.md`.
- `build.py`: renders every seed, write-gold and edit-gold in both syntaxes. It asserts that the A and B
  renderings parse to the same model (GetPut on the text). It derives gold edits from a line diff. Then it
  writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. Each unit carries the seed's
  fields (`fields`: name, kind, values, value) that answers are checked against.
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 8's, unchanged but for the round). `summarize.py`: prints the tables for
  RESULTS.md, re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round10 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`.

There are **6 units** (`r10-forms-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`.

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate, with
  every field checked against the seed's fields, as hanji would refuse the edit:
  - the field is written in the candidate's form, closed as the candidate closes it, with known attributes
    only;
  - its name is one of the seed's and occurs once (adding a field, renaming one or writing one twice is
    refused); its kind, `type`, `max`, `format`, `options`, `hint` and `disabled` are the seed's;
  - its value fits: no longer than `max`, a number in a `number` field, a date in a `date` field, one of the
    `options` in a drop-down, `x` or a space in a check box, and unchanged in a `disabled` field.

  A field may be deleted; it then is missing from the parse and the task does not land. A `|` inside a table
  cell is written `\|` (a drop-down's options in a cell), as hanji writes it.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes and case are ignored.
  - A write or edit lands when it parses to the same model as the gold. Whitespace is collapsed, whitespace next
    to a field or a span is not compared, a field's values are compared in any order, and a paragraph left
    empty counts as removed. A value in a field with a case `format` is compared after that case is applied,
    so `kim dawon` and `KIM DAWON` both land in an `UPPERCASE` field, as Word applies it. Under B a text field
    written `[ ]{…}` reads as empty, and `[X]` checks a box.
  - A refusal lands only on the refusal task. A refusal task done anyway is `not_refused`, and also carries
    the flag of what hanji would refuse (`over_max`, `not_an_option`, `disabled_field`, `changed_field`).
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–9.
- **flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `wrong_syntax` (the other candidate's form: a
  `<field>` tag under B, a `{field=…}` span under A), `unclosed_tag` (A: a text field or drop-down without
  `</field>`, a check box not closed by `/>`, a stray `</field>`), `stray_marker` (B: a `{field=…}` that does not
  follow a closing bracket), `invented_field` (a name the seed does not have, or written twice),
  `changed_field` (a field's kind, `type`, `max`, `format`, `options`, `hint` or `disabled` changed),
  `bad_value` (a non-number in a number field, a non-date in a date field, a check box holding anything but
  `x` or a space, a `max` that is not a number), `over_max`, `not_an_option`, `disabled_field` (a disabled
  field's value changed), `invented_attr`, `missing_attr`, `unknown_tag`, `bad_table`, `no_change`,
  `not_landed`, `brief_unmet`, `wrong_refusal`, `not_refused`, `bad_refusal`, `missing_answer`,
  `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round10
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r10
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r10 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r10-forms-A-1 runs/r10-forms-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
