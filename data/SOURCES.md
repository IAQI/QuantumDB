# Committee Data Sources

This document describes the source pages used to produce each `committees.csv`
file under `data/conferences/`. Local archive paths for QIP are relative to
`~/Web/qip.iaqi.org/`; for TQC they are relative to `~/Web/tqc.iaqi.org/`.

QCrypt committee provenance is not yet captured here; see
`tools/scrapers/committees/qcrypt.py` for the current source URLs. Exception:
**QCrypt 2026** (Ottawa; Aug 24–28, 2026) committees were taken from the live
site <https://qcrypt.net/2026/team/> (not yet on the `qcrypt.iaqi.org` archive
mirror). Three PC members (Piotr Rydlichowski, Andy Schreier, Joshua Slater)
were added to the page after the first scrape; they were backfilled on
2026-09-26, matching the 36-member list in the PC report.

> **QCrypt 2026 talks + posters** (fetched 2026-09-26 from the live site; pages
> are not stored in the repo — the converter reads `~/Web/qcrypt.iaqi.org/2026/`
> once mirrored, else the live site) are built by `tools/one_off/conf2026/convert_qcrypt_2026.py`
> from `schedule/`, `technical/accepted-papers/` (35 talks + 112 posters with
> abstracts; submission id = `abstract-<id>`), the tutorial/invited/industry
> `sessions/*` pages and `photos_prizes/`. The site prints authors as **initials
> only**; `qcrypt_2026_arxiv_names.py` resolves full names + arXiv ids by title
> search (cache: `raw/arxiv_matches.json`), with a fallback to a unique
> surname+initial match among names already in the repo's CSVs (skipped for
> common surnames; a dominant spelling wins over repo typos/variants). Result
> tags in `notes`: `names=arxiv` (44 rows) / `names=repo_index` (16) — fully
> resolved; `names=initials_new` (41) — leftover initials have no same-surname
> person in the repo (new authors, no duplicate risk); `names=initials_ambiguous
> (<names>)` (45) — those initials match several repo people (mostly common
> surnames) and should be fixed by hand before import to avoid duplicate
> authors. Submission #104 was upgraded to Yu-Huai Li's invited
> talk; #8/#100 were merged into one slot. The site was cloned from the 2025
> one: its `sessions/lecture/{brassard,pan}` pages are 2025 leftovers (not in the
> 2026 schedule, already in `qcrypt_2025/talks.csv`) and are ignored.

> **QCrypt 2026 presenters** (`speakers` column of `qcrypt_2026/talks.csv`): the
> program names presenters only for invited/tutorial/industry slots. For the
> contributed talks they were inferred on 2026-10-29 from the YouTube recordings
> (`@QCrypt2026-OttawaCanada`): the opening title slide (presenter in bold /
> underlined / the only name), else the auto-captions (chair intro, self-intro,
> or exclusion via "joint work with ..."). Decisions + evidence per talk live in
> `qcrypt_2026/raw/video_speakers.json` and are applied by
> `tools/one_off/conf2026/apply_qcrypt_2026_video_speakers.py`; rows are tagged
> `speaker_source=video_title_slide|video_captions` and `speaker_confidence=`.
> Undetermined: "Reliable Entropy Estimation ... Layer-Cake ..." and
> "Non Interactive MPC, (Quantumly) Revisited".

> **QIP 2026 videos + speakers** come from the structured YouTube descriptions
> on `@QIPconferencevideos` (TITLE / SPEAKER / AUTHORS per talk), via
> `tools/one_off/conf2026/qip_2026_videos.py`; 8 program speakers were corrected
> to the co-author who actually gave the talk (tag `speaker_source=video_description`).
> The 4 tutorials (`raw/tutorials.csv`) and the 2 invited plenaries (Boixo,
> Watrous; from their video descriptions) were added as rows.

> **QCrypt student paper prizes** (the `Best Student Paper Award …` values in
> the `award` column of each `qcrypt_<year>/talks.csv`) come from the official
> history page <https://qcrypt.net/2026/history/#student-paper-prizes>
> (2012–2025; Theory/Experiment split from 2017 on). Note: for 2013 that page
> lists the recipient as Tobias Gehring, whereas our talk row and the archived
> 2013 business-meeting page name Tobias Eberle as the speaker — same paper,
> unresolved name discrepancy.

> **QCrypt 2016 talk authors** (`qcrypt_2016/talks.csv`): the 2016 schedule is an
> ad-hoc set of navigation pages the reusable `qcrypt.py` scraper deliberately
> skips, so the 33 contributed/invited/tutorial rows were originally imported with
> empty `speakers`/`authors`. Their author lists were backfilled from the local
> mirror `~/Web/qcrypt.iaqi.org/2016/` (pages `invited-talks.1.html`,
> `contributed-talks.1.html`, `index.html?p=2459.html`, `index.html?p=2510.html`,
> `index.html?p=2524.html`), keyed by the `#surname` anchor recorded in each row's
> `notes`. One-off harvester: `tools/one_off/qcrypt2016_backfill_authors.py`.

