# hanji fluency test, round 8: pictures in Documents (DESIGN.md §6)

Pictures are the most widespread `<keep/>` in Documents (9 in docx, 9 in hwpx). The owner approved giving them
a syntax, and the candidates and the behaviours behind them are in [CANDIDATES.md](CANDIDATES.md). The probes
in Word for Mac 16 and Hancom Office for Mac settled those behaviours. Round 8 measures the two candidates; B won, and the results are in [RESULTS.md](RESULTS.md).

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `pictures` | `<picture src="…" width="…pt" height="…pt" alt="…"/>` | `![alt](src){width=…pt height=…pt}` | a docx sales report (an org chart centred, an icon used twice in the text, alt text that is a file path), an hwpx press release (a logo in the header table and a photo, both with Hancom's automatic 개체 설명문; a floating strip at the end), a docx launch proposal (two screenshots on one line, check icons in table cells) | 8 each: a read, a write from a brief, add / move / resize keeping proportions / change alt / delete a picture, a refusal (crop and rotate, wrap and position, border and shadow) |

The two candidate guides are the same length and never mention each other. The seeds repeat things on purpose:
the same icon twice in one report, four identical check icons in one table, and two screenshots on one line. A
paragraph that ends in a picture and also has `{align=center}` is in every seed. That is B's main risk: the
braces right after the image are the picture's, and braces after a space are the paragraph's.

## The kit

- `content.py`: the seed documents, the task wording and the intended results, written once in a form that
  belongs to neither syntax. Each edit task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each candidate. The shared part is identical for A and B. The two
  candidate parts have the same structure and the same length. They are rendered into `guides/*.md`.
- `build.py`: renders every seed, write-gold and edit-gold in both syntaxes. It asserts that the A and B
  renderings parse to the same model (GetPut on the text). It derives gold edits from a line diff. Then it
  writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`.
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 7's, unchanged but for the round). `summarize.py`: prints the tables for
  RESULTS.md, re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round8 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`.

There are **6 units** (`r8-pictures-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`.

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate. That
  means known tags and attributes only, both `width` and `height` or neither, lengths in `pt`, and a
  paragraph's `{…}` holding only `align`.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace is collapsed and a `pt` after a number is
    ignored.
  - A write or edit lands when it parses to the same model as the gold. Whitespace next to a picture is not
    compared, sizes are compared to one decimal (226.67 is 226.7), and a paragraph left empty counts as
    removed.
  - A refusal lands only on the refusal task.
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–7.
- **flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `unknown_tag`, `invented_attr`, `missing_attr`,
  `bad_size`, `wrong_syntax` (a Markdown image under A), `bad_image` (`![` that is not an image under B),
  `unclosed_tag`, `no_change`, `not_landed`, `brief_unmet`, `wrong_refusal`, `not_refused`, `missing_answer`,
  `wrong_answer_kind`.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round8
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r8
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r8 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r8-pictures-A-1 runs/r8-pictures-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
