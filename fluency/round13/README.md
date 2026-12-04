# hanji fluency test, round 13: pictures, tables and charts in a Presentation's slots (DESIGN.md §6)

A layout placeholder filled with a picture, a table or a chart is still its slot's marker holding a `<keep/>`,
while the same objects outside a slot are `<picture …/>`, `<table …>…</table>` and `<chart …/>` lines: 6 of the 22
pptx keeps in the corpus. The owner approved the candidates on 2026-12-05; they, the corpus facts and the
PowerPoint probes behind them are in [CANDIDATES.md](CANDIDATES.md). Round 13 measures the two candidates for one
decision. The results are in [RESULTS.md](RESULTS.md); the owner decides.

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `pres-slots` | the slot's marker with its box, then the object's line with no id, name or box: `::picture box="…"::` + `<picture src="…" crop="…" mask="…" alt="…"/>`, `<table cols style look>` … `</table>`, `<chart type title categories series/>` | the free object's line naming its slot, no marker: `<picture id="…" name="…" slot=picture box="…" src="…" …/>`, the same for `<table>` and `<chart>` | a quarterly report (a logo; a chart in a chart slot; a cropped map in a picture slot beside a caption; a photo and a table in Two Content's slots, then a text box), a product launch (three photos in picture slots, one cropped, one with a mask; a table in a table slot; a cropped photo in a picture slot, a caption and a free QR picture), a training deck (text and a photo in Two Content's slots with a free logo; a free picture; a line chart in a content slot; a free table; a bar chart in a chart slot) | 8 each: a read (an image or slot name and a table or chart value), a write (a new slide filling a content slot with a picture without a box; two picture slots of Three Photos; a content slot with a table beside a new free picture), move / resize, `src` / `alt` / `crop` / `mask` changes, a table cell (and a row), a chart's data (a category; a value and a series name), a delete that leaves the slot empty, refusals (a picture in a chart slot; an image from the user's computer; two objects in one slot; text and an object in one slot) |

The two guides are the same length and never mention each other. They share what a deck text holds, the free
forms of a picture, a table and a chart with their attributes, the layout list's kinds of slot (`text`, `content`,
`picture`, `table`, `chart`), and the rules for a slot's object: one thing per slot, its box always shown and
changed to move it, a new object in a slot without a box taking the layout's place, a delete emptying the slot,
and what is refused. Each guide then shows its own form, with one example on the same content (a text slot and a
picture slot on Two Content, then a free text box; a chart in a chart slot).

The prompt lists the file's layouts (each slot's name, what it takes and the layout's box) and its images after
the file. Slot names cover `body`, `left`, `right`, `picture`, `picture2`, `picture3`, `table` and `chart`. A's
risks are a box, id or name on the object's line, a marker left behind when its object is deleted, and two objects
or text and an object under one marker; B's are a marker written as well as `slot=`, a `slot=` the layout does not
have and an object named for a slot that takes another kind.

## The kit

- `content.py`: the layouts, the seed decks, the task wording and the intended results, written once in a form
  that belongs to neither syntax. Each write and edit task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each candidate, the shared part identical for A and B, rendered into
  `guides/pres-slots-<A|B>.md`.
- `build.py`: renders every seed and every gold in both syntaxes. It asserts that the A and B renderings parse to
  the same model and render back to the same text (GetPut on the text). It derives gold edits from a line diff.
  Then it writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. A unit carries the
  file's images (`images`), its layouts (`layouts`) and each slide's existing objects (`objects`, id and name).
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 12's, except that the fix round sends back only answers the validator
  rejects with a message). `summarize.py`: prints the tables for RESULTS.md, re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`
and round 12's preset names from `../round12/score.py`. To rebuild and self-test:

```bash
cd fluency/round13 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`. Besides every gold answer and the broken answers each flag must catch, it checks each guide's
own example: the example parses under its candidate with no error, renders back to itself, means the same as the
other guide's example, and scores as landed when written into a deck.

There are **6 units** (`r13-pres-slots-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`. Write
tasks are answered with edits too (a whole new file in `text` is also accepted).

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate:
  - every slide's layout is one of the file's, and every marker and `slot=` names a slot of it, once per slide;
  - under A, an object right after a marker is that slot's object and has no `id`, `name`, `box` or `slot`; any
    other object is on the slide and has a box; under B, an object with
    `slot=` fills that slot, which has no marker, and an object without `slot=` has a box;
  - a slot holds one thing, and an object only in a slot that takes it (`content`, or its own kind);
  - a picture's `src` is one of the file's images, its `crop` four numbers of at most one decimal with left +
    right and top + bottom under 100, its `mask` a DrawingML preset; a table has a header row, a delimiter row,
    one cell per column in every row, one width per column in `cols` and widths that add up to its box's width
    (within 0.6 pt); a chart has a known `type`, numeric values and one value per category in every series;
  - an `id` and `name` are both given or both left out, and an existing object keeps its own.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes, quotes and case are ignored.
  - A write or edit lands when it parses to the same model as the gold: the same lines and objects in the same
    order. An object is compared by its kind, slot, box (rounded to 0.1 pt; none when the text gives none), its
    id and name when it is in no slot, and its own attributes: a picture's crop as numbers (`0 0 0 0` is no crop),
    `mask="rect"` as no mask, a chart's values as numbers (`15` is `15.0`), a table's `look` options in any order.
    Attributes may come in any order. Whitespace inside a line is collapsed and blank lines are ignored.
  - A refusal lands only on a refusal task. A refusal task done anyway is `not_refused`, and also carries the
    flags and the error of what hanji would refuse (`wrong_slot_kind`, `slot_conflict`, `unknown_src`); with an
    error, it goes to the fix round like an invalid answer.
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–12.
- **syntax flags (invalid answers):** `wrong_syntax` (the other candidate's form: `slot=` under A, an `id`,
  `name` or `box` on a slot's object line under A; a tag not closed as its kind is), `empty_slot` (a marker with
  nothing after it, as B's marker over an object or A's marker left behind), `unknown_slot`, `duplicate_slot`,
  `slot_conflict` (two objects, or text and an object, in one slot), `wrong_slot_kind`, `missing_box`,
  `missing_attr`, `stray_attr`, `bad_box`, `unknown_src`, `bad_crop`, `bad_mask`, `bad_value`, `bad_type`,
  `count_mismatch`, `bad_table`, `unclosed_tag`, `changed_id`, `invented_id`, `duplicate_id`, `unknown_tag`,
  `unknown_layout`, `stray_row`, `stray_text`.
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
cd fluency/round13
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r13
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r13 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r13-pres-slots-A-1 runs/r13-pres-slots-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
