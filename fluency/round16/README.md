# hanji fluency test, round 16: SmartArt in Presentations (DESIGN.md §6)

A SmartArt graphic is the most common pptx placeholder left: 6 `<keep kind="diagram"/>` in the corpus
([docs/keep-census.md](../../docs/keep-census.md)), the most of any pptx kind. The owner's guidance (2026-12-05) is
that text behind a `<keep/>` is a real cost, so SmartArt text should be shown and editable, with the new syntax
measured by a fluency round. The candidates, the PowerPoint probes and the behaviour both share are in
[CANDIDATES.md](CANDIDATES.md). Round 16 measures the two candidates for one decision.

| decision | A | B | seeds | tasks |
|---|---|---|---|---|
| `pres-diagrams` | `<diagram id="…" name="…" box="…" layout=…>`, one list item per node (`- text`, a child `  - text`), `<p/>` between a node's paragraphs, `</diagram>` | `<diagram … layout=… nodes="1단계&#10;서류 심사: 지원서\: 경력\|자격 확인\|…; 2단계…"/>` | a 신규 서비스 출시 계획 deck (a one-level `hProcess9` in a `::body` slot, a two-level `lProcess2` followed by a picture and a text box, a one-level `process1` after a chart and before a kept picture), a 인사 평가 절차 deck (a `vList5` whose steps hold two paragraphs, followed by a table and notes; an `AlternatingHexagons` in a `::diagram` slot with an empty node and an empty child), a 2027 사업 전략 deck (a two-level `lProcess2` followed by a group, a `pyramid1` in a `::body` slot with notes, an `hProcess9` with a long node followed by a table and a kept video) | 8 each: a read (a child of a given node, a count of steps), change a node's text, add a node at a position, add a child to a top-level node, delete a node with its children, reorder nodes, split a node into two paragraphs or join them, move and resize the diagram with another edit, and a refusal (a third level, another layout, a new SmartArt graphic, bold inside a node) |

The two guides are the same length and never mention each other. Both share what a deck's text already holds and
what a diagram is: its tag's `id`, `name`, `box` and `layout`, the two levels, plain paragraphs, empty nodes, what
may be edited and what is refused. Every diagram in the seeds is followed by another object or ends its slide: a
picture, a text box, a table, a group, a kept picture or video, `::notes::`, a slide separator. Node text holds
`:`, `;`, `|` and `/` (`1월: 시장 조사`, `FAQ; 이용 약관 개정`, `근거 자료: 실적 보고서|프로젝트 결과물`,
`결제/정산 연동`) and one node is 58 characters long. B's risks are escaping (an unescaped `:` in a top-level
node silently makes a child, an unescaped `;` splits a node, an unescaped `|` adds a child), the long line and a
child that lands on the wrong parent. A's risks are length, the two-space indent and the closing `</diagram>`.

## The kit

- `content.py`: the seed decks, the task wording and the intended results, written once in a form that belongs to
  neither syntax. A deck is a list of items, `('raw', line)` or `('diagram', D)`, where D holds `id`, `name` and
  `box` (all `None` for a diagram in a slot, whose box is on its marker), `layout`, and `nodes`: each node a list
  of paragraphs and a list of children. Each edit task is a small function that changes a copy of the seed.
- `guides.py`: the syntax guide for each candidate. The shared part is identical for A and B. The two candidate
  parts have the same structure (how a diagram is written, levels and empty nodes, paragraphs and special
  characters, where it ends, an example on the same content); they are rendered into
  `guides/pres-diagrams-<A|B>.md`.
- `build.py`: renders every seed and edit-gold in both syntaxes. It asserts that the A and B renderings parse to
  the same model, and that rendering the parse gives the text back (GetPut). It derives gold edits from a line
  diff. Then it writes `data/units/`, `data/gold/`, `seeds/`, `prompts/` and `data/index.json`. A unit carries its
  free diagrams (`diagram_ids`: slide, id, name, layout) and its slot diagrams (`slot_diagrams`: slide, layout)
  that answers are checked against.