> **Business-meeting stats** (`business_meeting.csv`) carry their provenance
> per-fact, inline in each file's `source_type`/`source_url`/`source_date`
> columns. The **Business-Meeting Report Sources** catalog below lists the
> underlying report documents (PC-chair / local-organizer decks, program
> booklets, stat-bearing pages) per conference-year. Many gaps will only be
> fillable by emailing past chairs — those rows use `source_type=email`.

---

# Poster Data Sources

Provenance for each `posters.csv` under `data/conferences/`. Sources are on the
local static mirrors (`~/Web/{qcrypt,qip,tqc}.iaqi.org/`) unless marked *(fetched)*.
Registered in `POSTER_SOURCES` (`tools/scrapers/posters/runner.py`); regenerate with
`scrape_to_csv.py posters --venue <V> --year <Y> --local --force`, import via
`import_from_csv.py talks <dir>/posters.csv`. Earlier years (QCrypt 2011/2013/2016/2018/2020–2025,
QIP 2006–2016/2019/2026, TQC 2019–2025) are documented in the registry itself.

**Recovered 2026-07** (12 conference-years, 2,450 posters):

| Year | Source | Parser | Posters |
|------|--------|--------|---------|
| QCrypt 2012 | `2012/program.html` ("Posters" section) | `parse_qcrypt_2012` | 62 |
| QCrypt 2014 | `2014/program/index.html` (accepted-poster list at the page bottom; "[Area N]" tags) | `parse_qcrypt_2014` | 92 |
| QCrypt 2015 | `2015/index.html?p=25.html` ("Selected Posters" list) | `parse_qcrypt_2015` | 114 |
| QCrypt 2019 | `2019/scientific-program/poster-session-{monday,wednesday}-*/index.html` | `parse_qcrypt_2019` | 144 |
| QIP 2013 | `2013/index.html@p=351.html` (poster schedule) | `parse_qip_2013` | 133 |
| QIP 2014 | `2014/{Monday,Tuesday}Session.html` | `parse_qip_2014` | 259 |
| QIP 2017 | `2017/wp-content/uploads/2017/11/QIP-2017-Posters-Day-{1,2}-*.pdf` | `parse_qip_2017_pdf` | 221 |
| QIP 2018 | `2018/qutech.nl/wp-content/uploads/2018/01/Posters_QIP-2018.pdf` | `parse_qip_pdf_2col` | 261 |
| QIP 2020 | `2020/#/posterSessions` — data hard-coded as a `posterList` JS array in `2020/static/js/app.1ac155286edb3bd13e8f.js` | `parse_qip_2020` | 352 |
| QIP 2021 | `AllPostersQIP2021.pdf` *(fetched into `qip_2021/raw/` from mcqst.de; not on mirror)* | `parse_qip_2021_pdf` | 234 |
| QIP 2023 | `2023/event/13076/page/3896-monday-session.html`, `.../3897-tuesday-session.html` (`.../3898-not-presenting.html` excluded) | `parse_qip_2023` | 483 |
| QIP 2024 | `2024/site/mypage.aspx?pid=263&lang=en&sid=1522.html` (two presenting-session tables) | `parse_qip_2024` | 403 |
| TQC 2022 | `2022/files/2022/07/TQC-2022-Program-FINAL.pdf` ("POSTER SESSION PROGRAM") | `parse_tqc_2022_pdf` | 44 |

**Recovered 2026-07 (batch 2)** (TQC 2015/2016/2017, 145 posters):

| Year | Source | Parser | Posters |
|------|--------|--------|---------|
| TQC 2015 | `2015/program.html` ("Posters" section) | `parse_tqc_span_list` | 19 |
| TQC 2016 | `2016/Programme.html` ("Posters" section) | `parse_tqc_span_list` | 58 |
| TQC 2017 | `2017/contributions.html` ("Posters" section) | `parse_tqc_span_list` | 68 |

Notes:
- **QCrypt 2014** — the dedicated posters page (`2014/posters/`) is a "To be announced" stub, but the
  accepted-poster list is at the bottom of the **program** page (`2014/program/index.html`).
- **QIP 2024** and **QIP 2023** each carry a trailing "Not Presenting" list (accepted-but-absent)
  that is deliberately excluded, matching the presented-posters convention.
- **TQC 2015/2016/2017** — a single `parse_tqc_span_list` handles all three: posters live under a
  `<h2>Posters</h2>` heading, each an `<li>` of `<span class="title">` + `<span class="authors">`
  (2017 is title-first; 2015/2016 authors-first, with 2016 nesting the title *inside* the authors
  span). TQC 2016's page HTML-comments two withdrawn posters ("Covert Quantum Communication",
  "Spin frustration…"); `html.parser` keeps comments as a Comment node so they are excluded (→ 58, not 60).
