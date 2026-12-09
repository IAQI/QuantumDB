use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, HeaderMap};
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;
use sqlx::{PgPool, FromRow};
use uuid::Uuid;

#[derive(Template)]
#[template(path = "conferences_list.html")]
struct ConferencesListTemplate {
    conferences: Vec<ConferenceListItemDisplay>,
}

#[derive(Template)]
#[template(path = "conferences_table_partial.html")]
struct ConferencesTablePartialTemplate {
    conferences: Vec<ConferenceListItemDisplay>,
}

#[derive(FromRow)]
struct ConferenceListItem {
    venue: String,
    year: i32,
    slug: String,
    start_date: Option<chrono::NaiveDate>,
    city: Option<String>,
    country: Option<String>,
    talk_count: i64,
    poster_count: i64,
    committee_member_count: i64,
    acceptance_rate: Option<f64>,
    registered_participants: Option<i32>,
}

struct ConferenceListItemDisplay {
    slug: String,
    venue: String,
    year: i32,
    // ISO YYYY-MM-DD key used only for sorting the Conference column
    // chronologically; display order is unchanged.
    sort_key: String,
    location: String,
    talk_count: i64,
    poster_count: i64,
    committee_member_count: i64,
    acceptance_rate: String,
    registered_participants: String,
}

#[derive(Template)]
#[template(path = "conference_detail.html")]
struct ConferenceDetailTemplate {
    conference: ConferenceDetail,
    publications: Vec<PublicationItem>,
    committee_by_type: Vec<CommitteeSection>,
    json_ld: String,
}

struct ConferenceDetail {
    slug: String,
    venue: String,
    year: i32,
    location: String,
    /// Readable dates ("10–14 August 2020"), empty if unknown.
    date_range: String,
    website_url: String,
    archive_url: String,
    proceedings_url: String,
    is_virtual: bool,
    is_hybrid: bool,
    talk_count: i64,
    poster_count: i64,
    regular_paper_count: i64,
    invited_talk_count: i64,
    award_count: i64,
    committee_member_count: i64,
    unique_author_count: i64,
    submission_count: String,
    acceptance_count: String,
    acceptance_rate: String,
    /// Stats announced at the business meeting (None if not recorded).
    business_meeting: Option<BusinessMeetingView>,
}

impl ConferenceDetail {
    /// "QCrypt" rather than the stored "QCRYPT", for titles and prose.
    fn display_venue(&self) -> &str {
        crate::handlers::export::display_venue(&self.venue)
    }

    /// The page's `<meta name="description">`: "QIP 2026, Riga, Latvia, 24–30 January
    /// 2026: 120 talks and 300 posters by 900 authors, 60 committee members. …"
    fn meta_description(&self) -> String {
        let mut s = format!("{} {}", self.display_venue(), self.year);
        if !self.location.is_empty() {
            s.push_str(&format!(", {}", self.location));
        }
        if !self.date_range.is_empty() {
            s.push_str(&format!(", {}", self.date_range));
        }
        let mut parts = Vec::new();
        if self.talk_count > 0 {
            parts.push(format!("{} talks", self.talk_count));
        }
        if self.poster_count > 0 {
            parts.push(format!("{} posters", self.poster_count));
        }
        let mut stats = parts.join(" and ");
        if !stats.is_empty() && self.unique_author_count > 0 {
            stats.push_str(&format!(" by {} authors", self.unique_author_count));
        }
        if self.committee_member_count > 0 {
            if !stats.is_empty() {
                stats.push_str(", ");
            }
            stats.push_str(&format!("{} committee members", self.committee_member_count));
        }
        if !stats.is_empty() {
            s.push_str(": ");
            s.push_str(&stats);
        }
        s.push_str(". Program, abstracts, speakers and committees on QuantumDB.");
        s
    }
}

/// Pre-formatted business-meeting figures for display. `stats` holds only the
/// figures that were announced/recorded, in tile order; `notes` are the parsed
/// `field: text` lines of the notes column, numbered by the tile they qualify.
struct BusinessMeetingView {
    /// Human-readable date ("13 August 2020"), empty if unknown.
    meeting_date: String,
    stats: Vec<BmStat>,
    notes: Vec<BmNote>,
    /// Links to the business-meeting slide decks (PC report, local report, …).
    slides: Vec<SlideLink>,
}

