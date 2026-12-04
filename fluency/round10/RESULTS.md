# Fluency test results, round 10

## Round 10 — 2026-12-04

**Subjects:** Claude Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Claude Haiku 5.5
(`claude-haiku-5-5`, files `haiku55-*.json`), Claude Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`).
Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file,
[README.md](README.md#runs)). 6 units, 48 tasks × 3 models = 144 answers. Every call returned parsed JSON. There
were **no invalid first answers** (144/144 valid), so the fix round had nothing to send.

Re-score any answer with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

### Decision: A, `<field name="…" …>value</field>`

A landed 71 of 72 tasks and B 72 of 72. No answer under either was invalid or raised a syntax flag
(`wrong_syntax`, `unclosed_tag`, `stray_marker`, `invented_field`, `changed_field`). A's one miss is content, not
syntax: Haiku 5.5, writing seed 3's order form again from a brief, left one check box the brief asked for
unticked (`brief_unmet`). B's answers were 22% shorter (18,299 against 23,684 characters over the three models).

The owner chose A on 2026-12-04:

- **One tag for every form field.** `<field>` is the tag §5.1 already reserves for form fields, so Word's content
  controls and Hancom's 누름틀 can take it later without a second syntax.
- **No shared syntax.** A field never looks like a formatting span. B's `[value]{field=…}` uses the braces a
  docx run's formatting uses (`[text]{color=…}`), which every seed put next to a field.
- **The size gap is small in practice.** A field is short; the difference is the tag's name and closing tag.

B's risks did not occur here: no answer wrote a field as formatting, dropped the braces from `[x]`, or put a space
before them. The answers were read, not only scored: fills respect `max`, the refusals give the field's reason
(a value over `max`, an option not offered, a disabled field), and check boxes change only the boxes asked for.

### Landed

| model | decision | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|---|
| sonnet55 | forms | A | 24 / 24 | 24 / 24 | 0 | 0 | 7,923 | 1,032,385 | 8,846 |
| sonnet55 | forms | B | 24 / 24 | 24 / 24 | 0 | 0 | 6,011 | 1,030,381 | 9,685 |
| haiku55 | forms | A | 23 / 24 | 23 / 24 | 0 | 0 | 7,809 | 1,037,383 | 17,774 |
| haiku55 | forms | B | 24 / 24 | 24 / 24 | 0 | 0 | 5,756 | 1,037,113 | 15,573 |
| sonnet46 | forms | A | 24 / 24 | 24 / 24 | 0 | 0 | 7,952 | 800,050 | 27,060 |
| sonnet46 | forms | B | 24 / 24 | 24 / 24 | 0 | 0 | 6,532 | 799,822 | 15,165 |

Per-task landed (first try, three seeds; L landed, x missed, r wrong refusal):

### forms

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| q1 | LLL | LLL | LLL | LLL | LLL | LLL |
| w | LLL | LLL | LLx | LLL | LLL | LLL |
| e1 | LLL | LLL | LLL | LLL | LLL | LLL |
| e2 | LLL | LLL | LLL | LLL | LLL | LLL |
| e3 | LLL | LLL | LLL | LLL | LLL | LLL |
| e4 | LLL | LLL | LLL | LLL | LLL | LLL |
| e5 | LLL | LLL | LLL | LLL | LLL | LLL |
| r | LLL | LLL | LLL | LLL | LLL | LLL |

