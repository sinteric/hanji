# Fluency test results, round 8

## Round 8 — 2026-12-03

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 6 units, 48 tasks × 3 models = 144 answers. The three CLI ids were probed on the
owner's box (`claude -p --model <id> "say ok"`) and accepted as written in `run.py`'s `MODELS` map. Every call
returned parsed JSON. There were **no invalid first answers** (144/144 valid), so the fix round had nothing to send.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Decision: B, `![alt](src){width=…pt height=…pt}`

Both candidates landed every task for every model (72/72 each), so correctness does not separate them. B is
chosen on the measures that do:

- **Size.** B's answers are 15% shorter (9,193 against 10,804 characters over the three models); every model
  wrote fewer characters under B.
- **Habit.** B is the Markdown image models already write, and the Document's rule is Markdown where Markdown has
  the thing (footnotes, emphasis). A's risk, a model writing `![…](…)` by habit, did not show here only because
  the guide was in the prompt; B removes it.
- **B's risks did not occur.** No answer dropped the braces when adding a picture, put a space before them,
  wrote `size=`, or confused the picture's braces with the paragraph's `{align=center}`, which every seed has
  after a picture.

The answers were read, not only scored: adds, resizes, writes and refusals are what the briefs ask, and resizes
kept proportions to one decimal (340 × 226.7, 270 × 210.6). The ceiling result means this round cannot rank the
models or show where either syntax breaks; it shows both are easy, and B is cheaper.

### Landed

| model | decision | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|---|
| sonnet55 | pictures | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,431 | 1,029,902 | 8,088 |
| sonnet55 | pictures | B | 24 / 24 | 24 / 24 | 0 | 0 | 2,522 | 926,916 | 6,457 |
| haiku55 | pictures | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,395 | 984,794 | 12,817 |
| haiku55 | pictures | B | 24 / 24 | 24 / 24 | 0 | 0 | 3,087 | 984,622 | 12,872 |
| sonnet46 | pictures | A | 24 / 24 | 24 / 24 | 0 | 0 | 3,978 | 799,341 | 24,233 |
| sonnet46 | pictures | B | 24 / 24 | 24 / 24 | 0 | 0 | 3,584 | 799,248 | 23,486 |

Per-task landed (first try, three seeds; L landed, x missed, r wrong refusal):

### pictures

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| q1 | LLL | LLL | LLL | LLL | LLL | LLL |
| w | LLL | LLL | LLL | LLL | LLL | LLL |
| e1 | LLL | LLL | LLL | LLL | LLL | LLL |
| e2 | LLL | LLL | LLL | LLL | LLL | LLL |
| e3 | LLL | LLL | LLL | LLL | LLL | LLL |
| e4 | LLL | LLL | LLL | LLL | LLL | LLL |
| e5 | LLL | LLL | LLL | LLL | LLL | LLL |
| r | LLL | LLL | LLL | LLL | LLL | LLL |

