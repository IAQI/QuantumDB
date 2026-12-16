#!/usr/bin/env python3
"""Build the QIP 2027 (Singapore) CSVs from the conference website's source.

QIP 2027 runs 20-26 February 2027 at the National University of Singapore
(tutorial day Sat 20, AI day Sun 21, main programme Mon 22 - Fri 26). Its site,
https://qipconference.org/2027/, is a Hugo site; this script reads the local
clone of its repository (``~/Web/qip-website``), not the rendered pages:

* ``data/accepted-papers-2027.json``: the 224 accepted talk submissions (HotCRP
  talk server): pid, title, abstract, authors with affiliations, topics,
  ``options.talk-type`` (``talk`` | ``plenary``), ``options.arxiv-id`` (a string
  or a list), ``mergedwith`` (a pid or a list of pids sharing one talk slot).
* ``data/posters-2027.json``: the 888 accepted posters (the separate poster-only
  HotCRP server, so its pids are a different numbering). No abstracts.
* ``content/2027/team/_index.md`` (steering committee, topic chairs, technical
  operations chair, PC members, administrative team) and
  ``content/2027/team/{pcchairs,core}/*.md`` (PC chair, organizers). The files
  in ``team/steering/`` are not rendered by the page (they belong to another
  conference's steering committee) and are ignored.
* ``content/2027/speakers/<kind>/*.md`` + ``content/2027/sessions/<kind>/*.md``:
  invited keynotes, tutorials and the AI day (talks and panel).

Never read: ``private_data/`` (raw HotCRP exports with personal data).

The schedule is still a draft overview (``content/2027/schedule/``: a grid of
numbered talk slots, no titles), so no talk has a date, time or session yet.
Every plenary slot in that grid is a "Short Plenary", hence ``plenary_short``.
Presenters are not known yet, so ``speakers`` is empty for contributed talks.

Author names are mapped to the spelling the repo already uses for the same
person (``NameIndex.canonical`` from the QCrypt 2026 converter: surname + first
given name, skipping common surnames); each such change is logged in the row's
``notes`` (``name: <site> -> <repo>``) and printed.

Outputs (``data/conferences/qip_2027/``): ``committees.csv``, ``talks.csv``,
``posters.csv``. Idempotent: rerunning overwrites all three.

Usage: python3 tools/one_off/conf2027/convert_qip_2027.py [--site ~/Web/qip-website]
"""
import argparse
import csv
import html
import json
import re
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'tools'))
sys.path.insert(0, str(ROOT / 'tools' / 'one_off' / 'conf2026'))
from scrapers._lib import clean_display_name  # noqa: E402
from convert_qcrypt_2026 import NameIndex  # noqa: E402

CONF = ROOT / 'data' / 'conferences' / 'qip_2027'
SITE = 'https://qipconference.org/2027'
YEAR = '2027'

FIELDNAMES = [
    'venue', 'year', 'paper_type', 'title', 'speakers', 'authors',
    'affiliations', 'abstract', 'arxiv_ids', 'presentation_url',
    'video_url', 'youtube_id', 'session_name', 'award', 'notes',
    'scheduled_date', 'scheduled_time', 'duration_minutes',
]
COMMITTEE_FIELDS = ['venue', 'year', 'committee_type', 'position', 'full_name',
                    'affiliation', 'role_title']

TALK_TYPES = {'talk': 'regular', 'plenary': 'plenary_short'}

# Same person under a name the index cannot connect (nicknames; it only matches
# on the first given name). The TQC 2026 invited-speaker bio identifies
# "Greg Meyer" (MIT) as Gregory D. Kahanamoku-Meyer, the spelling of all his
# earlier rows. The others are PC members whose short names match an earlier
# author at the same institution.
NAME_FIXES = {
    'Gregory Meyer': 'Gregory D. Kahanamoku-Meyer',
    'Greg Meyer': 'Gregory D. Kahanamoku-Meyer',
    'Andru Gheorghiu': 'Alexandru Gheorghiu',   # IBM
    'Ben Lovitz': 'Benjamin Lovitz',            # Concordia
    'Alex Poremba': 'Alexander Poremba',        # Boston University
    'Sid Jain': 'Siddhartha Jain',              # UT Austin
    'Frederic Magniez': 'Frédéric Magniez',     # as in his tutorial-page bio
}

# Speaker pages give a placeholder instead of a title/abstract until the
# speaker sends one.
PLACEHOLDERS = {'coming soon', 'ai discussion'}


def ws(s):
    return re.sub(r'\s+', ' ', s or '').strip()


class Names:
    """Site name -> repo spelling, remembering every change for the report."""

    def __init__(self):
        self.index = NameIndex(skip='qip_2027')
        self.changes = {}

    def __call__(self, name):
        site = clean_display_name(ws(html.unescape(name)))
        repo = NAME_FIXES.get(site) or self.index.canonical(site)
        if repo != site:
            self.changes[site] = repo
        return repo

    def notes(self, site_names):
        return [f'name: {s} -> {self.changes[s]}'
                for s in (clean_display_name(ws(n)) for n in site_names)
                if s in self.changes]