struct BmStat {
    value: String,
    label: String,
    /// Footnote number, 0 when the figure has no note.
    note_no: usize,
    /// Footnote mark shown on the tile ("a", "b", …), empty when no note.
    mark: String,
}

struct BmNote {
    /// Footnote number, 0 for notes on fields without a stat tile.
    no: usize,
    /// Footnote mark ("a", "b", …), empty for unnumbered notes.
    mark: String,
    label: String,
    text: String,
}

/// Footnote mark for note `n` (1-based): letters, so marks next to the figures
/// can't be misread as digits. a–z, then aa, ab, … (never needed in practice).
fn note_mark(n: usize) -> String {
    if n == 0 {
        return String::new();
    }
    let mut n = n;
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    out.iter().rev().collect()
}

struct SlideLink {
    title: String,
    subtitle: String,
    /// Where the deck lives: a hostname, or "IAQI archive" for decks we host.
    host: String,
    url: String,
}

/// "10–14 August 2020", "30 August – 3 September 2020", "28 December 2020 –
/// 2 January 2021", or a single day; empty when the start date is unknown.
fn format_date_range(start: Option<chrono::NaiveDate>, end: Option<chrono::NaiveDate>) -> String {
    use chrono::Datelike;
    let Some(s) = start else { return String::new() };
    match end {
        Some(e) if e > s && e.year() == s.year() && e.month() == s.month() => {
            format!("{}–{}", s.format("%-d"), e.format("%-d %B %Y"))
        }
        Some(e) if e > s && e.year() == s.year() => {
            format!("{} – {}", s.format("%-d %B"), e.format("%-d %B %Y"))
        }
        Some(e) if e > s => format!("{} – {}", s.format("%-d %B %Y"), e.format("%-d %B %Y")),
        _ => s.format("%-d %B %Y").to_string(),
    }
}

/// Display label for a business-meeting field key (as used in the notes column).
fn bm_field_label(key: &str) -> String {
    match key {
        "registered_participants" => "registered".into(),
        "onsite_participants" => "on-site".into(),
        "countries_represented" => "countries".into(),
        "talk_submissions" => "talk submissions".into(),
        "talks_accepted" => "talks accepted".into(),
        "acceptance_rate" => "acceptance rate".into(),
        "posters_submitted" => "poster submissions".into(),
        "posters_accepted" => "posters accepted".into(),
        "meeting_date" => "meeting".into(),
        other => other.replace('_', " "),
    }
}

/// Split the notes column into `(field_key, text)` pairs, one per non-empty
/// line. Lines without a `key: ` prefix keep an empty key so nothing is lost.
fn parse_bm_notes(notes: &str) -> Vec<(String, String)> {
    notes
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| match line.split_once(": ") {
            Some((key, text))
                if !key.is_empty() && key.chars().all(|c| c.is_ascii_lowercase() || c == '_') =>
            {
                (key.to_string(), text.trim().to_string())
            }
            _ => (String::new(), line.to_string()),
        })
        .collect()
}

/// Uppercase the first character (labels and notes are stored lower-case).
fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// "business meeting slides (SC, PC and LOC reports)" →
/// ("Business meeting slides", "SC, PC and LOC reports").
fn split_slide_label(label: &str) -> (String, String) {
    let label = label.trim();
    if let Some(open) = label.rfind(" (") {
        if label.ends_with(')') && open > 0 {
            return (
                capitalize_first(&label[..open]),
                label[open + 2..label.len() - 1].to_string(),
            );
        }
    }
    (capitalize_first(label), String::new())
}

