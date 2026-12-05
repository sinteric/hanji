# Fluency test results, round 14

## Round 14 — 2026-12-05

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 6 units, 48 tasks × 3 models = 144 answers. Every call returned parsed JSON. **One
answer was invalid on the first try** (143/144 valid), under B; the fix round sent it back with the validator's
error, and it landed.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Results

| cand | landed, first try | after one fix round | invalid, first try | answer chars | syntax flags, first try |
|---|---|---|---|---|---|
| A | 72 / 72 | 72 / 72 | 0 | 8,960 | none |
| B | 71 / 72 | 72 / 72 | 1 | 8,413 | none |

B's answers are 6.1% shorter than A's (8,413 against 8,960 chars).

No valid answer missed, and nothing doable was refused. By model, B is 10.3% shorter for Sonnet 5.5 (2,439
against 2,718) and 9.8% for Sonnet 4.6 (3,262 against 3,615), and A is 3.1% shorter for Haiku 5.5 (2,627 against
2,712). The difference is the tag: a slide number is `<field type=slidenum/>` (22 chars) under A and
`<slidenum/>` (11) under B, a date `<field type=datetime4/>` (23) against `<date type=datetime4/>` (22), and
most fields in the tasks are slide numbers. Every refusal refused with the right reason: PowerPoint has no field
for the number of slides or a file name, no date type shows the year alone (one answer named `datetime6`, year
and month, as the closest), and a field cannot go in a picture's alt text.

### Every miss

- **Haiku 5.5, B seed 1, `report1-e1` (a typed slide number made a field), invalid on the first try
  (`edit_no_match`).** The answer's `old` was `::number box="678 500 216 29"::` and the line `4`: the marker
  without its `font="맑은 고딕" size=12pt color=tx1`, so it did not occur in the file. Its `new` was the gold's
  `<slidenum/>` under that marker. The fix round copied the whole marker into `old` and `new` and landed. A copy
  of the marker, not the field's syntax; under A the same task landed for all three models.

Neither candidate's own risks occurred. Under A no `<field>` had a type PowerPoint does not have (both refusals
of a field PowerPoint lacks were refused, not written as `type=slidecount` or `type=filename`) and none lacked a
type; under B no `<slidenum/>` carried an attribute, no `<date/>` lacked its type, and no tag was made up for a
missing field. No answer used the other candidate's tag.

Neither form was confused with a typed number or date, which the seeds hold beside the fields: the typed date on
seed 1's title slide was edited as text by all six model–candidate pairs (no answer turned it into a field), the
read of which page boxes hold a field (seed 2) left out the typed `페이지 3 / 12` every time, and the read of
which slide's number is typed (seed 3) named 회사 소개 every time. Every delete of a slot's only field (two tasks ×
three models × two candidates) took the marker with it. Every date type asked for by its shown form
(`2026/12/5` → `datetime5`, `2026. 12. 5.` → `datetime1`, `2026년 12월 5일` → `datetime4`) was picked from the
guide's list, and every move of the date to the front of its sentence (`training3-e2`) kept its type and the
spaces around it.

### Per model

| model | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|
| sonnet55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 2,718 | 1,040,480 | 8,441 |
| sonnet55 | B | 24 / 24 | 24 / 24 | 0 | 0 | 2,439 | 1,040,471 | 8,238 |
| haiku55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 2,627 | 1,045,573 | 15,162 |
| haiku55 | B | 23 / 24 | 24 / 24 | 1 | 0 | 2,712 | 1,394,868 | 15,989 |
| sonnet46 | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,615 | 807,745 | 34,936 |
| sonnet46 | B | 24 / 24 | 24 / 24 | 0 | 0 | 3,262 | 785,836 | 36,768 |

Tokens include the fix round (Haiku 5.5, B).

### Per task (first try; L landed, x missed, i invalid, r wrong refusal)

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| report1-q1 | L | L | L | L | L | L |
| report1-w | L | L | L | L | L | L |
| report1-e1 | L | L | L | i | L | L |
| report1-e2 | L | L | L | L | L | L |
| report1-e3 | L | L | L | L | L | L |
| report1-e4 | L | L | L | L | L | L |
| report1-e5 | L | L | L | L | L | L |
| report1-r | L | L | L | L | L | L |
| launch2-q1 | L | L | L | L | L | L |
| launch2-w | L | L | L | L | L | L |
| launch2-e1 | L | L | L | L | L | L |
| launch2-e2 | L | L | L | L | L | L |
| launch2-e3 | L | L | L | L | L | L |
| launch2-e4 | L | L | L | L | L | L |
| launch2-e5 | L | L | L | L | L | L |
| launch2-r | L | L | L | L | L | L |
| training3-q1 | L | L | L | L | L | L |
| training3-w | L | L | L | L | L | L |
| training3-e1 | L | L | L | L | L | L |
| training3-e2 | L | L | L | L | L | L |
| training3-e3 | L | L | L | L | L | L |
| training3-e4 | L | L | L | L | L | L |
| training3-r1 | L | L | L | L | L | L |
| training3-r2 | L | L | L | L | L | L |

### Limits

- The round is at the ceiling, as rounds 7, 11, 12 and 13 were: 143 of 144 first answers landed, the one miss a
  copy of a marker, so it separates the candidates on size and on the kind of miss, not on a rate.
- The guide lists the 13 date types with what each shows, so a date's type was looked up, not recalled; a deck
  whose guide or prompt did not list them is not measured.
- Most edits touched one field or one line; the writes from nothing were three per candidate per model (two new
  slides with a date and a slide number in their slots, one new page text box).
- *Insert › Slide Number* and *Insert › Date & Time* in a text box are unprobed
  ([CANDIDATES.md](CANDIDATES.md)); the tasks do not depend on them.
- One run per prompt; the kit's model of a deck, not hanji's engine or PowerPoint.

### Decision: A, the `<field>` tag

The owner chose A on 2026-12-05: a Presentation field whose cached text is blank is `<field type=slidenum/>`, its
`type` PowerPoint's `a:fld type` verbatim; writing the tag creates a field.

- **A landed every task on the first try**, 72 of 72, with no invalid answer.
- **One tag for every field**, as Documents use `<field>` for form fields; any `a:fld` type fits without a new tag.
- **B's answers were 6.1% shorter**, mostly the tag's length; its miss was a copy slip, not the tag.

Settled with the owner on the same day, from probe P4: typing over a field's shown text ends the field, as in
PowerPoint. A field's cached text edited to something else becomes plain text, and the report says so.