def front_matter(path):
    """-> (front matter dict, body) of a Hugo content file."""
    text = path.read_text(encoding='utf-8')
    _, fm, body = text.split('---', 2)
    return yaml.safe_load(fm) or {}, body


def section(body, heading):
    """Text under ``## <heading>`` (up to the next ``## ``), HTML stripped."""
    m = re.search(rf'^## {heading}\s*$(.*?)(?=^## |\Z)', body, re.M | re.S)
    if not m:
        return ''
    text = html.unescape(re.sub(r'<[^>]+>', '', m.group(1))).strip()
    return '' if text.lower() in PLACEHOLDERS else text


def row(**kw):
    r = {c: '' for c in FIELDNAMES}
    r.update(venue='QIP', year=YEAR)
    r.update({k: v for k, v in kw.items() if v is not None})
    return r


def authors_of(item, names):
    """-> (authors, affiliations, site names) from a HotCRP JSON item."""
    site = [ws(f"{a.get('first', '')} {a.get('last', '')}") for a in item['authors']]
    # ';' would split the cell; multiple affiliations fold to ','.
    affs = [ws((a.get('affiliation') or '').replace(';', ',')) for a in item['authors']]
    return [names(n) for n in site], affs, site


# ---------------------------------------------------------------- talks

def contributed_talks(site, names):
    papers = json.loads((site / 'data' / 'accepted-papers-2027.json').read_text(encoding='utf-8'))
    rows = []
    for p in sorted(papers, key=lambda p: p['pid']):
        kind = p['options']['talk-type']
        arxiv = p['options'].get('arxiv-id') or []
        arxiv = [arxiv] if isinstance(arxiv, str) else arxiv
        authors, affs, site_names = authors_of(p, names)
        notes = ['source_type=website_data', f"submission #{p['pid']}",
                 f"topics={', '.join(p.get('topics') or [])}"]
        merged = p.get('mergedwith')
        if merged is not None:
            merged = merged if isinstance(merged, list) else [merged]
            group = '/'.join(f'#{x}' for x in sorted([p['pid'], *merged]))
            notes.append(f'AcceptedAsMerge: merged talk ({group}) sharing one slot')
        if kind == 'plenary':
            notes.append('plenary per accepted-papers list; "Short Plenary" slot per draft schedule')
        notes += names.notes(site_names)
        notes.append(f'Source: {SITE}/accepted-papers/')
        rows.append(row(
            paper_type=TALK_TYPES[kind], title=ws(p['title']),
            authors='; '.join(authors),
            affiliations='; '.join(affs) if any(affs) else '',
            abstract=(p.get('abstract') or '').strip(),
            arxiv_ids=','.join(a.strip() for a in arxiv),
            notes='; '.join(notes)))
    return rows


# (speaker kind directory, speakers-page type, paper_type, session_name)
SPEAKER_KINDS = [
    ('invited', 'invited', 'invited', 'Invited Keynote'),
    ('tutorial', 'tutorial', 'tutorial', 'Tutorial'),
    ('AI_day', 'AI day', 'invited', 'AI Day'),
]


def speaker_talks(site, names):
    content = site / 'content' / YEAR
    rows, panel = [], []
    for kind, stype, ptype, session in SPEAKER_KINDS:
        for f in sorted((content / 'speakers' / kind).glob('*.md')):
            sp, _ = front_matter(f)
            name = names(sp['name'])
            aff = ws(sp.get('company'))
            if sp.get('type') == 'AI day panel':
                panel.append((name, aff, sp['key']))
                continue
            assert sp.get('type') == stype, (f, sp.get('type'))
            sess_file = content / 'sessions' / kind / f'{sp["key"]}.md'
            if not sess_file.exists():  # tutorial/grier.md vs speakers/tutorial/Grier.md
                sess_file = next(g for g in (content / 'sessions' / kind).glob('*.md')
                                 if g.stem.lower() == sp['key'].lower())
            sess, body = front_matter(sess_file)
            title = ws(sess.get('title'))
            notes = ['source_type=website_data',
                     f'Source: {SITE}/sessions/{kind.lower()}/{sess_file.stem.lower()}/']
            if title.lower() in PLACEHOLDERS:
                notes.append(f'title not yet announced (site: "{title}")')
                title = 'TBA'
            notes += names.notes([sp['name']])
            rows.append(row(paper_type=ptype, title=title, speakers=name,
                            authors=name, affiliations=aff,
                            abstract=section(body, 'Abstract'),
                            session_name=session, notes='; '.join(notes)))
    if panel:
        rows.append(row(
            paper_type='invited', title='AI discussion',
            speakers='; '.join(n for n, _, _ in panel),
            authors='; '.join(n for n, _, _ in panel),
            affiliations='; '.join(a for _, a, _ in panel),
            session_name='AI Day Panel',
            notes='; '.join(['source_type=website_data', 'panel discussion',
                             f'Source: {SITE}/speakers/'])))
    return rows


# ---------------------------------------------------------------- posters