- **Known imperfect rows** (from source-PDF column merges where pdftotext ran two columns
  together; ~0.1% of rows): QIP 2017 poster 39 (title wraps around the authors → author cell empty,
  import-skipped) and QIP 2021 A.2.13 (title text bleeds into the author cell). The full text is
  present in both, only the title/author boundary is fuzzy.
- **Import author-fold collisions** (importer, not parser): QCrypt 2012 "Towards Wrocław Quantum
  Network" and QCrypt 2019 "An Integrated Photonic Chip" list several initials-only same-surname
  authors (e.g. "M. Jacak", "J. Jacak", …) that the importer's fuzzy matcher folds into one, so the
  authorship insert hits a duplicate-key and the row is skipped. The `posters.csv` rows are correct.

---

# Business-Meeting Report Sources

Catalog of the documents from which `business_meeting.csv` stats were drawn.
Paths are relative to the local static mirrors: `~/Web/qcrypt.iaqi.org/` (QCrypt),
`~/Web/qip.iaqi.org/` (QIP), `~/Web/tqc.iaqi.org/` (TQC). Slide decks are read via
`pdftotext -layout`; `.pptx` via `unzip -p <f> 'ppt/slides/slide*.xml'`. "Derived"
= counted from an official accepted-items list rather than an announced figure.

## QCrypt

| Year | Report source(s) | What was extracted |
|------|------------------|--------------------|
| 2011 | `2011/participants.pdf` (~138-name roster); `2011/box_feeder/booklet.pdf` | registered_participants=140 (baseline; roster corroborates) |
| 2014 | `2014/wp-content/uploads/List-of-participants-QCrypt-2014.pdf` (~216 names) | participant roster only (not yet recorded as a stat) |
| 2015 | `2015/index.html` | talk_submissions=174, talks_accepted=25 |
| 2020 | `2020/slides/slides-pc.pdf` (PC report); `2020/slides/LocalChairQCrypt2020.pdf` (local chair); `2020/slides/OpeningSlides.pdf`; `2020/slides/BusinessQCrypt2020.pptx` (agenda); `2020/slides/Closing.pdf` | talk_submissions=99, talks_accepted=33, posters_accepted=91; registrations stated as ">1000" (virtual — kept in notes) |
| 2021 | `2021/slides/business-meeting.pdf`; `2021/slides/OpeningSlides.pdf`; `2021/slides/ClosingRemarks.pdf` | talk_submissions=137, talks_accepted=29, acceptance_rate=23, posters_accepted=141; ~1000 registrations (virtual — notes) |
| 2022 | `2022/slides/01_PC_Report.pdf`; `2022/slides/02_Local organizers report_business-meeting.pdf` | talk_submissions=121, talks_accepted=33, posters_accepted=130, registered_participants=389, onsite_participants=45; theory/experiment splits in notes |
| 2023 | `2023/slides/QCrypt2023_PC_Report.pdf`; `2023/slides/QCrypt2023_LC_Report.pdf` | talk_submissions=106, talks_accepted=33, acceptance_rate=34, posters_accepted=104, countries_represented=24, registered_participants=206 |
| 2024 | `2024/accepted-papers/index.html`; `2024/sessions/business/index.html` | meeting_date=2024-09-05; talks_accepted=36, posters_accepted=193 (both derived). No PC/LC report deck archived; `2023/slides/QCrypt2024_Org_Report.pdf` is a save-the-date promo with no stats |
| 2026 | Live site (not mirrored): <https://qcrypt.net/2026/sessions/slides/QCrypt%202026-Program%20Committee%20Report.pdf> (PC report); `.../QCrypt%202026-Business%20Meeting%20Report.pdf` (LOC report — registration tables are images, read by eye); `technical/accepted-papers/` | talk_submissions=130 (36 exp / 94 theory) + 68 poster-only, talks_accepted=35, acceptance_rate=26.9, registered_participants=256, countries_represented=24, posters_accepted=112 (derived), meeting_date=2026-08-27 |

## QIP