/// Hostname of a deck URL, or "IAQI archive" for decks served from /static/.
fn slide_host(url: &str) -> String {
    if url.starts_with('/') {
        return "IAQI archive".to_string();
    }
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

struct PublicationItem {
    title: String,
    paper_type: String,
    authors: Vec<AuthorInfo>,
    award: String,
    talk_date: String,
    talk_time: String,
    duration_minutes: String,
    arxiv_ids: Vec<String>,
    abstract_text: String,
    video_url: String,
    /// Name of a non-author stand-in presenter (from metadata.presenter_name);
    /// empty when the talk was presented by one of its authors.
    presenter_name: String,
}

struct AuthorInfo {
    slug: String,
    name: String,
    is_speaker: bool,
}

/// Spell out the compact committee-type enum for display headings.
fn committee_full_label(c: &str) -> &str {
    match c {
        "PC" => "Program Committee",
        "SC" => "Steering Committee",
        "OC" => "Organizing Committee",
        x => x,
    }
}

#[derive(Clone)]
struct CommitteeSection {
    committee_label: String,
    members: Vec<CommitteeMember>,
}

#[derive(Clone)]
struct CommitteeMember {
    author_slug: String,
    author_name: String,
    position: String,
    role_title: String,
    affiliation: String,
}

#[derive(Deserialize)]
pub struct ConferenceFilterParams {
    #[serde(default)]
    venues: String,
}

pub async fn conferences_list(
    Query(params): Query<ConferenceFilterParams>,
    State(pool): State<PgPool>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    // Parse venues parameter (comma-separated list)
    let venue_list: Vec<&str> = if params.venues.is_empty() {
        vec![]
    } else {
        params.venues.split(',').collect()
    };
    
    // Build dynamic query based on filter params
    let where_clause = if venue_list.is_empty() {
        String::new()
    } else {
        let placeholders: Vec<String> = (1..=venue_list.len())
            .map(|i| format!("${}", i))
            .collect();
        format!("WHERE c.venue IN ({})", placeholders.join(", "))
    };
    
    let query_str = format!(
        r#"
        SELECT
            c.venue,
            c.year,
            LOWER(c.venue) || '-' || c.year::text as slug,
            c.start_date,
            c.city,
            c.country,
            COALESCE(pc.talk_count, 0) as talk_count,
            COALESCE(pc.poster_count, 0) as poster_count,
            COALESCE(cs.committee_member_count, 0) as committee_member_count,
            COALESCE(
                bm.acceptance_rate,
                ROUND(bm.talks_accepted::numeric / NULLIF(bm.talk_submissions, 0) * 100, 1)
            )::float8 as acceptance_rate,
            bm.registered_participants as registered_participants
        FROM conferences c
        LEFT JOIN conference_stats cs ON c.id = cs.id
        LEFT JOIN (
            SELECT conference_id,
                   COUNT(*) FILTER (WHERE paper_type <> 'poster') AS talk_count,
                   COUNT(*) FILTER (WHERE paper_type =  'poster') AS poster_count
            FROM publications
            GROUP BY conference_id
        ) pc ON pc.conference_id = c.id
        LEFT JOIN conference_business_meetings bm ON bm.conference_id = c.id
        {}
        ORDER BY c.year DESC, c.venue
        "#,
        where_clause
    );

    let mut query = sqlx::query_as::<_, ConferenceListItem>(&query_str);
    
    // Bind venue parameters
    for venue in &venue_list {
        query = query.bind(venue);
    }
    
    let conference_records = query
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let conferences: Vec<ConferenceListItemDisplay> = conference_records
        .into_iter()
        .map(|row| {
            let location = match (row.city.as_ref(), row.country.as_ref()) {
                (Some(city), Some(country)) => format!("{}, {}", city, country),
                (Some(city), None) => city.clone(),
                (None, Some(country)) => country.clone(),
                (None, None) => String::from("-"),
            };
            ConferenceListItemDisplay {
                slug: row.slug,
                venue: row.venue,
                year: row.year,
                sort_key: row
                    .start_date
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| format!("{}-01-01", row.year)),
                location,
                talk_count: row.talk_count,
                poster_count: row.poster_count,
                committee_member_count: row.committee_member_count,
                acceptance_rate: row
                    .acceptance_rate
                    .map(|r| format!("{}%", r))
                    .unwrap_or_default(),
                registered_participants: row
                    .registered_participants
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
            }
        })
        .collect();

    // Check if this is an HTMX request
    let is_htmx = headers.get("hx-request").is_some();

    let html = if is_htmx {
        // Return partial template for HTMX requests
        let template = ConferencesTablePartialTemplate { conferences };
        template.render()
    } else {
        // Return full page for regular requests
        let template = ConferencesListTemplate { conferences };
        template.render()
    };

    match html {
        Ok(html) => Ok(Html(html).into_response()),
        Err(e) => {
            tracing::error!("Template error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn conference_detail(
    Path(slug): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Response, StatusCode> {
    // Slug formats accepted: "qip-2024" (canonical) and legacy "QIP2024".
    let (venue, year) = crate::utils::parse_conference_slug(&slug)
        .ok_or(StatusCode::NOT_FOUND)?;

    // Now fetch conference with a single query
    let conference = sqlx::query!(
        r#"
        SELECT
            c.id,
            c.venue,
            c.year,
            LOWER(c.venue) || '-' || c.year::text as slug,
            c.city,
            c.country,
            c.start_date,
            c.end_date,
            c.website_url,
            c.archive_url,
            c.proceedings_url,
            c.is_virtual,
            c.is_hybrid,
            c.submission_count,
            c.acceptance_count,
            COALESCE(cs.publication_count, 0) as "publication_count!",
            COALESCE(cs.regular_paper_count, 0) as "regular_paper_count!",
            COALESCE(cs.invited_talk_count, 0) as "invited_talk_count!",
            COALESCE(cs.award_count, 0) as "award_count!",
            COALESCE(cs.committee_member_count, 0) as "committee_member_count!",
            COALESCE(cs.unique_author_count, 0) as "unique_author_count!",
            cs.acceptance_rate::text as acceptance_rate
        FROM conferences c
        LEFT JOIN conference_stats cs ON c.id = cs.id
        WHERE c.venue = $1 AND c.year = $2
        "#,
        venue,
        year
    )
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .ok_or(StatusCode::NOT_FOUND)?;

    let conference_id = conference.id;
    let location = match (conference.city.as_ref(), conference.country.as_ref()) {
        (Some(city), Some(country)) => format!("{}, {}", city, country),
        (Some(city), None) => city.clone(),
        (None, Some(country)) => country.clone(),
        (None, None) => String::from("-"),
    };

    // Get publications with their IDs first
    let pub_records = sqlx::query!(
        r#"
        SELECT
            p.id,
            p.title,
            p.paper_type::text as "paper_type!",
            p.award,
            p.talk_date,
            p.talk_time,
            p.duration_minutes,
            COALESCE(p.arxiv_ids, ARRAY[]::text[]) as "arxiv_ids!",
            COALESCE(p.abstract, '') as "abstract_text!",
            COALESCE(p.video_url, '') as "video_url!",
            COALESCE(p.metadata->>'presenter_name', '') as "presenter_name!"
        FROM publications p
        WHERE p.conference_id = $1
        ORDER BY
            COALESCE(p.talk_date, '9999-12-31'::date),
            COALESCE(p.talk_time, '23:59:59'::time),
            p.paper_type,
            p.title
        "#,
        conference_id
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error fetching publications: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Split the headline programme count into talks vs posters (computed from the
    // live publications, like the conferences list page does).
    let poster_count = pub_records
        .iter()
        .filter(|r| r.paper_type == "poster")
        .count() as i64;
    let talk_count = pub_records.len() as i64 - poster_count;

    // For each publication, get its authors
    let mut publications = Vec::new();
    for pub_record in pub_records {
        let authors = sqlx::query!(
            r#"
            SELECT
                a.slug as "slug!",
                a.full_name,
                au.is_presenter as "is_speaker!"
            FROM authorships au
            JOIN authors a ON au.author_id = a.id
            WHERE au.publication_id = $1
            ORDER BY au.author_position
            "#,
            pub_record.id
        )
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error fetching authors: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .into_iter()
        .map(|row| AuthorInfo {
            slug: row.slug,
            name: row.full_name,
            is_speaker: row.is_speaker,
        })
        .collect();

        publications.push(PublicationItem {
            title: pub_record.title,
            paper_type: pub_record.paper_type,
            authors,
            award: pub_record.award.unwrap_or_default(),
            talk_date: pub_record.talk_date.map(|d| d.to_string()).unwrap_or_default(),
            talk_time: pub_record.talk_time.map(|t| t.format("%H:%M").to_string()).unwrap_or_default(),
            duration_minutes: pub_record.duration_minutes.map(|d| d.to_string()).unwrap_or_default(),
            arxiv_ids: pub_record.arxiv_ids,
            abstract_text: pub_record.abstract_text,
            video_url: pub_record.video_url,
            presenter_name: pub_record.presenter_name,
        });
    }

    // Get committee members grouped by type
    let committee_members = sqlx::query!(
        r#"
        SELECT
            cr.committee::text as "committee_type!",
            cr.position::text as "position!",
            COALESCE(cr.role_title, '') as "role_title!",
            COALESCE(cr.affiliation, '') as "affiliation!",
            a.slug as "author_slug!",
            a.full_name as "author_name!"
        FROM committee_roles cr
        JOIN authors a ON cr.author_id = a.id
        WHERE cr.conference_id = $1
        ORDER BY cr.committee, cr.position, a.full_name
        "#,
        conference_id
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error fetching committees: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Group by committee type
    let mut committee_by_type: Vec<CommitteeSection> = Vec::new();
    let mut current_type: Option<String> = None;
    let mut current_members: Vec<CommitteeMember> = Vec::new();

    for row in committee_members {
        if current_type.as_ref() != Some(&row.committee_type) {
            if let Some(ctype) = current_type {
                committee_by_type.push(CommitteeSection {
                    committee_label: committee_full_label(&ctype).to_string(),
                    members: current_members.clone(),
                });
                current_members.clear();
            }
            current_type = Some(row.committee_type.clone());
        }

        current_members.push(CommitteeMember {
            author_slug: row.author_slug,
            author_name: row.author_name,
            position: row.position,
            role_title: row.role_title,
            affiliation: row.affiliation,
        });
    }

    // Add the last group
    if let Some(ctype) = current_type {
        committee_by_type.push(CommitteeSection {
            committee_label: committee_full_label(&ctype).to_string(),
            members: current_members,
        });
    }

    // Business-meeting stats (announced figures), if recorded for this conference
    let business_meeting = sqlx::query!(
        r#"
        SELECT
            meeting_date,
            registered_participants,
            onsite_participants,
            countries_represented,
            talk_submissions,
            talks_accepted,
            posters_submitted,
            posters_accepted,
            acceptance_rate::text as acceptance_rate,
            notes,
            slides
        FROM conference_business_meetings
        WHERE conference_id = $1
        "#,
        conference_id
    )
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error fetching business meeting: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .map(|bm| {
        let int = |v: Option<i32>| v.map(|n| n.to_string()).unwrap_or_default();
        // Parse the slides JSONB array into validated {label, url} links.
        // Only http(s) URLs and decks we host under /static/ are kept (these
        // render as <a href>).
        let slides: Vec<SlideLink> = serde_json::from_value::<Vec<serde_json::Value>>(bm.slides)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                let url = s.get("url")?.as_str()?.to_string();
                let lower = url.to_ascii_lowercase();
                if !(lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with("/static/"))
                {
                    return None;
                }
                let label = s.get("label").and_then(|l| l.as_str()).unwrap_or("slides");
                let (title, subtitle) = split_slide_label(label);
                let host = slide_host(&url);
                Some(SlideLink { title, subtitle, host, url })
            })
            .collect();

        // Announced figures in tile order; unrecorded ones get no tile.
        let fields = [
            ("registered_participants", int(bm.registered_participants)),
            ("onsite_participants", int(bm.onsite_participants)),
            ("countries_represented", int(bm.countries_represented)),
            ("talk_submissions", int(bm.talk_submissions)),
            ("talks_accepted", int(bm.talks_accepted)),
            ("acceptance_rate", bm.acceptance_rate.map(|r| format!("{}%", r)).unwrap_or_default()),
            ("posters_submitted", int(bm.posters_submitted)),
            ("posters_accepted", int(bm.posters_accepted)),
        ];

        // Number the notes by the tile they qualify; the rest follow unnumbered.
        let mut pending = parse_bm_notes(bm.notes.as_deref().unwrap_or_default());
        let mut stats = Vec::new();
        let mut notes = Vec::new();
        for (key, value) in fields {
            if value.is_empty() {
                continue;
            }
            let label = bm_field_label(key);
            let mut note_no = 0;
            if let Some(i) = pending.iter().position(|(k, _)| k == key) {
                let (_, text) = pending.remove(i);
                note_no = notes.len() + 1;
                notes.push(BmNote {
                    no: note_no,
                    mark: note_mark(note_no),
                    label: capitalize_first(&label),
                    text: capitalize_first(&text),
                });
            }
            stats.push(BmStat { value, label, note_no, mark: note_mark(note_no) });
        }
        notes.extend(pending.into_iter().map(|(key, text)| BmNote {
            no: 0,
            mark: String::new(),
            label: capitalize_first(&bm_field_label(&key)),
            text: capitalize_first(&text),
        }));

        BusinessMeetingView {
            meeting_date: bm.meeting_date.map(|d| d.format("%-d %B %Y").to_string()).unwrap_or_default(),
            stats,
            notes,
            slides,
        }
    });

    let json_ld = event_json_ld(
        &conference.venue,
        conference.year,
        conference.start_date,
        conference.end_date,
        conference.city.as_deref(),
        conference.country.as_deref(),
        conference.is_virtual.unwrap_or(false),
        conference.is_hybrid.unwrap_or(false),
        [conference.website_url.as_deref(), conference.archive_url.as_deref()],
    );

    let template = ConferenceDetailTemplate {
        json_ld,
        conference: ConferenceDetail {
            slug: conference.slug.unwrap_or_default(),
            venue: conference.venue,
            year: conference.year,
            location,
            date_range: format_date_range(conference.start_date, conference.end_date),
            website_url: conference.website_url.unwrap_or_default(),
            archive_url: conference.archive_url.unwrap_or_default(),
            proceedings_url: conference.proceedings_url.unwrap_or_default(),
            is_virtual: conference.is_virtual.unwrap_or(false),
            is_hybrid: conference.is_hybrid.unwrap_or(false),
            talk_count,
            poster_count,
            regular_paper_count: conference.regular_paper_count,
            invited_talk_count: conference.invited_talk_count,
            award_count: conference.award_count,
            committee_member_count: conference.committee_member_count,
            unique_author_count: conference.unique_author_count,
            submission_count: conference.submission_count.map(|s| s.to_string()).unwrap_or_else(|| String::from("-")),
            acceptance_count: conference.acceptance_count.map(|a| a.to_string()).unwrap_or_else(|| String::from("-")),
            acceptance_rate: conference.acceptance_rate.map(|r| format!("{}%", r)).unwrap_or_else(|| String::from("-")),
            business_meeting,
        },
        publications,
        committee_by_type,
    };

    match template.render() {
        Ok(html) => Ok(Html(html).into_response()),
        Err(e) => {
            tracing::error!("Template error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// schema.org `Event` for a conference page.
#[allow(clippy::too_many_arguments)]
fn event_json_ld(
    venue: &str,
    year: i32,
    start: Option<chrono::NaiveDate>,
    end: Option<chrono::NaiveDate>,
    city: Option<&str>,
    country: Option<&str>,
    is_virtual: bool,
    is_hybrid: bool,
    same_as: [Option<&str>; 2],
) -> String {
    use serde_json::{json, Map, Value};
    let base = crate::utils::public_base_url();
    let slug = format!("{}-{}", venue.to_lowercase(), year);
    let mut ev = Map::new();
    ev.insert("@context".into(), json!("https://schema.org"));
    ev.insert("@type".into(), json!("Event"));
    ev.insert("name".into(), json!(format!("{} {}", crate::handlers::display_venue(venue), year)));
    ev.insert("url".into(), json!(format!("{base}/conferences/{slug}")));
    if let Some(d) = start {
        ev.insert("startDate".into(), json!(d.to_string()));
    }
    if let Some(d) = end {
        ev.insert("endDate".into(), json!(d.to_string()));
    }
    let mode = if is_virtual {
        "OnlineEventAttendanceMode"
    } else if is_hybrid {
        "MixedEventAttendanceMode"
    } else {
        "OfflineEventAttendanceMode"
    };
    ev.insert("eventAttendanceMode".into(), json!(format!("https://schema.org/{mode}")));
    if is_virtual {
        ev.insert("location".into(), json!({"@type": "VirtualLocation"}));
    } else if city.is_some() || country.is_some() {
        let mut addr = Map::new();
        addr.insert("@type".into(), json!("PostalAddress"));
        if let Some(c) = city {
            addr.insert("addressLocality".into(), json!(c));
        }
        if let Some(c) = country {
            addr.insert("addressCountry".into(), json!(c));
        }
        ev.insert("location".into(), json!({"@type": "Place", "name": city.or(country), "address": Value::Object(addr)}));
    }
    let same: Vec<&str> = same_as.into_iter().flatten().filter(|s| !s.is_empty()).collect();
    if !same.is_empty() {
        ev.insert("sameAs".into(), json!(same));
    }
    ev.insert("subjectOf".into(), json!({
        "@type": "Dataset",
        "name": format!("{} {} in QuantumDB", crate::handlers::display_venue(venue), year),
        "license": crate::utils::DATA_LICENSE_URL,
        "distribution": [
            {"@type": "DataDownload", "encodingFormat": "application/json", "contentUrl": format!("{base}/api/v1/export/conferences/{slug}")},
            {"@type": "DataDownload", "encodingFormat": "text/csv", "contentUrl": format!("{base}/api/v1/export/conferences/{slug}/talks.csv")}
        ]
    }));
    crate::utils::json_ld(&Value::Object(ev))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keyed_note_lines() {
        let notes = "talk_submissions: 95 in 2019\n\nregistered_participants: online; \">1000\"\nfree text: kept";
        assert_eq!(
            parse_bm_notes(notes),
            vec![
                ("talk_submissions".to_string(), "95 in 2019".to_string()),
                ("registered_participants".to_string(), "online; \">1000\"".to_string()),
                (String::new(), "free text: kept".to_string()),
            ]
        );
    }

    #[test]
    fn splits_parenthetical_slide_labels() {
        assert_eq!(
            split_slide_label("business meeting slides (SC, PC and LOC reports)"),
            ("Business meeting slides".to_string(), "SC, PC and LOC reports".to_string())
        );
        assert_eq!(split_slide_label("PC chair report"), ("PC chair report".to_string(), String::new()));
    }

    #[test]
    fn letters_note_marks() {
        assert_eq!(note_mark(0), "");
        assert_eq!(note_mark(1), "a");
        assert_eq!(note_mark(8), "h");
        assert_eq!(note_mark(26), "z");
        assert_eq!(note_mark(27), "aa");
    }

    #[test]
    fn formats_date_ranges() {
        let d = |y, m, day| chrono::NaiveDate::from_ymd_opt(y, m, day);
        assert_eq!(format_date_range(d(2020, 8, 10), d(2020, 8, 14)), "10–14 August 2020");
        assert_eq!(format_date_range(d(2020, 8, 30), d(2020, 9, 3)), "30 August – 3 September 2020");
        assert_eq!(format_date_range(d(2020, 12, 28), d(2021, 1, 2)), "28 December 2020 – 2 January 2021");
        assert_eq!(format_date_range(d(2020, 8, 10), None), "10 August 2020");
        assert_eq!(format_date_range(None, d(2020, 8, 10)), "");
    }

    #[test]
    fn names_slide_hosts() {
        assert_eq!(slide_host("/static/business_meetings/qip_2010/x.pdf"), "IAQI archive");
        assert_eq!(slide_host("https://qcrypt.iaqi.org/2020/slides/slides-pc.pdf"), "qcrypt.iaqi.org");
        assert_eq!(slide_host("http://www.example.org?x=1"), "example.org");
    }
}