def posters(site, names, talk_titles):
    items = json.loads((site / 'data' / 'posters-2027.json').read_text(encoding='utf-8'))
    norm = lambda s: re.sub(r'[^a-z0-9]', '', s.lower())  # noqa: E731
    talks = {norm(t) for t in talk_titles}
    rows = []
    for p in sorted(items, key=lambda p: p['pid']):
        authors, affs, site_names = authors_of(p, names)
        notes = ['source_type=website_data', f"poster submission #{p['pid']}"]
        if norm(p['title']) in talks:
            notes.append('also accepted as a talk (separate poster submission)')
        notes += names.notes(site_names)
        notes.append(f'Source: {SITE}/accepted-posters/')
        rows.append(row(paper_type='poster', title=ws(p['title']),
                        authors='; '.join(authors),
                        affiliations='; '.join(affs) if any(affs) else '',
                        notes='; '.join(notes)))
    return rows


# ---------------------------------------------------------------- committees

def committee(ctype, position, name, aff='', role=''):
    return dict(venue='QIP', year=YEAR, committee_type=ctype, position=position,
                full_name=name, affiliation=ws(html.unescape(aff)), role_title=role)


def committees(site, names):
    team = site / 'content' / YEAR / 'team'
    text = html.unescape((team / '_index.md').read_text(encoding='utf-8'))
    blocks = dict(re.findall(r'^### (.+?)\n(.*?)(?=^### |\Z)', text, re.M | re.S))
    rows = []

    # Steering: "- Name (Chair) | Affiliation"
    for line in re.findall(r'^- (.+)$', blocks['Steering Committee'], re.M):
        who, aff = (ws(x) for x in line.split('|'))
        m = re.match(r'(.*?)\s*\((Chair|Co-chair)\)$', who, re.I)
        pos = {'chair': 'chair', 'co-chair': 'co_chair'}[m.group(2).lower()] if m else 'member'
        rows.append(committee('steering', pos, names(m.group(1) if m else who), aff))

    # Program: chair(s) from team/pcchairs/, then the sub-blocks of the page.
    for f in sorted((team / 'pcchairs').glob('*.md')):
        fm, _ = front_matter(f)
        if fm.get('draft'):
            continue
        rows.append(committee('program', 'chair', names(fm['title']), fm.get('subtitle') or ''))
    pc = blocks['Program Committee']
    topics = re.search(r'\*\*Topic Chairs\*\*(.*?)\*\*Technical', pc, re.S).group(1)
    for topic, people in re.findall(r'^- \*\*(.+?):\*\* (.+)$', topics, re.M):
        for person in people.split(';'):
            name, aff = (ws(x) for x in person.split(',', 1))
            rows.append(committee('program', 'area_chair', names(name), aff,
                                  f'Topic Chair ({topic})'))
    tech = re.search(r'\*\*Technical Operations Chair\*\*\s*\n\s*\n(.+)', pc).group(1)
    name, aff = (ws(x) for x in tech.split(',', 1))
    rows.append(committee('program', 'member', names(name), aff, 'Technical Operations Chair'))
    members = pc.split('**Members**', 1)[1]
    for line in re.findall(r'^- (.+)$', members, re.M):
        name, aff = (ws(x) for x in line.split(',', 1))
        rows.append(committee('program', 'member', names(name), aff))

    # Organizers: team/core/*.md (general chair first), then the admin team.
    core = []
    for f in sorted((team / 'core').glob('*.md')):
        fm, _ = front_matter(f)
        if fm.get('draft'):
            continue
        if fm['type'] == 'general-chair':
            core.insert(0, committee('organizing', 'chair', names(fm['title']),
                                     fm.get('subtitle') or '', 'General Chair'))
        else:
            assert fm['type'] == 'local-organizer', f
            core.append(committee('organizing', 'member', names(fm['title']),
                                  fm.get('subtitle') or '', ws(fm.get('job'))))
    rows += core
    for line in re.findall(r'^- (.+)$', blocks['Administrative Team'], re.M):
        m = re.match(r'(.*?)\s*\((.+)\)$', ws(line))
        rows.append(committee('organizing', 'member', names(m.group(1)), '',
                              f'Administrative Team ({m.group(2)})'))
    return rows


# ---------------------------------------------------------------- main

def write(name, fields, rows):
    with open(CONF / name, 'w', encoding='utf-8', newline='') as fh:
        w = csv.DictWriter(fh, fieldnames=fields)
        w.writeheader()
        w.writerows(rows)
    print(f'{name}: {len(rows)} rows')


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--site', type=Path, default=Path.home() / 'Web' / 'qip-website',
                    help='local clone of the QIP website repository')
    site = ap.parse_args().site
    CONF.mkdir(parents=True, exist_ok=True)
    names = Names()

    talks = contributed_talks(site, names) + speaker_talks(site, names)
    write('committees.csv', COMMITTEE_FIELDS, committees(site, names))
    write('talks.csv', FIELDNAMES, talks)
    write('posters.csv', FIELDNAMES, posters(site, names, [t['title'] for t in talks]))

    print(f'\n{len(names.changes)} names mapped to the repo spelling:')
    for s, r in sorted(names.changes.items()):
        print(f'  {s} -> {r}')


if __name__ == '__main__':
    main()
