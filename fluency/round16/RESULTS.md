# Fluency test results, round 16

## Round 16

**Subjects:** Sonnet 5.5 (`claude-sonnet-5-5`, files `sonnet55-*.json`), Haiku 5.5 (`claude-haiku-5-5`, files `haiku55-*.json`), Sonnet 4.6 (`claude-sonnet-4-6`, files `sonnet46-*.json`). Blind, each unit in a fresh `claude -p` conversation whose only tool was Read (the prompt read from its own file). Re-score with `python3 score.py <unit> <file>`; `python3 summarize.py` reproduces every table here.

| model | decision | cand | landed, first try | after one fix round | invalid, first try | wrong refusals | answer chars | tokens in | tokens out |
|---|---|---|---|---|---|---|---|---|---|
| sonnet55 | pres-diagrams | A | 24 / 24 | 24 / 24 | 0 | 0 | 1,505 | 77,960 | 3,664 |
| sonnet55 | pres-diagrams | B | 24 / 24 | 24 / 24 | 0 | 0 | 1,479 | 77,748 | 4,928 |
| haiku55 | pres-diagrams | A | 24 / 24 | 24 / 24 | 0 | 0 | 1,606 | 81,093 | 8,360 |
| haiku55 | pres-diagrams | B | 23 / 24 | 24 / 24 | 1 | 0 | 1,219 | 111,916 | 15,248 |
| sonnet46 | pres-diagrams | A | 22 / 24 | 22 / 24 | 2 | 0 | 2,072 | 153,159 | 23,247 |
| sonnet46 | pres-diagrams | B | 23 / 24 | 23 / 24 | 1 | 0 | 2,352 | 126,741 | 24,520 |

Per-task landed (first try, three seeds; L landed, x missed, r wrong refusal):

### pres-diagrams

| task | sonnet55 A | sonnet55 B | haiku55 A | haiku55 B | sonnet46 A | sonnet46 B |
|---|---|---|---|---|---|---|
| q1 | LLL | LLL | LLL | LLL | LLL | LLL |
| e1 | LLL | LLL | LLL | LLL | LLL | LLL |
| e2 | LLL | LLL | LLL | LLL | LLL | LLL |
| e3 | LLL | LLL | LLL | LLL | LLL | LLL |
| e4 | LLL | LLL | LLL | LLL | LLL | LLL |
| e5 | LLL | LLL | LLL | LLL | LLL | LLL |
| e6 | LL | LL | LL | LL | LL | LL |
| r | LL | LL | LL | xL | Lx | Lx |
| r1 | L | L | L | L | x | L |
| r2 | L | L | L | L | L | L |


## Reading the results

- **The two candidates tie on landing**: 70 of 72 first-try tasks under each, 70 (A) and 71 (B) after one fix
  round. Every read and every edit landed under both, with no invalid edit: the indent, the closing tag
  (A) and the escapes (B) caused no miss.
- **Every miss is a refusal not made**: Sonnet 4.6 changed the layout (A and B) and wrote a new diagram (A);
  Haiku 5.5 under B put a third level's items beside their parent instead of refusing. The models reach for
  what hanji refuses (another layout, a new graphic), which is worth knowing for the scope.
- **Cost**: A's answers were 2% longer overall (5,183 against 5,050 characters), but its output tokens were
  lower for every model (35,271 against 44,696, 21% fewer). Input tokens are close.
- **B's risk in real text**: node text is prose. In the corpus, `This approach allows us to:` and
  `We apply a readiness rating - RN– 1, R2, R3-4 or R5+` would need `\:`; B's escapes held here because the
  guide called them out, and a missed `\:` is valid but wrong (it makes a node with a child), so it fails
  silently.

### Decision: A, a block

The owner chose A on 2026-12-05: a SmartArt graphic is a `<diagram id="…" name="…" box="…" layout=…>` block, one
list item per node, a two-space indent for a child, `<p/>` between a node's paragraphs, then `</diagram>`.

- **A needs no escaping**: node text is prose, and under B a missed `\:` is valid but wrong, so it fails silently.
- **A's output tokens were 21% fewer**, lower for every model.
- **Both landed the same**: 70 of 72 on the first try, every read and edit landed, and every miss was a refusal
  not made.

A new layout and a new graphic stay refused for now. The models tried both, so the scope may be revisited.
