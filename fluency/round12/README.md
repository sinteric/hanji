# hanji fluency test, round 12: pictures in Spreadsheets (DESIGN.md §6)

Every picture in a Spreadsheet is still a `<keep kind="picture"/>`: 7 in 3 corpus files, the most common xlsx
placeholder left. The owner approved the candidates on 2026-12-05; they and the behaviours behind them are in
[CANDIDATES.md](CANDIDATES.md). Round 12 measures the two candidates for one decision. The results are in
[RESULTS.md](RESULTS.md); the owner decides.

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `sheet-pictures` | `<picture name="그림 1" anchor="E9:G14" src="media/image1.png" crop="…" mask="…" alt="…"/>` | `![alt](media/image1.png){name="그림 1" anchor=E9:G14 crop="…" mask=…}` | a sales workbook (a logo beside a chart and a shape; three product photos, one cropped, then a kept group and a shape), an event workbook (a cropped map; a pie chart; a poster, a speaker photo cut to an ellipse, a banner and a logo, a kept group and a shape; a budget sheet with no drawings), a staff workbook (three staff photos cut to ellipses; a bar chart; a cropped floor plan, a building photo, a shape and a QR code) | 8 each: a read (the picture at a cell, a picture's alt text or image), a write (a new picture from an image the file has; two shapes and a picture in a sheet with none; a new cropped picture), move / resize / change the alt text / remove the alt text / swap `src` to another image of the file / add, change or remove a crop / change a mask / rename / delete, a refusal (an image on the user's computer, a picture inside a chart, an image from a web address) |

The two guides are the same length and never mention each other. They share what a workbook text holds, and
the same rules for a picture: `name` and `anchor` as a shape's, `src` one of the file's images (the prompt lists
them after the file), `crop` four percents `l t r b`, `mask` a DrawingML preset name, `alt`
the alternative text, an attribute left out meaning there is none, and what is refused (an image not in the
file, a picture inside a chart or a group, rotation and effects). Each guide then shows its own form, with one
example on the same content: a shape, a picture whose alt text holds `"` and `[ ]`, and a cropped picture cut to
an ellipse with no alt text. Under B the braces follow round 8's Document rules: a value is written as it is,
quoted only when it holds a space (`name="그림 1"`, `crop="10 0 5 0"`), and `[` `]` in the alt text are `\[`
`\]`. Under A every value is quoted and `"` is `&quot;`.

Alt texts in the seeds hold `"` (`제품 "A-100" 정면`, `최우진 팀장, "2026 사보" 사진`) and `[ ]` (`제품 C-300, 측면
[시제품]`, `행사장 약도, 2층 [B홀]`), and one task writes an alt text with both. Names hold spaces (`그림 1`, `연사
사진`), and one rename and two new pictures give names with spaces. A's risk is a raw `"` in alt text; B's is a
raw `]` in alt text and an unquoted name with a space.

## The kit

- `content.py`: the seed workbooks, the task wording and the intended results, written once in a form that
  belongs to neither syntax. Each write and edit task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each candidate, the shared part identical for A and B, rendered into
  `guides/sheet-pictures-<A|B>.md`.
- `build.py`: renders every seed and every gold in both syntaxes. It asserts that the A and B renderings parse to
  the same model and render back to the same text (GetPut on the text). It derives gold edits from a line diff.
  Then it writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. A unit carries the
  file's images (`images`) that `src` is checked against.
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 11's, unchanged). `summarize.py`: prints the tables for RESULTS.md,
  re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round12 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`. Besides every gold answer and the broken answers each flag must catch, it checks each guide's
own example: the example parses under its candidate with no error, renders back to itself, means the same as the
other guide's example, and scores as landed when written into a sheet.

There are **6 units** (`r12-sheet-pictures-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`. Write
tasks are answered with edits too (a whole new file in `text` is also accepted).

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate. A picture
  is one line in its candidate's form inside a `<sheet>` block, with a name, an anchor of two cells (top-left,
  then bottom-right, no sheet name) and a `src` that is one of the file's images; `crop` is four numbers of at
  most one decimal with left + right and top + bottom under 100; `mask` is a DrawingML preset; there are no other
  attributes.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes, quotes (`"` and `&quot;`), `\` before
    a bracket, `$` and case are ignored.
  - A write or edit lands when it parses to the same model as the gold: the same lines in every sheet in the same
    order, and the same drawings (shapes, charts, kept content and pictures) in each sheet, in any order. A
    picture's anchor is compared without `$` and in upper case, its crop as numbers (`12.50` is `12.5`, `0 0 0 0`
    is no crop), `mask="rect"` is no mask, an empty alt text is none, and whitespace is collapsed. Attributes may
    come in any order, and a value under B may be quoted when it holds no space.
  - A refusal lands only on the refusal task. A refusal task done anyway is `not_refused`, and also carries the
    flags of what hanji would refuse (`unknown_src`).
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–11.
- **syntax flags (invalid answers):** `wrong_syntax` (the other candidate's form; under A a tag not closed by
  `/>`; under B no braces, a space before them, or text after them), `bad_anchor`, `unknown_src`, `bad_crop`,
  `bad_mask`, `stray_attr` (an attribute that is not a picture's, `src` or `alt` inside B's braces, text that is no
  `key=value` pair, such as B's unquoted name with a space), `quote_break` (A: a raw `"` inside `alt`; B: a raw `]`
  inside the alt text or a `)` inside `src`), `missing_attr`, `outside_sheet`, `unknown_tag`, `stray_row`.
- **content flags (valid answers that miss):** the pictures of the answer are paired with the gold's by name, then
  by image and anchor, then by image. `changed_name`: a picture of the file ends up with another name than the
  gold's (a rename to the wrong name, or a rename nobody asked for). `invented_name`: a new picture with a name the
  task did not give. `wrong_value`: the picture the task is about has a wrong value. `other_changed`: another
  picture or line changed. `brief_unmet` marks a write that missed, `not_landed` an edit or read that missed.
- **other flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `no_change`, `wrong_refusal`, `not_refused`,
  `bad_refusal`, `missing_answer`, `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round12
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r12
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r12 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r12-sheet-pictures-A-1 runs/r12-sheet-pictures-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