| Year | Report source(s) | What was extracted |
|------|------------------|--------------------|
| 2010 | `2010/index.html`; `2010/call_submission.html`; `2010/box_feeder/programbooklet` (PDF) | talk_submissions=168, talks_accepted=34, acceptance_rate=20, posters_accepted=140, posters_submitted≈80. Discrepancy: call page says 31 contributed talks vs index's 34 total |
| 2011 | `2011/submissions/index.html`; `2011/images/QIP2011_Booklet.pdf` (PC-chair report) | talk_submissions=187, talks_accepted=35, posters_accepted=156 |
| 2012 | `2012/QIP2012Booklet.pdf` (PC-chair report) | talks_accepted=40, posters_accepted=122 |
| 2013 | `2013/qip2013.pdf` (PC-chair report) | talk_submissions=167, talks_accepted=33 (9 featured), posters_submitted=170, posters_accepted=150 |
| 2019 | `2019/qip2019_accepted_posters.pdf` (poster list); `2019/qip2019_attendees_list.pdf` (roster) | posters_accepted=310 |
| 2023 | `2023/` site (per-fact inline provenance) | registered_participants=1000, talk_submissions=500 |
| 2027 | Pre-conference (2026-12-16): figure reported by the PC's technical operations chair; live site <https://qipconference.org/2027/accepted-papers/>, `accepted-posters/` | talk_submissions=1366 (organizer_report), talks_accepted=224 (207 talk + 17 plenary submissions), acceptance_rate=16.4 (derived 224/1366), posters_accepted=888 (poster-only server) |

No dedicated QIP business-meeting slide decks were archived; pre-2014 stats come
from PC-chair intro letters embedded in the program booklets.

## TQC

| Year | Report source(s) | What was extracted |
|------|------------------|--------------------|
| 2021 | `2021/index.html` | registered_participants=465, countries_represented=37 (virtual) |
| 2022 | `2025/tqc2023/index.html` (second-hand: year-over-year comparison in the 2023 report) | talk_submissions=216 (32 conference + 184 workshop), track_breakdown (incl. 31 poster-only). Acceptance counts not recovered |
| 2023 | `2025/tqc2023/index.html` | talk_submissions=342, talks_accepted=74, posters_accepted=266, full track_breakdown |
| 2024 | `2025/talks-2024/index.html`; `2025/posters-2024/index.html`; LIPIcs foreword `10.4230/LIPIcs.TQC.2024.0` (vol 310); `simplystatic/.../wp-content/uploads/2024/05/TQC-2024-booklet-1.pdf` (pre-event est.) | talk_submissions=460, talks_accepted=92, acceptance_rate=20, posters_accepted=429; foreword adds track_breakdown (44 of 460 also to With Proceedings; 12 of 92 With Proceedings; 19 outstanding posters). Booklet's "~400 in-person" is a pre-event estimate, not stored |
| 2025 | `2025/index.html`; LIPIcs foreword `10.4230/LIPIcs.TQC.2025.0` (vol 350); `simplystatic/.../wp-content/uploads/2025/09/Abstract_Booklet.pdf` | talk_submissions=375, talks_accepted=77, meeting_date=2025-09-17; foreword adds track_breakdown (12 of 77 published in With Proceedings). Poster count conflicts (150+ page vs 200+ booklet — kept in notes) |
| 2026 | LIPIcs foreword `10.4230/LIPIcs.TQC.2026.0` (vol 389); live site <https://tqc-conference.org/2026/accepted-posters/>, `sessions/business/` | talk_submissions=443 (all three tracks), talks_accepted=87 (8 With Proceedings), posters_accepted=289 (derived), meeting_date=2026-09-02. No report deck published |

No PC-chair/local-organizer slide decks were archived for TQC; figures come from
inline HTML, the two recent booklet PDFs, and the LIPIcs proceedings forewords.

**LIPIcs proceedings forewords.** TQC has published in LIPIcs since 2013; the
front-matter PDF (which contains the foreword/preface) is at
`https://drops.dagstuhl.de/storage/00lipics/lipics-vol<NNN>-tqc<YYYY>/LIPIcs.TQC.<YYYY>.<id>/...`
where `<id>` is `0` for 2016+ and `i` for 2013–2015. All 13 forewords (2013–2025)
were checked: **only the 2024 and 2025 forewords state submission/acceptance
counts** — every earlier foreword (2013–2023) only describes the program
structure and lists prior editions, with no numbers. TQC volume map: 2013=022,
2014=027, 2015=044, 2016=061, 2017=073, 2018=111, 2019=135, 2020=158, 2021=197,
2022=232, 2023=266, 2024=310, 2025=350, 2026=389. The 2026 foreword also states
counts (443 submissions / 87 talks / 8 With Proceedings).

---

# QIP

Scraper: `tools/one_off/historical/scrape_qip_historical.py` (archived;
data already populated). The modular replacement is
`tools/scrapers/committees/qip.py`.

## 2027 — Singapore (National University of Singapore)

