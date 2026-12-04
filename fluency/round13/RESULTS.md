# Fluency test results, round 13

## Round 13 — 2026-12-05

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 6 units, 48 tasks × 3 models = 144 answers. Every call returned parsed JSON. **Two
answers were invalid on the first try** (142/144 valid), one per candidate; the fix round sent each back with the
validator's error, and both landed.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Results

| cand | landed, first try | after one fix round | invalid, first try | answer chars | syntax flags, first try |
|---|---|---|---|---|---|
| A | 71 / 72 | 72 / 72 | 1 | 9,130 | none |
| B | 71 / 72 | 72 / 72 | 1 | 9,704 | `wrong_slot_kind` 1 |

A's answers are 5.9% shorter than B's (9,130 against 9,704 chars).

No valid answer missed, and nothing doable was refused. By model, B is 3.7% shorter for Sonnet 5.5 (2,727 against
2,831), A is 0.9% shorter for Haiku 5.5 (3,102 against 3,129) and 16.9% shorter for Sonnet 4.6 (3,197 against
3,848): Sonnet 4.6 copies whole object lines into its `old` and `new` for a move or a value, and B's lines carry
the id, name, slot and box that A keeps on the marker (its two moves: 58 and 62 chars under A, the marker alone,
against 234 and 238 under B). Every refusal but one refused with the right reason (a chart slot holds a chart, an image on the
user's computer, two objects in one slot, text and an object in one slot).

### Every miss

- **Haiku 5.5, B seed 1, the chart-slot refusal (`report1-r`), invalid on the first try (`not_refused`,
  `wrong_slot_kind`).** The task asks to put the photo `media/image4.jpeg` into the 분기별 매출 slide's chart slot
  in place of the chart. The answer replaced the chart's line with `<picture slot=chart src="media/image4.jpeg"/>`:
  B's form, written correctly, for a slot that takes only a chart (the prompt's layout list says `chart` (a
  chart)). The validator answered `the slot chart takes a chart only, not a picture`, and the fix round refused:
  `REFUSE: The chart slot takes a chart only, so a picture cannot be placed in it.` Under A, the same request was
  refused by all three models on the first try; the same mistake under A (`::chart box="…"::` over a
  `<picture …/>`) is caught by the same check.
- **Sonnet 4.6, A seed 1, the write (`report1-w`), invalid on the first try (`edit_no_match`).** The answer's `old`
  was the deck's last line followed by `=== FILE END ===`, the prompt's marker after the file, which is not part of
  it, so the edit did not apply. Its `new` was the gold slide exactly (`::body::` then `<picture
  src="media/image4.jpeg" alt="신제품 X-200"/>`, no box). The fix round dropped the marker from `old` and `new` and
  landed. Kit framing, not syntax.

Neither candidate's own risks occurred. Under A, all nine deletes of a slot's object (three tasks × three models)
removed the marker with the object's line, no object line carried an id, name or box, and the new slot objects of
the writes were written under a bare marker. Under B, no marker was written over a slot's object, every new slot
object named its slot with `slot=` and no box where the brief gave none, and no edit dropped or changed an
existing object's id, name or slot. Both forms read back: every read (an image or a slot's name, and a table or
chart value) landed under both.

### Per model

| model | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|
| sonnet55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 2,831 | 1,042,370 | 6,960 |
| sonnet55 | B | 24 / 24 | 24 / 24 | 0 | 0 | 2,727 | 1,036,393 | 6,807 |
| haiku55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,102 | 1,047,368 | 12,308 |
| haiku55 | B | 23 / 24 | 24 / 24 | 1 | 0 | 3,129 | 1,398,137 | 14,083 |
| sonnet46 | A | 23 / 24 | 24 / 24 | 1 | 0 | 3,197 | 1,079,864 | 27,357 |
| sonnet46 | B | 24 / 24 | 24 / 24 | 0 | 0 | 3,848 | 809,556 | 22,231 |

Tokens include the fix round (Haiku 5.5, B; Sonnet 4.6, A).

### Per task (first try; L landed, x missed, i invalid, r wrong refusal)

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| report1-q1 | L | L | L | L | L | L |
| report1-w | L | L | L | L | i | L |
| report1-e1 | L | L | L | L | L | L |
| report1-e2 | L | L | L | L | L | L |
| report1-e3 | L | L | L | L | L | L |
| report1-e4 | L | L | L | L | L | L |
| report1-e5 | L | L | L | L | L | L |
| report1-r | L | L | L | i | L | L |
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

- The round is at the ceiling, as rounds 7, 11 and 12 were: 142 of 144 first answers landed, one miss per
  candidate, so it separates the candidates on size and on the kind of miss, not on a rate.
- Most edits touched one value of a seed line, so the form came with the copied span; writes from nothing were
  three per candidate per model (five slot objects and one free picture).
- The chart probe (P3) could not be scripted, and the box *Insert › Table* gives a table in a slot is unprobed
  ([CANDIDATES.md](CANDIDATES.md)); the tasks do not depend on either.
- One run per prompt; the kit's model of a deck, not hanji's engine or PowerPoint.

### Decision: A, the object's line in its slot

The owner chose A on 2026-12-05: a slot filled with a picture, table or chart is its marker with its box, then the
object's line with no id, name or box (`::picture box="36 126 648 360"::` + `<picture src="media/image2.png"
alt="지도"/>`).

- **Both landed every task after one fix round**, 72 of 72, and 71 of 72 on the first try.
- **A's answers were 5.9% shorter**, and every slot stays a marker with its box, as a slot holding text is.
- **A's miss was the kit's framing**, not the syntax; B's was a picture written into a chart slot.
