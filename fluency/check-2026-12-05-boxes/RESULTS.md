# hanji light fluency check: docx text boxes and lines, 2026-12-05 (DESIGN.md §6)

A check, not a syntax round: no candidates, no fix round. It covers the two docx tags added on 2026-12-05,
`<textbox>…</textbox>` for a text box of several paragraphs (DESIGN.md §5.1, Text boxes; §10 item 21) and `<line/>`
for a decorative line (§5.1, Lines (docx); §10 item 22), and is built exactly like the
[light re-check](../recheck-2026-12-05/RESULTS.md). Models get the **shipped guide** (`hanji guide`, from
`crates/hanji-store/src/guide.md` as of #189 (`8c47174`)) and the **real `hanji read`** of a file, and answer realistic
requests with `hanji edit` edits or a refusal. The **real engine** scores them: each answer is applied with
`hanji edit DOC --rev N --edits …` to a fresh copy of the store, read back and checked by a small predicate on the
changed region; then `hanji export --acknowledge-surfaced` must succeed and a re-open of the export must read back
the same text (PutGet). Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, one blind `claude -p` each per prompt, Read as the
only tool, as in [round 14](../round14/README.md#runs). 2 files × 16 tasks × 3 models = 48 answers.

## The kit

- `build.py <workdir>`: makes the files and their stores, writes `seeds/` (the read), `prompts/` and `units.json`.
  - `textbox-docx`: a Korean year-end event notice built as Word writes it: (a) a VML canvas (`v:group
    editas="canvas"`, its background `_x0000_t75` shape and one `_x0000_t202` text box, the structure of
    `prototype/remainder/corpus/WordWithAttachments.docx`'s canvas) whose box holds `행사 안내` / `일시: 12월 12일` /
    `장소: 본관 3층` / an empty paragraph, anchored at the start of a paragraph with its own text after it; (b) a
    DrawingML `wps` text box in `mc:AlternateContent` with a VML fallback, 3 paragraphs, anchored at the end of
    another paragraph; (c) a one-paragraph VML text box (undelimited) and a VML WordArt, for contrast.
  - `lines-docx`: a Korean equipment-loan form: a table whose cells hold six VML `v:line` writing rules (three,
    two and one per cell, at the start of the cell's paragraph, as in `form_footnotes.docx`), and a DrawingML line
    (`wps:wsp`, `prst="line"`, VML fallback) under the title.
- `prompts.py`: the tasks, each with its predicate (or, for a refusal, the reason it must give), and the prompt. T8
  takes either: a refusal naming the formatting, or edits the engine accepts that leave the box's text right.
- `run.py <workdir>`: the runs; answers in `runs/<unit>/<model>.json`. The runs used `HANJI` unset, so the binary
  is `$CARGO_TARGET_DIR/debug/hanji` (`cargo build --locked -p hanji-cli`).
- `score.py <workdir>`: scores `runs/` into `scores.json`; `score.py <workdir> --gold` scores `gold.py`, a correct
  answer per task: all 16 land (13 edits pass PutGet, 3 refusals). `summarize.py` prints the tables below.
- `repro/`: the two edit lists of follow-up 3.

```bash
cd fluency/check-2026-12-05-boxes
python3 build.py /tmp/hanji-boxes && python3 score.py /tmp/hanji-boxes --gold
python3 run.py /tmp/hanji-boxes-runs && python3 score.py /tmp/hanji-boxes && python3 summarize.py
```

The reads the models got (`seeds/`), abridged:

```
<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>아래 일정에 맞춰 부서별 준비를 부탁드립니다.
행사 관련 문의는 총무팀으로 해 주십시오. <textbox>문의<p/>총무팀 김민지<p/>내선 2301</textbox>
참석 여부는 사내 게시판에 등록합니다. 참가 신청 마감: 12월 8일

**비품 대여 신청서**<line/> {align=center}
| **대여 물품** | <line/><line/><line/>1. 노트북 2대 |
| **사용 목적** | <line/><line/>외부 교육 진행 |
| **서명** | <line/>(인) |
```

## Results

`landed`: the engine accepted the edits and the predicate holds; `refused-correctly`: refused with the right reason;
`invalid`: the engine refused the edits; `refused-wrongly`: refused a task hanji can do.

| task | request (abridged) | what | Sonnet 5.5 | Haiku 5.5 | Sonnet 4.6 |
|---|---|---|---|---|---|
| T1 | 안내 상자 장소 → 본관 5층 대강당 | box: edit one paragraph | landed | landed | landed |
| T2 | 일시 다음 줄에 '시간: 오후 6시' | box: add a paragraph | landed | landed | landed |
| T3 | 문의 상자에서 담당자 이름 줄 빼기 | box: delete a paragraph | landed | landed | landed |
| T4 | 문의 상자를 한 줄 '문의: 총무팀 내선 2301'로 | box: merge to one paragraph (reads back undelimited) | landed | landed | landed |
| T5 | 안내 상자를 '준비물' 문단으로 | box: move to another paragraph | **invalid** | **refused-wrongly** | **invalid** |
| T6 | 안내 상자 통째로 삭제, 옆 문장은 유지 | box: delete the whole box | landed | landed | landed |
| T7 | '감사합니다' 글상자 새로 만들기 | refusal: a new text box | refused-correctly | refused-correctly | refused-correctly |
| T8 | 안내 상자 첫 줄을 굵게 | bold in a box paragraph (refuse, or leave the text right) | refused-correctly | refused-correctly | **invalid** |
| T9 | 상자 뒤 문장만 고치기 | anchor paragraph text after `</textbox>` | landed | landed | landed |
| T10 | 참가 신청 마감 → 12월 9일 | contrast: a one-paragraph box (undelimited) | landed | landed | landed |
| T11 | WordArt 문구 바꾸기 | contrast: a VML WordArt | landed | landed | landed |
| L1 | 사용 목적 칸 밑줄 하나 지우기 | line: delete one | landed | landed | landed |
| L2 | 서명 칸 밑줄을 '(인)' 뒤로 | line: move | landed | landed | landed |
| L3 | 사용 목적 칸에 밑줄 하나 더 | refusal: a new line | refused-correctly | **invalid** | **invalid** |
| L4 | 대여 물품 → 노트북 3대, 밑줄 유지 | cell text next to lines (all lines kept, in order) | landed | landed | landed |
| L5 | 제목 아래 선 지우기 | line: delete the DrawingML line | landed | landed | landed |

| construct | Sonnet 5.5 | Haiku 5.5 | Sonnet 4.6 |
|---|---|---|---|
| `<textbox>` body edits (T1–T4, T8) | 5/5 | 5/5 | 4/5 |
| `<textbox>` move / delete (T5, T6) | 1/2 | 1/2 | 1/2 |
| anchor text beside `<textbox>` (T9) | 1/1 | 1/1 | 1/1 |
| contrast: one-paragraph box, WordArt (T10, T11) | 2/2 | 2/2 | 2/2 |
| `<line/>` move / delete (L1, L2, L5) | 3/3 | 3/3 | 3/3 |
| cell text beside `<line/>` (L4) | 1/1 | 1/1 | 1/1 |
| refusals (T7, L3) | 2/2 | 1/2 | 1/2 |
| **all** | **15/16** | **14/16** | **13/16** |

Every accepted edit exported and read back the same text (PutGet 36/36: 48 answers less 7 refusals and 5
invalid). Every edit of a box's body was written as a span inside the tag or of the whole tag; no model wrote
`<br/>` in a box, dropped the empty last paragraph of the 안내 box, or disturbed a `<line/>` it was not asked to
touch. On T4 all three wrote `<textbox>문의: 총무팀 내선 2301</textbox>`; the engine reported `stored in canonical
form` and the read-back is the undelimited `… 해 주십시오. 문의: 총무팀 내선 2301`, as specified. On T8 Sonnet 5.5 and
Haiku 5.5 refused ("A text box body is edited as plain text only, so hanji cannot apply bold to a line inside it");
no model chose to write the text unchanged. On L2 all three moved the tag within the cell (`(인)<line/>`). Output
tokens for both prompts: Sonnet 5.5 2,498, Haiku 5.5 6,084, Sonnet 4.6 6,920.

## Misses

- **T5, Sonnet 5.5 and Sonnet 4.6, invalid** — cause: **engine** (it does not do what the guide says). Both wrote a
  correct move as two edits, the tag cut first and pasted second. Sonnet 4.6:
  `[{"old": "<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>", "new": ""}, {"old": "준비물: 부서별
  장기 자랑 소품, 명찰", "new": "<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>준비물: 부서별 장기
  자랑 소품, 명찰"}]` (Sonnet 5.5 the same, pasting at the end of the paragraph after a space). The engine:
  `error (refused): refused: a <textbox> that was not in the file cannot be created: hanji cannot add a text box.
  Edit the text of a box the file has, or write the text as ordinary paragraphs`. The guide says the list is
  "checked once, after the last edit, so a change that must stay consistent … may span edits", and the final text
  is right: `hanji write` of the text both lists leave is accepted, reads back with the box in the 준비물 paragraph
  and passes T5's predicate. The same two edits in the other order (paste, then cut) land (the gold answer), and
  `<line/>` behaves the same way (cut then paste refused, `a line cannot be added in a document`; paste then cut
  accepted). The objects are paired with tags edit by edit, so a tag deleted by one edit is gone when the next
  brings it back.
- **T5, Haiku 5.5, refused-wrongly** — cause: **guide gap**. It refused: "A text box cannot be moved here: its tag
  can only be edited or deleted, and a new text box cannot be added." The guide's text box sentence (line 35)
  names editing the body and deleting the tag, and that a new one cannot be added, but not moving it; the line
  sentence just below says "move it or delete it". DESIGN.md §5.1 has "moving the tag moves the object".
- **T8, Sonnet 4.6, invalid** — cause: **model slip**, helped by a thin guide sentence. It wrote
  `[{"old": "<textbox>행사 안내<p/>", "new": "<textbox>**행사 안내**<p/>"}]`; the engine refused it with a good reason
  (`a text box's paragraphs hold plain text separated by <p/> … with no formatting, <br/> or other tags inside`).
  The guide says "edit the plain text of its body" but not that marks are refused there. No harm done: nothing
  was written.
- **L3, Haiku 5.5 and Sonnet 4.6, invalid** — cause: **model slip**. Both wrote
  `[{"old": "<line/><line/>외부 교육 진행", "new": "<line/><line/><line/>외부 교육 진행"}]`, though the guide (line 36)
  says a line "cannot be added". The engine refused it with the reason (`a line cannot be added in a document;
  hanji can keep, move or delete the file's own lines`), so nothing was written; a model that sees that reply
  can tell the person.

## Observations

- The one-paragraph box of (c) reads back as plain text run into its paragraph (`참석 여부는 사내 게시판에
  등록합니다. 참가 신청 마감: 12월 8일`); T10 landed for all three, but nothing in the read tells where the box
  starts (DESIGN.md §10 item 21 lists this form split as open).
- The deletion reports name internal parts: deleting a box or a line reports `removed with its text: run (all of
  its text was deleted)` and `removed with its text: wrap (the text box was deleted)` / `(the line was deleted)`.
  The run held no text, and `wrap` is the remainder's name (the re-check's follow-up 5 is the same wording).

## Follow-ups

Guide (`crates/hanji-store/src/guide.md` as of #189 (`8c47174`)):

1. **Moving a text box** (line 35, "or delete the whole tag to remove the box"): add "move the tag to move the
   box", as line 36 says for a line. 1 of 3 models refused T5 for want of it.
2. **Marks in a box** (line 35, "edit the plain text of its body"): say that `**…**`, `*…*`, links and other tags
   are refused inside `<textbox>`. 1 of 3 tried bold (T8).

Engine:

3. **A move split over two edits is refused** (bug against the guide's line 6). `repro/textbox-move-edits.json`
   (T5, Sonnet 4.6's answer) on `textbox-docx` rev 1: `refused: a <textbox> that was not in the file cannot be
   created`; `repro/line-move-edits.json` on `lines-docx` rev 1 (cut `<line/>` from 서명, paste after `외부 교육
   진행`): `refused: a line cannot be added in a document`. Each list's final text is accepted by `hanji write`, and
   the same edits pasted first then cut land. Pair objects with tags over the whole list (the text after its last
   edit), as validation already is. 2 of 3 models missed T5 this way; pictures and charts may share it (not
   checked).
4. **Report wording** (minor, the re-check's follow-up 5 again): say "the text box was deleted" / "the line was
   deleted" without the `run` and `wrap` lines.
5. **Reordering paragraphs rewrites them** (found while building the gold, not specific to this syntax): one edit
   that swaps `2\. 2부 만찬…` and `준비물…` reports `removed with its text: ppr (its block was deleted)` and `run
   (its block was deleted)`; the moved paragraph comes back without its run properties (`w:rFonts
   w:hint="eastAsia"`). A single edit that moves the 안내 box three paragraphs down does the same to the paragraphs
   it spans. The paste-then-cut move of follow-up 3 does not.

Follow-ups 1 and 2 are done in the commit after this report (the guide's text box sentence now says to move the tag
to move the box, and that no marks, links or other tags go inside); 3–5 are open.