Pre-conference snapshot (taken 2026-12-16; the conference runs 20–26 Feb 2027:
tutorials Sat 20, AI day Sun 21, main programme Mon 22–Fri 26). No
`qip.iaqi.org/2027/` mirror exists yet, so the sources are the Hugo website's
own repository (local clone `~/Web/qip-website`, live at
<https://qipconference.org/2027/>), read by
`tools/one_off/conf2027/convert_qip_2027.py`:

| CSV | Source in the website repo |
|-----|----------------------------|
| `committees.csv` | `content/2027/team/_index.md` (steering, topic chairs, technical operations chair, PC members, administrative team) + `team/pcchairs/`, `team/core/` |
| `talks.csv` | `data/accepted-papers-2027.json` (224 submissions) + `content/2027/{speakers,sessions}/{invited,tutorial,AI_day}/` |
| `posters.csv` | `data/posters-2027.json` (888 posters; separate poster-only HotCRP, so its pids are another numbering) |

- Never read: `private_data/` (raw HotCRP exports with personal data).
- `team/steering/*.md` is not rendered by the site (another conference's steering
  committee) and is ignored. The 9 topic chairs are `area_chair` with
  `role_title = Topic Chair (<topic>)`.
- Merged submissions keep one row each, tagged `AcceptedAsMerge: merged talk
  (#a/#b) sharing one slot` (as for 2026). All 17 plenaries are `plenary_short`:
  every plenary slot in the draft schedule is a "Short Plenary".
- No schedule, presenters or videos yet. Preskill's keynote and Meiburg's AI-day
  talk have title `TBA`. The AI-day panel (Kretschmer, Vasconcelos) is one
  `invited` row, "AI discussion".
- Author names are mapped to the repo's existing spelling (surname + first given
  name; tagged `name: <site> -> <repo>` in `notes`), plus a few nickname fixes in
  the script's `NAME_FIXES` (e.g. Gregory Meyer → Gregory D. Kahanamoku-Meyer).
  Further variants are in `data/author_aliases.csv`.
- 8 posters share a title with an accepted talk (submitted to both servers);
  they are tagged `also accepted as a talk`.

## 2026 — Riga (University of Latvia)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2026/about/local-organizing-team/` |
| Program | `2026/about/programme-committee/` |
| Steering | `2026/about/steering-committee/` |

Scraper: `scrapers/qip.py` (QIPScraper, fetches programme-committee page)

Posters: `2026/programme/poster-sessions/` (441 posters across two sessions;
presenter underlined per entry). Scraped via `scrape_to_csv.py posters --venue QIP
--year 2026` (`parse_qip_2026`) → `data/conferences/qip_2026/posters.csv`.

---

## 2024 — Taipei (NTU/CYCU/NCKU/NSYSU/NYCU/NTHU)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2024/site/mypage.aspx?pid=239&lang=en&sid=1522.html` |
| Program | `2024/site/mypage.aspx?pid=254&lang=en&sid=1522.html` |
| Steering | `2024/site/mypage.aspx?pid=238&lang=en&sid=1522.html` |

Scraper: `scrape_qip_historical.py` → `parse_2024()` (reads multiple `site/mypage.aspx?pid=*` files)

**Posters**: one author of "Increasing quantum key length" self-entered their name in
Chinese characters on the accepted-posters page (`振浩 余`, given-first). The scraped CSV
keeps it verbatim; `data/author_aliases.csv` maps it to the standard pinyin (Zhenhao Yu)
so the DB canonicalizes to Latin like every other author.

---

## 2023 — Ghent (UGhent)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2023/event/13076/page/3879-local-organising-committee.html` |
| Program | `2023/event/13076/page/3880-program-committee.html` |
| Steering | `2023/event/13076/page/3885-steering-committee.html` |

Scraper: `scrape_qip_historical.py` → `parse_2023()` (reads three separate Indico pages)

---

## 2022 — Pasadena (Caltech)

No local archive copy. Committee data was collected manually.
Source: `qip_2022_committees.csv` — steering committee list (manually compiled).

---

## 2021 — Munich / Virtual (TU Munich)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2021/qip2021/program/committees/` |
| Program | `2021/qip2021/program/committees/` |
| Steering | `2021/qip2021/program/committees/` |

All committees on a single page.
Scraper: `scrape_qip_historical.py` → `parse_2021()`

---

## 2020 — Shenzhen (SUSTech / Peng Cheng Laboratory)

Local archive is a JavaScript SPA (`index.html` with bundled JS only); no committee data is readable from HTML.
Committee data was likely collected from the live website or program book.
Source: `qip_2020_committees.csv` — program committee list.