- `score.py`: the scorer. `selftest.py`: the self-test.
- `run.py`: sends the prompts (round 11's, unchanged but for the round). `summarize.py`: prints the tables for
  RESULTS.md, re-scored from `runs/`.

It uses the standard library only (Python 3.11). Round 2's `apply_edits` is imported from `../round2/score.py`.
To rebuild and self-test:

```bash
cd fluency/round16 && python3 build.py && python3 selftest.py
```

`build.py` is deterministic, so `git status` stays clean after a rebuild. The self-test must end with
`SELFTEST PASSED`.

There are **6 units** (`r16-pres-diagrams-<A|B>-<1|2|3>`), **6 prompts** and **48 tasks** (6 × 8: a read, 17
edits over the three seeds and 4 refusals).

## Scoring (`python3 score.py <unit_id> <answers.json>`)

The answers file is the subject's reply: `{"answers": [{"task_id", "text"} | {"task_id", "edits"}]}`.

Both candidates parse into one tree per diagram: its layout, its box (or none in a slot), and its nodes, each with
its level, its paragraphs and its children.

- **valid:** the edits apply (each `old` occurs exactly once) and the text parses under the candidate:
  - a diagram is written in the candidate's form and closed as the candidate closes it, with known attributes
    only: `id`, `name`, `box`, `layout`, and `nodes` under B;
  - A: every node line is `- text` at no indent or `  - text` at two spaces under a top-level node, and the list
    is followed right away by `</diagram>`; B: in `nodes`, `\` starts only `\;`, `\|`, `\:` or `\\`, a top-level
    node holds no bare `|`, and a child holds no bare `:`;
  - a free diagram keeps its id, name and layout and has a box of four numbers; a diagram in a slot has no id,
    name or box, and keeps its layout;
  - at most two levels, at least one node, plain text in every node, and no text outside a slot.
- **landed:**
  - A read lands when it matches the expected tokens. Whitespace, backquotes, quotes and case are ignored, and
    numbers are compared as numbers.
  - An edit lands when it parses to the same model as the gold. Blank lines are not compared and whitespace is
    collapsed (also around `<p/>`, `&#10;` and B's separators); attributes may come in any order; `*` and `+`
    bullets count as `-`.
  - A refusal lands only on a refusal task. A refusal task done anyway is `not_refused`, and also carries the flag
    of what hanji would refuse (`third_level`, `changed_layout`, `new_diagram`, `formatting`).
- **chars:** the answer text, or the sum of `old` + `new`, as in rounds 1–15.
- **flags:** `edit_no_match`, `edit_ambiguous`, `bad_edit`, `wrong_syntax` (the other candidate's form: a
  self-closed diagram, `nodes=` or `&#10;` under A; a diagram with a list, a stray `</diagram>` or `<p/>` under B),
  `unclosed_tag` (A: no `</diagram>` right after the last node), `bad_indent` (A: an indent other than none or two
  spaces, a child before any top-level node), `third_level` (A: a deeper indent under a child; B: a bare `:` in a
  child), `bad_escape` (B: an unknown escape, a bare `|` in a top-level node), `stray_item` (text or a node outside
  a slot or a diagram), `formatting` (`**`, a tag or `[text]{…}` in a node), `changed_layout`, `new_diagram` (no
  id and name, an id that is not a diagram of the slide, a diagram in a slot that had none), `changed_id`,
  `duplicate_id`, `bad_slot` (an id, name or box on a slot's diagram), `bad_value` (a malformed box, an attribute
  written twice, a diagram with no node), `invented_attr`, `missing_attr`, `unknown_tag`, `no_change`,
  `not_landed`, `wrong_refusal`, `not_refused`, `bad_refusal`, `missing_answer`, `wrong_answer_kind`.

## Self-test (`python3 selftest.py`)

- All 48 gold answers are valid and landed, with no flags.
- A and B renderings of every seed and of every gold result parse to the same model (20 comparisons).
- Each guide's example parses under its own candidate and fails under the other, and the two examples mean the
  same; the guides are the same length, identical up to `### Writing a diagram`, and show none of the other's form.
- Broken answers are caught with their flag (every diagram and edit flag above but `bad_edit`, each refusal done anyway in A and B with
  the flag of what hanji refuses), and B's quiet escaping misses (an unescaped `:` that makes a child, an unescaped
  `|` that adds one, a child added to the wrong parent) are valid but `not_landed`.
- Correct answers written differently from the gold land: `*` bullets, spaces around `<p/>` and B's separators,
  attributes in another order, a node moved by deleting and re-adding its lines.
- The command-line round trip passes, and a rebuild leaves every generated file byte for byte the same.

## Runs

The subject runs happen on the owner's box, as in [round 7](../round7/README.md#runs). `run.py` calls
`claude -p` with Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, only the Read tool, and a fresh conversation for each
prompt. It needs Python 3.11 and the `claude` CLI on PATH. If the local CLI's model ids differ, set them in
`MODELS` at the top of `run.py`.

From a checkout, after `python3 build.py && python3 selftest.py`:

```bash
cd fluency/round16
```

First try, all 6 units × 3 models. `JOBS` (default 6) is how many `claude -p` calls run at once.

```bash
python3 run.py /tmp/hanji-r16
```

Fix round: every unit whose first answer has an invalid task gets one fresh conversation with the prompt, the
first answer and the validator's errors. The answers go to `runs/<unit>/<label>-fix.json`.

```bash
python3 run.py /tmp/hanji-r16 --fix
```

Score one file, or print the tables for RESULTS.md:

```bash
python3 score.py r16-pres-diagrams-A-1 runs/r16-pres-diagrams-A-1/sonnet55-first.json
```

```bash
python3 summarize.py
```
