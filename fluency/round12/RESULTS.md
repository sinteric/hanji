# Fluency test results, round 12

## Round 12 — 2026-12-05

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 6 units, 48 tasks × 3 models = 144 answers. Every call returned parsed JSON. **One
answer was invalid on the first try** (143/144 valid); the fix round sent that one answer file back, and it
landed.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Results

| cand | landed, first try | after one fix round | invalid, first try | answer chars | syntax flags, first try |
|---|---|---|---|---|---|
| A | 72 / 72 | 72 / 72 | 0 | 8,221 | none |
| B | 71 / 72 | 72 / 72 | 1 | 6,622 | none |

B's answers are 19.5% shorter than A's (6,622 against 8,221 chars).

No answer raised a picture flag (`wrong_syntax`, `bad_anchor`, `unknown_src`, `bad_crop`, `bad_mask`,
`changed_name`, `invented_name`, `stray_attr`, `quote_break`), and no valid answer missed. By model, B is 11.0%
shorter for Sonnet 5.5, 13.8% for Haiku 5.5 and 27.7% for Sonnet 4.6; Sonnet 4.6 copies whole picture lines into
its `old` and `new`, and A's lines are the longer ones. Every refusal refused with the right reason (an image on
the user's computer, a picture inside a chart, an image from a web address), and nothing doable was refused.

### Every miss

- **Sonnet 4.6, B seed 2, the write task (`event2-w`), invalid on the first try (`edit_no_match`).** The task
  adds two shapes and a picture to the 예산 sheet, which has no drawings. Its `old` was `</table>` + `</sheet>`
  followed by `<sheet name="홍보"`: it took 예산 to come before 홍보, but 예산 is the last sheet, followed by
  the data blocks. The edit did not apply, so the scorer read nothing else. The `new` also wrote the picture as
  `{name=행사 로고 anchor=F9:G12}`, a name with a space and no quotes: placed where it belongs, that line is
  invalid too (`stray_attr`: `"로고 anchor=F9:G12" is not a key=value pair`), which is B's own risk. The fix
  round gave back only the `edit_no_match` error; the answer anchored on `</sheet>` + `<data table="Schedule">`
  and quoted the name, `{name="행사 로고" anchor=F9:G12}`, and landed.

B's other risks did not occur: every alt text with `"` and `[ ]` was written with `\[` `\]` and a plain `"` (all
three models on `sales1-e3`), and every rename to a name with a space quoted it. A's risk did not occur either:
every `"` in an alt text was written `&quot;`. Renames and alt changes were mostly edits of the one attribute
(`name="그림 7"` → `name="행사 배너"`), in which the quotes come with the copied span. A new picture's name had to
be quoted from nothing: of the nine under B (three writes × three models, every name with a space), eight were
quoted and the ninth is the slip above.

### Per model

| model | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|
| sonnet55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 2,140 | 1,032,832 | 5,421 |
| sonnet55 | B | 24 / 24 | 24 / 24 | 0 | 0 | 1,904 | 1,032,620 | 5,233 |
| haiku55 | A | 24 / 24 | 24 / 24 | 0 | 0 | 2,318 | 1,008,480 | 10,210 |
| haiku55 | B | 24 / 24 | 24 / 24 | 0 | 0 | 1,999 | 1,008,268 | 9,911 |
| sonnet46 | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,763 | 801,682 | 21,544 |
| sonnet46 | B | 23 / 24 | 24 / 24 | 1 | 0 | 2,719 | 1,070,679 | 19,382 |

Tokens include the fix round (Sonnet 4.6, B).

### Per task (first try; L landed, x missed, i invalid, r wrong refusal)

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| sales1-q1 | L | L | L | L | L | L |
| sales1-w | L | L | L | L | L | L |
| sales1-e1 | L | L | L | L | L | L |
| sales1-e2 | L | L | L | L | L | L |
| sales1-e3 | L | L | L | L | L | L |
| sales1-e4 | L | L | L | L | L | L |
| sales1-e5 | L | L | L | L | L | L |
| sales1-r | L | L | L | L | L | L |
| event2-q1 | L | L | L | L | L | L |
| event2-w | L | L | L | L | L | i |
| event2-e1 | L | L | L | L | L | L |
| event2-e2 | L | L | L | L | L | L |
| event2-e3 | L | L | L | L | L | L |
| event2-e4 | L | L | L | L | L | L |
| event2-e5 | L | L | L | L | L | L |
| event2-r | L | L | L | L | L | L |
| staff3-q1 | L | L | L | L | L | L |
| staff3-w | L | L | L | L | L | L |
| staff3-e1 | L | L | L | L | L | L |
| staff3-e2 | L | L | L | L | L | L |
| staff3-e3 | L | L | L | L | L | L |
| staff3-e4 | L | L | L | L | L | L |
| staff3-e5 | L | L | L | L | L | L |
| staff3-r | L | L | L | L | L | L |

### Limits

- The round is at the ceiling, as rounds 7 and 11 were: 143 of 144 first answers landed, so it separates the
  candidates on size, not on errors.
- Most edits touched one attribute of a seed line, so a quoted name or an escaped bracket usually came with the
  copied span. Writes from nothing were three per candidate per model.
- One run per prompt; the kit's model of a picture, not hanji's engine or Excel.

### Decision: A, the `<picture>` tag

The owner chose A on 2026-12-05: a Spreadsheet picture is `<picture name="그림 1" anchor="E9:G14"
src="media/image1.png" crop="…" mask="…" alt="…"/>` in its sheet's block, the Presentation's tag placed like a
shape.

- **A landed every task on the first try**, 72 of 72, with no invalid answer.
- **Every object in a sheet is then a tag** (`<shape>`, `<group>`, `<chart>`, `<picture>`), and a picture is the
  same tag in a Spreadsheet and a Presentation.
- **B's risk occurred once**: a new picture's name with a space, left unquoted. B's answers were 19.5% shorter.
