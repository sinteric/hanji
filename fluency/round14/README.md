# hanji fluency test, round 14: slide numbers and dates with no text yet (DESIGN.md §6)

A pptx text field (`a:fld`: a slide number, a date) whose cached text is blank is shown today as an inline
`<keep kind="field"/>`, while one with cached text is shown as that text: 7 of the pptx keeps in the corpus, all
slide number placeholders of `onlyoffice-sample.pptx`. The owner approved the candidates on 2026-12-05; they, the
corpus facts and the PowerPoint probes behind them are in [CANDIDATES.md](CANDIDATES.md). Round 14 measures the
two candidates for one decision. The results are in [RESULTS.md](RESULTS.md); the owner decides.

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `pres-fields` | one tag, `<field type=slidenum/>`, `<field type=datetime1/>` | one tag per kind, `<slidenum/>`, `<date type=datetime1/>` | a quarterly results report (a typed date on the title slide, slide number fields in number slots, a date field in a date slot and a typed slide number, a contact text box), a product launch plan (page text boxes `페이지 N / 12`, two with a slide number field and one typed, a dated note), a training deck (a date field in a date slot and in a body paragraph, slide number fields in number slots, a typed one beside a logo picture) | 8 each: a read (a slot or slide and a date type, or which page boxes hold a field), a write (a new slide with a date and a slide number in its slots, or a new page text box), a typed number made a field, a typed date edited as text, a date's type changed, a field deleted with its slot, a field added mid-sentence, in the notes or in a new date slot, a field moved within a sentence, `/ 12` changed around fields, refusals (a total slide count, a year-only date, a field in alt text, a file name field) |

The two guides are the same length and never mention each other. They share what a deck text holds, what a
field is (text PowerPoint fills in and keeps up to date), that a filled-in field shows as ordinary text, where a
tag may go, how to delete and move one, the 13 date types with what each shows in a Korean deck (probed), and
what is refused. Each guide then shows its own form, with one example on the same content (a date mid-sentence in
a body paragraph, a date slot, a number slot, a page text box).

The prompt lists the file's layouts (each slot's name and the layout's box, the `date`, `footer` and `number`
slots included) and its images after the file. A's risk is a `type` PowerPoint does not have; B's are an
attribute on `<slidenum/>`, a `<date/>` without a type and a tag for a field PowerPoint does not have. Both can
confuse a typed number or date with a field: the seeds hold both, and the tasks ask for each.

## The kit

- `content.py`: the layouts, the date types, the seed decks, the task wording and the intended results, written
  once in a form that belongs to neither syntax (a field is `{{slidenum}}`, `{{datetime4}}`). Each write and edit
  task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each candidate, the shared part identical for A and B, rendered into
  `guides/pres-fields-<A|B>.md`.
- `build.py`: renders every seed and every gold in both syntaxes. It asserts that the A and B renderings parse to
  the same model and render back to the same text (GetPut on the text). It derives gold edits from a line diff.
  Then it writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. A unit carries the
  file's images (`images`), its layouts (`layouts`) and each slide's existing objects (`objects`, id and name).
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 13's). `summarize.py`: prints the tables for RESULTS.md, re-scored from
  `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round14 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`. Besides every gold answer and the broken answers each flag must catch, it checks each guide's
own example: the example parses under its candidate with no error, renders back to itself, means the same as the
other guide's example, and scores as landed when written into a deck.

There are **6 units** (`r14-pres-fields-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`. Write
tasks are answered with edits too (a whole new file in `text` is also accepted).

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate:
  - every slide's layout is one of the file's, every marker names a slot of it, once per slide, and has text
    after it;
  - every line of text is in a slot, a text box or the notes;
  - a field is the candidate's tag, closed by `/>`: under A `<field type=…/>`, under B `<slidenum/>` with no
    attribute or `<date type=…/>`; its type is one PowerPoint computes (`slidenum`, `datetime`,
    `datetime1`–`datetime13`, `datetimeFigureOut`; under B's `<date>`, the date types);
  - no field inside an attribute or a marker;
  - an object (`<shape>`, `<picture>`, `<keep>`) has a box, a picture's `src` is one of the file's images, an
    `id` and `name` are both given or both left out, and an existing object keeps its own.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes, quotes and case are ignored.
  - A write or edit lands when it parses to the same model as the gold: the same lines in the same order, a field
    compared by its type wherever it sits in its line. An object's and a marker's attributes are compared in any
    order (a box to 0.1 pt), text with its whitespace collapsed; blank lines are ignored.
  - A refusal lands only on a refusal task. A refusal task done anyway is `not_refused`, and also carries the
    flags and the error of what hanji would refuse (`bad_type`, `unknown_tag`, `field_in_attr`); with an error,
    it goes to the fix round like an invalid answer.
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–13.
- **syntax flags (invalid answers):** `wrong_syntax` (the other candidate's tag), `unknown_tag`, `bad_type`,
  `missing_attr`, `stray_attr`, `unclosed_tag` (a field not closed by `/>`), `field_in_attr`, `unknown_slot`,
  `duplicate_slot`, `empty_slot` (a marker with no text, as one left behind when its field is deleted),
  `missing_box`, `bad_box`, `unknown_src`, `changed_id`, `invented_id`, `duplicate_id`, `unknown_layout`,
  `stray_text`, `bad_object`, `bad_front_matter`.
- **content flags (valid answers that miss):** `brief_unmet` marks a write that missed, `not_landed` an edit or
  read that missed; the detail names the first difference from the gold.
- **other flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `no_change`, `wrong_refusal`, `not_refused`,
  `bad_refusal`, `missing_answer`, `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round14
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r14
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r14 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r14-pres-fields-A-1 runs/r14-pres-fields-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