**Posters**: the SPA renders no HTML, but its full poster list is hard-coded as a
`posterList:[{author,title}]` JS array literal inside the bundle
`static/js/app.1ac155286edb3bd13e8f.js`. `parse_qip_2020` slices that array out of
the raw JS (no rendering needed) → 352 posters. The sibling `acceptedPoster` array
in the same bundle is the contributed-*talks* list (all its titles are already in
`talks.csv`) and is deliberately ignored. Two source records are malformed in the
bundle (one has no title; one — "Stochastic gradient descent for hybrid
quantum-classical optimization" — has its title in the author field) and are dropped.
Three authors of one poster ("Integrated miniaturized magnetometer…") are stored in
Chinese characters in the bundle (`牛刘敏, 柴笑晗 and 马宗敏`); the scraped CSV keeps
them verbatim, and `data/author_aliases.csv` maps them to their published pinyin
(Liumin Niu, Xiaohan Chai, Zongmin Ma — per J. Phys. D 2020, doi:10.1088/1361-6463/ab6af2)
so the DB canonicalizes to Latin like every other author.

---

## 2019 — Boulder (CU Boulder)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2019/program.html#local` |
| Program | `2019/program.html#pc` (section `#pc`) |
| Steering | `2019/program.html#steering` (section `#steering`) |

Source: `qip_2019_committees.csv` — local organizing + program committee.

---

## 2018 — Delft (TU Delft)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2018/qutech.nl/qip2018/aboutqip/index.html` |

Scraper: `scrape_qip_historical.py` → `parse_2018()` (single page listing all committees)

---

## 2017 — Seattle (MSR)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2017/index.html` |

Archive is a single-page Angular/React app; all content including committees is embedded in `index.html`.
Scraper: `scrape_qip_historical.py` → `parse_2017()`

---

## 2016 — Banff (UCalgary)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2016/committees.html` |

Scraper: `scrape_qip_historical.py` → `parse_2016()`

---

## 2015 — Sydney (UTS)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2015/Committees.php.html` |

Scraper: `scrape_qip_historical.py` → `parse_2015()`

---

## 2014 — Barcelona (UB/UAB/ICFO)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2014/cgi-bin/committees.pl.html` |

Scraper: `scrape_qip_historical.py` → `parse_2014()`

---

## 2013 — Beijing (Tsinghua University)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2013/index.html@p=8.html` |

Note: The archive captures the PHP query parameter as part of the filename (`?p=8` → `@p=8`).
Scraper: `scrape_qip_historical.py` → `parse_2013()`

---

## 2012 — Montreal (UdeM)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2012/committee_e.php.html` |

English-language version; French version also archived as `committee_f.php.html`.
Scraper: `scrape_qip_historical.py` → `parse_2012()`

---

## 2011 — Singapore (NUS)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2011/committees/index.html` |

Scraper: `scrape_qip_historical.py` → `parse_2011()`

---

## 2010 — Zurich (ETHZ)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2010/committee.html` |

Scraper: `scrape_qip_historical.py` → `parse_2010()` *(if implemented; else manual)*

---

## 2009 — Santa Fe (UNM/SFI/LANL)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2009/organizing-committees.html` |

Scraper: `scrape_qip_historical.py` → `parse_2009()`

---

## 2008 — New Delhi (IIT/TIFR)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2008/index.html` |

Main index page contains PC, local organizers, and steering committee sections.
Encoding: latin-1.
Scraper: `scrape_qip_historical.py` → `parse_2008()`

---

## 2007 — Brisbane (UQ)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2007/index.htm` |

Committees embedded in the main homepage.

---

## 2006 — Paris (University Paris-Sud)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2006/index.html` |

Committees embedded in the main homepage.

---

## 2005 — Cambridge, MA (MIT)

No committee page identified in the local archive. No CSV produced from archive.

---

## 2004 — Waterloo (PI/IQC)

No committee page identified in the local archive. No CSV produced from archive.

---

## 2003 — Berkeley (MSRI)

Held **December 13–17, 2002** (the 6th QIP, then called Quantum Information
Processing), as part of the MSRI *Quantum Computation* program.

| Committee / Programme | Archive URL |
|-----------------------|-------------|
| Steering Committee | `2003/index.html` |
| Detailed programme (talks, slides, videos) | `2003/talks.html` |
| Timetable | `2003/schedule.html` |

Steering Committee only (Dorit Aharonov, Charles Bennett, Harry Buhrman, Isaac
Chuang, Michele Mosca, Umesh Vazirani, John Watrous — from the index page's
"Organized by" line); MSRI staff ran local logistics, so no OC/PC pages exist.
The IAQI mirror (`https://qip.iaqi.org/2003/`) is a static reconstruction of the
SLMath (MSRI) workshop 204 record: 27 invited talks + 9 rump-session
contributions, 24 with slide PDFs (mirrored under `2003/slides/`) and videos on
SLMath/Vimeo. No abstracts existed on the original site. Harvested directly into
`data/conferences/qip_2003/{committees,talks}.csv`.

---

## 2002 — Yorktown Heights (IBM)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2002/index.html` |

Only local organizers listed (Charles Bennett, David DiVincenzo). No PC/SC page archived.
Scraper: `scrape_qip_historical.py` → `parse_2002()` (hardcoded from index.html)

---

## 2001 — Amsterdam (CWI)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2001/index.html` |

Only local organizers listed (Harry Buhrman, Hein Röhrig, Ronald de Wolf). No PC/SC page archived.
Scraper: `scrape_qip_historical.py` → `parse_2001()` (hardcoded from index.html)

---

## 2000 — Montreal (CRM)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing | `2000/index.html` |

Only organizers listed. No PC/SC page archived.
Scraper: `scrape_qip_historical.py` → `parse_2000()`

---

## 1999 — Chicago / Evanston (DePaul University)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing + PC | `1999/theme.htm` |

Organizers and program committee both on theme.htm (AQIP'99 site).
Scraper: `scrape_qip_historical.py` → `parse_1999()`

---

## 1998 — Aarhus (AU / BRICS)

| Committee | Archive URL |
|-----------|-------------|
| Local Organizing + PC | `1998/prog.html` |

Both local organizers and PC chair listed on the same page.
Scraper: `scrape_qip_historical.py` (no `parse_1998` function; data collected separately)

---

## Notes

- **Combined pages**: Years 2006–2018 (except 2019) use a single committee page for OC/PC/SC; all three `archive_*_url` fields in the database point to the same URL.
- **2022, 2020**: No usable local archive. Data was collected from external sources and entered manually.
- **2005, 2004**: No committee data available in the local archive.
- **2003**: Steering Committee + full programme (talks/slides/videos) harvested from the IAQI mirror (`qip.iaqi.org/2003/`); held December 2002.
- **Encoding quirks**: 2008 archive uses latin-1 encoding. 2013 uses PHP query params encoded as `@p=N` in filenames.

---

# TQC

Scraper: `tools/one_off/historical/scrape_tqc_historical.py` (archived;
data already populated). The modular replacement is
`tools/scrapers/committees/tqc.py`.
All local archive paths are relative to `~/Web/tqc.iaqi.org/`.

## 2026 — Sherbrooke (Université de Sherbrooke)

| Committee | Source URL |
|-----------|-------------|
| All (combined) | <https://tqc-conference.org/2026/team/> |

Live conference site (Aug 31 – Sep 4, 2026; not yet on the `tqc.iaqi.org`
archive mirror). One page labelling the three committees "Local Organizing
Committee", "Steering Committee", and "Program Committee" (PC split into Chairs
and Members). Collected by hand — no year-specific parser in
`scrapers/committees/tqc.py` yet. Note: the page lists both "Joe Renes" and
"Joseph M. Renes" (both ETH Zurich) — the same person, collapsed to one row.

**Talks, proceedings, posters** (fetched 2026-09-26 from the live site; pages are
not stored in the repo — the converter reads `~/Web/tqc.iaqi.org/2026/` once
mirrored, else the live site), built by `tools/one_off/conf2026/convert_tqc_2026.py`:

- `accepted-papers/` — 87 contributed talks with affiliations, abstracts and the
  presenter in bold; 8 carry a `[proceedings]` DOI → `proceedings.csv`
  (LIPIcs vol 389, cross-checked against the Dagstuhl volume page), the other 79
  → `workshop.csv`. Awards are embedded in two titles ("(Winner of the Best
  Paper Award!)" etc.) and moved to the `award` column.
- `schedule/` — dates, 30-min slot times, parallel session/track/room; 86 of 87
  talks scheduled ("Channel Coding and Quantum Channel Discrimination against
  Jammers" is accepted but unscheduled — kept, flagged in `notes`). The 4 invited
  talks (titles from the schedule, abstracts from `sessions/invited_*/`) are in
  `workshop.csv`. "Greg Meyer" is recorded as Greg Kahanamoku-Meyer (per his bio,
  and the spelling already in the repo). The two sponsored talks (Nord Quantique,
  IonQ) have no title/speaker and are skipped.
- `accepted-posters/` — 289 posters with affiliations and abstracts → `posters.csv`.
- No videos or slides are linked yet (`paper-youtubeid`/`paper-slides` empty).

## 2025 — Bengaluru (IISc)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2025/people/index.html` |

WordPress layout. Uses `<h2/h3 class="wp-block-heading">` headings followed by
`<ul class="wp-block-list">`. Organising committee is split across three
`<p><strong>` sub-headers (Local organisers in Bengaluru / National organisers
/ International organisers); the parser maps the latter two to
`committee_type=organizing`.

Scraper: `parse_2025()`.

---

## 2024 — Okinawa (OIST)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2025/tqc-2024/index.html` |

Combined retro-archive at the 2025 IAQI site. Headings: "Steering Committee
of TQC 2024", "Programme Committee of TQC 2024", "Organising Committee of TQC
2024" (with sub-paragraphs "Local organizers in Okinawa", "International
organizers").

Scraper: `parse_2024()`.

**Talks** (`workshop.csv`, 92 rows): produced by
`tools/one_off/tqc2023-24/convert_tqc_to_csv.py` from
`raw/tqc-publications-23-24.bib` + `raw/tqc-calendar.ics`. 100% calendar
match; all rows have schedule + speakers. 91/92 have abstracts; 54/92
have arXiv IDs. The 12 talks also published in LIPIcs are in
`proceedings.csv` separately (with `is_proceedings_track=TRUE`).

---

## 2023 — Aveiro (Universidade de Aveiro)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2025/tqc2023/index.html` |

Combined retro-archive at the 2025 IAQI site. Headings: "Steering Committee",
"Local Organising Committee" (with `[host]` and `[chair, contact person]`
markers), "Programme Committee".

Scraper: `parse_2023()`.

**Talks** (`workshop.csv`, 59 rows): produced by
`tools/one_off/tqc2023-24/convert_tqc_to_csv.py` from
`raw/talks_with_schedule.csv` (filtered to `_entry_type=Workshop`). 100%
calendar match; all rows have schedule + speakers + abstracts. 14
proceedings-track talks (`_entry_type=Conference`) are in `proceedings.csv`
separately.

---

## 2022 — Illinois (UIUC)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2022/people/index.html` |

WordPress site at `tqc2022-conference.iquist.illinois.edu`. Section headings
live inside `<p><strong>...</strong></p>` rather than real `<h2>` tags;
`parse_generic_wp(strong_paragraph=True)` handles this. PC-chair markers use
the format `(Affiliation – chair)` with an en-dash.

Scraper: `parse_2022()`.

---

## 2021 — Riga (virtual; University of Latvia)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2021/people/index.html` |

WordPress layout. Section headings inside `<p><strong>...</strong></p>`.

Scraper: `parse_2021()`.

---

## 2020 — Riga (virtual; University of Latvia)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2020/people/index.html` |

WordPress layout. Headings: "Program committee:", "Local organizing committee
(University of Latvia):", "Steering committee:".

Scraper: `parse_2020()`.

---

## 2019 — Maryland (UMD/QuICS)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2019/committees/index.html` |

WordPress layout. The local organising committee is labelled "Local committee"
(not "Local organizing committee") — the heading classifier accepts both.
Some LOC entries carry `[LC contact: ...]` brackets which the role-strip
regex removes.

Scraper: `parse_2019()`.

---

## 2017 — Paris (UPMC, LIP6)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2017/committees.html` |

Plain HTML. `<h2>` headings followed by `<ul class="committee">`. Chair
markers use the format ` - Chair` / ` - co-chair` (dash-separated) and
`(Affiliation) (PC Chair)`.

Scraper: `parse_2017()`.

---

## 2015 — Brussels (ULB)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `2015/committees.html` |

Plain HTML. `<h2>` headings followed by `<ul>`. Chair markers use
`(<strong>chair</strong>)` inline at the end of each member line.

Scraper: `parse_2015()`.

---

## 2014 — Singapore (CQT/NUS)

| Committee | Archive URL |
|-----------|-------------|
| All (combined) | `web.archive.org/web/20190902000118/http:/tqc.quantumlah.org/committees.php.html` |

Web-archive snapshot from 2019. Plain HTML with `<h3>Section</h3><p>Name1<br>Name2<br>...</p>`. Chair markers use `<b>(chair)</b>`. The parser stops at "Contacts Details:" to avoid scraping the address footer.

Scraper: `parse_2014()`.

---

## TQC years with no parser

| Year | Reason |
|------|--------|
| 2018 | Sydney; archive has no committee page (only `accepted-talks/`). The conference's main site (`tqc2018.org`) is a Wix SPA with JS-rendered content — committee data needs to come from LIPIcs front matter or other sources. |
| 2016 | Berlin; no archive in `~/Web/tqc.iaqi.org/`. LIPIcs only. |
| 2013 | Guelph; no archive. LIPIcs only. |
| 2012 | Tokyo; no archive. LIPIcs only. |
| 2011 | Madrid; no archive. LIPIcs only. |
| 2010 | Leeds; no archive. LIPIcs only. |
| 2009 | Waterloo; no archive. LIPIcs only. |
| 2008 | Tokyo; archive only has `web.archive.org` snapshot of `index.html`. LIPIcs only. |
| 2007 | Nara; archive has only `index.html` (Phase 3 candidate). |
| 2006 | Kanagawa; archive has only `index.html` (Phase 3 candidate). |

---

## TQC conventions

- `committee_type` values: `program`, `steering`, `local_organizing`, `organizing`.
- `position` values: `chair`, `co_chair`, `member`.
- `role_title` values: `Chair`, `Co-Chair`, `Program Chair`, `Steering Chair`,
  `Local Chair`, `General Chair`, `Publicity Chair` (or empty for plain members).
- The `organizing` committee_type is used for international/national organisers
  that are not part of the local organising committee (e.g. TQC 2025's
  "National organisers" and "International organisers").

CSV columns: `venue,year,committee_type,position,full_name,affiliation,role_title`.
Same shape as QIP and QCrypt committee CSVs.
