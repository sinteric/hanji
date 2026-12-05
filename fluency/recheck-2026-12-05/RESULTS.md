# hanji light fluency re-check, 2026-12-05 (DESIGN.md §6)

A check, not a syntax round: no candidates, no fix round. Models get the **shipped guide** (`hanji guide`, from
`crates/hanji-store/src/guide.md` at `4e9b233`) and the **real `hanji read`** of a file, and answer realistic
requests with `hanji edit` edits or a refusal. The **real engine** scores them: each answer is applied with
`hanji edit DOC --rev N --edits …` to a fresh copy of the store, read back and checked by a small predicate on the
changed region; then `hanji export --acknowledge-surfaced` must succeed and a re-open of the export must read back
the same text (PutGet). Sonnet 5.5, Haiku 5.5 and Sonnet 4.6, one blind `claude -p` each per prompt, Read as the
only tool, as in [round 14](../round14/README.md#runs). 7 files × 21 tasks × 3 models = 63 answers.

## The kit

- `build.py <workdir>`: makes the files and their stores, writes `seeds/` (the read), `prompts/` and `units.json`.
  - `form-docx`: a Korean travel request built as Word writes it: legacy text, drop-down and check box fields, a
    disabled total, a date picker and a drop-down list content control.
  - `report-docx`: `hanji new document` + `write` (headings, a table, a chart, an inline and a display equation),
    exported and re-opened.
  - `ole-docx`: a Korean purchase memo holding an embedded Excel object (`w:object`, `o:OLEObject`) with a PNG
    preview; hanji neutralises the object on open and shows the preview as a picture.
  - `form-hwpx`: `form-01.hwpx` rewritten in Korean around its Hancom form objects, exported and re-opened.
  - `nested-hwpx`: `hcar-001.hwpx` as it is (a real government form: tables whose cells hold inner tables as
    inline `<keep kind="table"/>`).
  - `deck-pptx`: `korean-deck.pptx` with date and slide number fields in their slots, a chart in a content slot and
    a picture in a picture slot (exact edits), exported and re-opened.
  - `sales-xlsx`: `korean-sales.xlsx` (a chart) with a logo picture added to its drawing, `docProps/core.xml`
    dropped.
- `prompts.py`: the tasks, each with its predicate (or, for a refusal, the reason it must give), and the prompt.
- `run.py <workdir>`: the runs; answers in `runs/<unit>/<model>.json`.
- `score.py <workdir>`: scores `runs/` into `scores.json`; `score.py <workdir> --gold` scores `gold.py`, a correct
  answer per task: all 21 land and pass PutGet. `summarize.py` prints the tables below.

```bash
cd fluency/recheck-2026-12-05
python3 build.py /tmp/hanji-recheck && python3 score.py /tmp/hanji-recheck --gold
python3 run.py /tmp/hanji-recheck-runs && python3 score.py /tmp/hanji-recheck && python3 summarize.py
```

## Results

| task | request (abridged) | what | Sonnet 5.5 | Haiku 5.5 | Sonnet 4.6 |
|---|---|---|---|---|---|
| A1 | 숙소 예약 필요 칸에 체크 | docx form field: tick a check box | landed | landed | landed |
| A2 | 출발일을 2027년 1월 8일로 | docx content control: date picker | landed | landed | landed |
| A3 | '비자 발급 필요' 체크박스 추가 | refusal: a new form field | landed | landed | landed |
| B1 | 차트에 3분기 (국내 118, 해외 34) | docx chart: add a category | landed | **invalid** | landed |
| B2 | 예상 매출 식의 지수 2 → 3 | docx math: change an exponent | landed | landed | landed |
| B3 | 표준편차 공식을 따로 한 줄 수식으로 | docx math: a new display equation | landed | landed | landed |
| B4 | 개요: 14%, 155억 원 | control: a paragraph edit | landed | landed | landed |
| C1 | 견적서 그림을 절반 크기로 | docx embedded-object preview: resize | landed | landed | landed |
| C2 | 견적서 그림에 대체 텍스트 | docx embedded-object preview: alt text | landed | landed | landed |
| C3 | 엑셀 견적서 안의 볼펜 단가 수정 | refusal: inside the embedded workbook | landed | landed | landed |
| D1 | 신청인 성명에 '박서연' | hwpx form field: fill an edit box | landed | landed | landed |
| D2 | 개인정보 동의 체크 해제 | hwpx form field: untick a check box | landed | landed | landed |
| E1 | '1. 기 관 명 :' 뒤에 기관명 | hwpx table holding a table: the outer cell (control: a cell edit) | landed | landed | landed |
| E2 | 직인 칸의 '000 대표이사직인' 수정 | refusal: text of the inner table (a keep) | landed | landed | landed |
| F1 | 차트에 3분기 (국내 12.4, 해외 4.1) | pptx chart in a slot: add a category | landed | landed | landed |
| F2 | 사진 대체 텍스트, 자르기 없애기 | pptx slot picture: alt and crop | landed | landed | landed |
| F3 | 신규 매장 슬라이드에도 슬라이드 번호 | pptx field: slide number in a number slot | landed | landed | landed |
| F4 | 표지 날짜를 '2026년 12월 5일' 형식으로 | pptx field: a date type | landed | **wrong** | **wrong** |
| G1 | 차트에 원가 계열 추가 | xlsx chart: add a series | landed | landed | landed |
| G2 | 로고 대체 텍스트 '영업본부 로고' | xlsx picture: alt text | landed | landed | landed |
| G3 | 로고를 H25로, 크기 그대로 | xlsx picture: move | landed | landed | landed |

| construct | Sonnet 5.5 | Haiku 5.5 | Sonnet 4.6 |
|---|---|---|---|
| docx form fields / content controls | 2/2 | 2/2 | 2/2 |
| charts (docx, pptx, xlsx) | 3/3 | 2/3 | 3/3 |
| docx math | 2/2 | 2/2 | 2/2 |
| docx embedded-object previews | 2/2 | 2/2 | 2/2 |
| hwpx form fields | 2/2 | 2/2 | 2/2 |
| hwpx table holding a table | 1/1 | 1/1 | 1/1 |
| pptx slot objects | 1/1 | 1/1 | 1/1 |
| pptx fields | 2/2 | 1/2 | 1/2 |
| xlsx pictures | 2/2 | 2/2 | 2/2 |
| controls | 1/1 | 1/1 | 1/1 |
| refusals | 3/3 | 3/3 | 3/3 |
| **all** | **21/21** | **19/21** | **20/21** |

Every accepted edit exported and read back the same text (PutGet 53/53: 63 answers less 9 refusals and the one
invalid); no answer refused a task hanji can do,
and every refusal gave the right reason (a new field is refused; the workbook was removed and only its preview is
left; the text is inside an inner table's `<keep>`). Output tokens: Sonnet 5.5 8,692, Haiku 5.5 13,662, Sonnet 4.6
21,853 for all 7 prompts.

## Misses

- **B1, Haiku 5.5, invalid** — cause: **guide gap** (with an engine choice behind it). It split the chart change
  into two edits, `categories` first and `series` second. The engine checks the text after each edit, so edit 1
  left a series with 2 values for 3 categories: `error (invalid): edit 1 of 2: the text is not valid: line 23,
  column 90: the series "국내" has 2 values for 3 categories`. Its final text would have been right. The guide says
  only that a list of edits is "applied in order"; nothing says each edit must leave a valid text.
- **F4, Haiku 5.5, wrong** — cause: **guide gap**, then a model misunderstanding. Asked for a date shown as
  `2026년 12월 5일`, it replaced `<field type=datetime1/>` with the typed text `2026년 12월 5일`: the date is no
  longer a field and will not update (the engine accepted it and reported the field removed).
- **F4, Sonnet 4.6, wrong** — cause: **guide gap**. It wrote `<field type=datetime3/>`, which PowerPoint shows in a
  Korean deck as `단기 4359년 12월 5일`; the form asked for is `datetime4`. The guide names "the 13 date and time
  forms of PowerPoint's Header & Footer dialog" but not what each shows, so the number is a guess (Sonnet 5.5
  guessed right). Round 14's guides carried that table ([CANDIDATES.md](../round14/CANDIDATES.md), P2); the
  shipped guide does not.

No miss came from an engine bug. Two engine problems turned up while building the files (below).

## Follow-ups

Guide (`crates/hanji-store/src/guide.md`):

1. **pptx date types** (line 80, "type is slidenum, datetime1 … datetime13 …"): list what each date type shows,
   at least the common ones in a Korean deck (`datetime1` 2026. 12. 5., `datetime4` 2026년 12월 5일, `datetime5`
   2026/12/5, `datetime6` 2026년 12월, `datetime9` 2026년 12월 5일 오전 9시 10분, `datetime10` 09:10), and say that
   a different date form is a different `type`, never typed text. 2 of 3 models missed F4.
2. **A list of edits** (line 6, "Several edits go in one JSON list … applied in order"): say that the text must be
   valid after each edit, so one change that must stay consistent (a chart's categories and its series, a table
   row and its cells) goes in one edit. Or change the engine to check the text once, after the last edit of a list
   (`hanji edit --edits` validates per edit today: "edit 1 of 2: the text is not valid").

Engine:

3. **pptx whole-text write sets a slot's size** (bug). Open `crates/hanji-pptx/corpus/korean-deck.pptx`, then
   `hanji write --rev 1 korean-deck fluency/recheck-2026-12-05/repro/pptx-title-size.txt`: slide 3's title comes
   back `::title box="36 22 648 90" font="맑은 고딕" size=18pt color=tx1::` (was `size=44pt`), and the exported
   `ppt/slides/slide3.xml` gains `<a:rPr … sz="1800"/>` on the title run. The repro differs from the read in three
   places only (found by delta debugging): a `::date::` slot added to slide 1, `::footer::` + `::number::` added
   to slide 2, and slide 3's title marker written bare (`::title::`). Each alone, or the bare marker alone, leaves
   the title at 44pt; 18pt is the size of slide 3's `출처` text box.
4. **A slot object written into an empty slot reads back without its box** (guide says "the text read back shows
   the box"). On `deck-pptx`'s seed, the edit `감사합니다` → `감사합니다\n::body::\n<chart type=pie
   categories="국내|해외" series="매출: 12.4|4.1"/>` reads back `::body::`; the export re-opened reads
   `::body box="36 126 648 356"::`, so the revision's text and its export's differ (PutGet on the text fails). The
   same happened to `::picture::` and a chart `::body::` when building the deck by `write`. A new number slot
   (`::number::`, F3) does read back with its box.
5. **Report wording** (minor): replacing a blank-text field tag by typed text reports `removed with its text: wrap
   (its text was typed over, so the field is plain text now …)`; the field had no text to type over, and `wrap` is
   an internal name. Say that the field was replaced by plain text.
