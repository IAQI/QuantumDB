use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, HeaderMap};
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;
use sqlx::PgPool;

use crate::models::{PaperType, CommitteeType, CommitteePosition};

/// Initials of the A–Z author index (`/authors?letter=b`). Slugs are ASCII and
/// start with the family name, so `slug LIKE 'b%'` is "family name starts with B".
pub const AUTHOR_INDEX_LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";

#[derive(Template)]
#[template(path = "authors_list.html")]
struct AuthorsListTemplate {
    authors: Vec<AuthorListItem>,
    search_term: String,
    total_count: i64,
    /// A–Z bar: (lowercase letter, uppercase label). Always shown, so every author
    /// page is reachable through plain links, not only through search.
    letters: Vec<(String, String)>,
    /// Selected index letter (lowercase), empty when none.
    letter: String,
    /// Authors whose slug starts with `letter`; empty when no letter is selected.
    index_authors: Vec<AuthorIndexItem>,
}

struct AuthorIndexItem {
    slug: String,
    full_name: String,
}

#[derive(Template)]
#[template(path = "authors_table_partial.html")]
struct AuthorsTablePartialTemplate {
    authors: Vec<AuthorListItem>,
    search_term: String,
    total_count: i64,
}

struct AuthorListItem {
    slug: String,
    full_name: String,
    affiliation: String,
    first_year: String,
    last_year: String,
}

#[derive(Template)]
#[template(path = "author_detail.html")]
struct AuthorDetailTemplate {
    author: AuthorDetail,
    meta_description: String,
    talks: Vec<PublicationItem>,
    posters: Vec<PublicationItem>,
    committee_roles: Vec<CommitteeRoleItem>,
    pc_count: usize,
    sc_count: usize,
    oc_count: usize,
    coauthors: Vec<CoauthorItem>,
    collaborator_count: i64,
    contribution: ContributionGraph,
    json_ld: String,
}

// ─── Contribution-over-time SVG layout ──────────────────────────────────────

const CONTRIB_COL_W: i32 = 36;
const CONTRIB_PAPER_W: i32 = 28;
const CONTRIB_PAPER_H: i32 = 22;
const CONTRIB_PAPER_STEP: i32 = 24;
const CONTRIB_TOP_PAD: i32 = 14;
const CONTRIB_COMMITTEE_BAND_START: i32 = 30;
const CONTRIB_GLYPH_STEP: i32 = 22;

struct ContributionGraph {
    year_count: usize,
    viewbox_w: i32,
    viewbox_h: i32,
    axis_y: i32,
    axis_label_y: i32,
    year_labels: Vec<ContribYearLabel>,
    papers: Vec<ContribPaperCell>,
    committees: Vec<ContribCommitteeCell>,
}

struct ContribYearLabel {
    x: i32,
    year: i32,
}

struct ContribPaperCell {
    x: i32,
    y: i32,
    venue_class: &'static str,
    tooltip: String,
    target_id: String, // anchor of the matching row in the Talks/Posters table
    is_speaker: bool,  // page author was the presenter of this talk
    has_award: bool,   // talk won an award/prize
    is_poster: bool,   // render as a dot instead of a rect
}

struct ContribCommitteeCell {
    cx: i32,
    cy: i32,
    shape: &'static str, // "circle" or "polygon"
    points: String,
    class_name: &'static str,
    tooltip: String,
    target_id: String, // anchor of the matching row in the Committee table
}

fn paper_fill_class(venue: &str) -> &'static str {
    match venue.to_ascii_uppercase().as_str() {
        "QIP" => "fill-qip",
        "QCRYPT" => "fill-qcrypt",
        "TQC" => "fill-tqc",
        _ => "fill-ink",
    }
}

fn committee_class(venue: &str, filled: bool) -> &'static str {
    match (venue.to_ascii_uppercase().as_str(), filled) {
        ("QIP", true) => "fill-qip",
        ("QIP", false) => "stroke-qip",
        ("QCRYPT", true) => "fill-qcrypt",
        ("QCRYPT", false) => "stroke-qcrypt",
        ("TQC", true) => "fill-tqc",
        ("TQC", false) => "stroke-tqc",
        _ => "fill-ink",
    }
}

fn venue_order(venue: &str) -> u8 {
    match venue.to_ascii_uppercase().as_str() {
        "QIP" => 0,
        "QCRYPT" => 1,
        "TQC" => 2,
        _ => 3,
    }
}

fn committee_order(c: &str) -> u8 {
    match c {
        "PC" => 0,
        "SC" => 1,
        "OC" => 2,
        _ => 4,
    }
}

fn is_leadership(pos: &str) -> bool {
    matches!(pos, "chair" | "co_chair" | "area_chair")
}

fn humanize_position(pos: &str) -> &str {
    match pos {
        "co_chair" => "co-chair",
        "area_chair" => "area chair",
        x => x,
    }
}

fn committee_full_name(c: &str) -> &str {
    match c {
        "PC" => "program",
        "SC" => "steering",
        "OC" => "organizing",
        x => x,
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}

fn glyph_points(committee_type: &str, cx: i32, cy: i32) -> (&'static str, String) {
    match committee_type {
        // Triangle (PC)
        "PC" => (
            "polygon",
            format!("{},{} {},{} {},{}", cx, cy - 9, cx - 8, cy + 7, cx + 8, cy + 7),
        ),
        // Diamond (SC)
        "SC" => (
            "polygon",
            format!(
                "{},{} {},{} {},{} {},{}",
                cx, cy - 10, cx + 9, cy, cx, cy + 10, cx - 9, cy
            ),
        ),
        // Circle (OC) — points unused; template emits <circle>
        "OC" => ("circle", String::new()),
        // Square — fallback for any unknown committee type
        _ => (
            "polygon",
            format!(
                "{},{} {},{} {},{} {},{}",
                cx - 8,
                cy - 8,
                cx + 8,
                cy - 8,
                cx + 8,
                cy + 8,
                cx - 8,
                cy + 8
            ),
        ),
    }
}

fn build_contribution_graph(
    talks: &[PublicationItem],
    posters: &[PublicationItem],
    roles: &[CommitteeRoleItem],
) -> ContributionGraph {
    use std::collections::BTreeMap;

    // Unified paper stream: talks render as rects, posters as dots. Each carries the
    // anchor id of its own table row (talk-<i> / poster-<i>, matching loop.index0).
    struct PaperEntry<'a> {
        p: &'a PublicationItem,
        is_poster: bool,
        target_id: String,
    }
    let paper_entries: Vec<PaperEntry> = talks
        .iter()
        .enumerate()
        .map(|(idx, p)| PaperEntry {
            p,
            is_poster: false,
            target_id: format!("talk-{}", idx),
        })
        .chain(posters.iter().enumerate().map(|(idx, p)| PaperEntry {
            p,
            is_poster: true,
            target_id: format!("poster-{}", idx),
        }))
        .collect();

    let mut years: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
    for e in &paper_entries {
        years.insert(e.p.conference_year);
    }
    for r in roles {
        years.insert(r.conference_year);
    }

    if years.is_empty() {
        return ContributionGraph {
            year_count: 0,
            viewbox_w: 0,
            viewbox_h: 0,
            axis_y: 0,
            axis_label_y: 0,
            year_labels: Vec::new(),
            papers: Vec::new(),
            committees: Vec::new(),
        };
    }

    let first = *years.iter().next().unwrap();
    let last = *years.iter().next_back().unwrap();
    let year_count = (last - first + 1) as usize;

    // Group papers by year. Within a year, order by venue then talks-before-posters so
    // posters cluster with their venue's talks. Each entry already carries its table
    // anchor id (talk-<i> / poster-<i>).
    let mut by_year_pub: BTreeMap<i32, Vec<&PaperEntry>> = BTreeMap::new();
    for e in &paper_entries {
        by_year_pub.entry(e.p.conference_year).or_default().push(e);
    }
    for v in by_year_pub.values_mut() {
        v.sort_by_key(|e| (venue_order(&e.p.conference_venue), e.is_poster as u8));
    }

    let mut by_year_role: BTreeMap<i32, Vec<(usize, &CommitteeRoleItem)>> = BTreeMap::new();
    for (idx, r) in roles.iter().enumerate() {
        by_year_role
            .entry(r.conference_year)
            .or_default()
            .push((idx, r));
    }
    for v in by_year_role.values_mut() {
        v.sort_by_key(|(_, r)| {
            (
                committee_order(&r.committee_type),
                if is_leadership(&r.position) { 0u8 } else { 1u8 },
            )
        });
    }

    let max_paper_stack: usize = by_year_pub.values().map(|v| v.len()).max().unwrap_or(0);
    let max_committee_stack: usize = by_year_role.values().map(|v| v.len()).max().unwrap_or(0);

    let axis_y = CONTRIB_TOP_PAD + (max_paper_stack as i32) * CONTRIB_PAPER_STEP;
    let committee_band_h =
        (max_committee_stack as i32) * CONTRIB_GLYPH_STEP + CONTRIB_COMMITTEE_BAND_START + 6;
    let viewbox_h = axis_y + committee_band_h;
    let viewbox_w = (year_count as i32) * CONTRIB_COL_W + 4;

    let col_center =
        |year_idx: usize| -> i32 { (year_idx as i32) * CONTRIB_COL_W + CONTRIB_COL_W / 2 + 2 };

    let year_labels: Vec<ContribYearLabel> = (0..year_count)
        .map(|i| ContribYearLabel {
            x: col_center(i),
            year: first + (i as i32),
        })
        .collect();

    let mut papers = Vec::new();
    for (year, es) in &by_year_pub {
        let year_idx = (*year - first) as usize;
        let cx = col_center(year_idx);
        for (stack_idx, e) in es.iter().enumerate() {
            let p = e.p;
            let title = truncate_chars(&p.title, 80);
            let mut tooltip = format!(
                "{} {} — {}: {}",
                p.conference_venue, p.conference_year, p.paper_type, title
            );
            if p.presenter_is_self {
                tooltip.push_str("  ▸ presenter");
            }
            if !p.award.is_empty() {
                tooltip.push_str("  ★ ");
                tooltip.push_str(&p.award);
            }
            papers.push(ContribPaperCell {
                x: cx - CONTRIB_PAPER_W / 2,
                y: axis_y - CONTRIB_PAPER_H - (stack_idx as i32) * CONTRIB_PAPER_STEP,
                venue_class: paper_fill_class(&p.conference_venue),
                tooltip,
                target_id: e.target_id.clone(),
                // Poster marks stay clean — no presenter/award overlays.
                is_speaker: !e.is_poster && p.presenter_is_self,
                has_award: !e.is_poster && !p.award.is_empty(),
                is_poster: e.is_poster,
            });
        }
    }

    let mut committees = Vec::new();
    for (year, rs) in &by_year_role {
        let year_idx = (*year - first) as usize;
        let cx = col_center(year_idx);
        for (stack_idx, (orig_idx, r)) in rs.iter().enumerate() {
            let cy = axis_y
                + CONTRIB_COMMITTEE_BAND_START
                + (stack_idx as i32) * CONTRIB_GLYPH_STEP;
            let leadership = is_leadership(&r.position);
            let class_name = committee_class(&r.conference_venue, leadership);
            let position_label = humanize_position(&r.position);
            let role_extra = if !r.role_title.is_empty() {
                format!(" ({})", r.role_title)
            } else {
                String::new()
            };
            let tooltip = format!(
                "{} {} — {} · {}{}",
                r.conference_venue,
                r.conference_year,
                committee_full_name(&r.committee_type),
                position_label,
                role_extra
            );
            let (shape, points) = glyph_points(&r.committee_type, cx, cy);
            committees.push(ContribCommitteeCell {
                cx,
                cy,
                shape,
                points,
                class_name,
                tooltip,
                target_id: format!("committee-{}", orig_idx),
            });
        }
    }

    ContributionGraph {
        year_count,
        viewbox_w,
        viewbox_h,
        axis_y,
        axis_label_y: axis_y + 14,
        year_labels,
        papers,
        committees,
    }
}

struct AuthorDetail {
    slug: String,
    full_name: String,
    initials: String,
    affiliation: String,
    orcid: String,
    homepage_url: String,
    google_scholar_id: String,
    publication_count: i64,
    leadership_count: i64,
    venues: String,
    first_year: String,
    last_year: String,
}

fn compute_initials(full_name: &str) -> String {
    let parts: Vec<&str> = full_name.split_whitespace().collect();
    if parts.is_empty() {
        return "?".to_string();
    }
    if parts.len() == 1 {
        return parts[0]
            .chars()
            .take(2)
            .collect::<String>()
            .to_uppercase();
    }
    let first = parts.first().unwrap().chars().next().unwrap_or('?');
    let last = parts.last().unwrap().chars().next().unwrap_or('?');
    let mut s = String::new();
    s.extend(first.to_uppercase());
    s.extend(last.to_uppercase());
    s
}

struct PublicationItem {
    title: String,
    conference_venue: String,
    conference_year: i32,
    conference_slug: String,
    paper_type: String,
    coauthors: Vec<CoauthorRef>,
    arxiv_ids: Vec<String>,
    abstract_text: String,
    video_url: String,
    presenter_is_self: bool,
    /// Award/prize text (empty when the publication won none).
    award: String,
}

struct CoauthorRef {
    slug: String,
    name: String,
    is_speaker: bool,
}

struct CommitteeRoleItem {
    conference_venue: String,
    conference_year: i32,
    conference_slug: String,
    committee_type: String,
    committee_label: String,
    position: String,
    role_title: String,
}

struct CoauthorItem {
    coauthor_slug: String,
    coauthor_name: String,
    collaboration_count: i64,
}

#[derive(Deserialize)]
pub struct AuthorSearchParams {
    #[serde(default)]
    search: String,
    /// A–Z index letter; anything not in `AUTHOR_INDEX_LETTERS` is ignored.
    #[serde(default)]
    letter: String,
}

pub async fn authors_list(
    Query(params): Query<AuthorSearchParams>,
    State(pool): State<PgPool>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let search = params.search.trim().to_string();
    let letter = params.letter.trim().to_lowercase();
    let letter = if letter.chars().count() == 1 && AUTHOR_INDEX_LETTERS.contains(letter.as_str()) {
        letter
    } else {
        String::new()
    };

    // Total author count for the search-first prompt ("Search N authors by name").
    let total_count = sqlx::query_scalar!(r#"SELECT COUNT(*) as "count!" FROM authors"#)
        .fetch_one(&pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error counting authors: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Search-first: render no table until the user types. This avoids ever building
    // the ~11k-row table on an empty query. Non-empty searches are capped at 100.
    let authors: Vec<AuthorListItem> = if search.is_empty() {
        Vec::new()
    } else {
        let search_pattern = format!("%{}%", search);
        sqlx::query!(
            r#"
            SELECT
                a.slug as "slug!",
                a.full_name,
                COALESCE(ast.recent_affiliation, a.affiliation, '') as "affiliation!",
                COALESCE(ast.first_year::text, '') as "first_year!",
                COALESCE(ast.last_year::text, '') as "last_year!"
            FROM authors a
            LEFT JOIN author_stats ast ON a.id = ast.id
            WHERE a.full_name ILIKE $1 OR a.normalized_name ILIKE $1
            ORDER BY a.full_name
            LIMIT 100
            "#,
            search_pattern
        )
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .into_iter()
        .map(|row| AuthorListItem {
            slug: row.slug,
            full_name: row.full_name,
            affiliation: row.affiliation,
            first_year: row.first_year,
            last_year: row.last_year,
        })
        .collect()
    };

    // Check if this is an HTMX request
    let is_htmx = headers.get("hx-request").is_some();

    let html = if is_htmx {
        // Return partial template for HTMX requests
        let template = AuthorsTablePartialTemplate {
            authors,
            search_term: search,
            total_count,
        };
        template.render()
    } else {
        // Return full page for regular requests
        let index_authors = if letter.is_empty() || !search.is_empty() {
            Vec::new()
        } else {
            sqlx::query_as!(
                AuthorIndexItem,
                r#"SELECT slug as "slug!", full_name FROM authors WHERE slug LIKE $1 || '%' ORDER BY slug"#,
                letter
            )
            .fetch_all(&pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error loading author index: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?
        };
        let letters = AUTHOR_INDEX_LETTERS
            .chars()
            .map(|c| (c.to_string(), c.to_ascii_uppercase().to_string()))
            .collect();
        let template = AuthorsListTemplate {
            authors,
            search_term: search,
            total_count,
            letters,
            letter,
            index_authors,
        };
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

pub async fn author_detail(
    Path(slug): Path<String>,
    State(pool): State<PgPool>,
) -> Result<Response, StatusCode> {
    // Get author with stats
    let author = sqlx::query!(
        r#"
        SELECT
            a.id,
            a.slug as "slug!",
            a.full_name,
            COALESCE(ast.recent_affiliation, a.affiliation, '') as "affiliation!",
            COALESCE(a.orcid, '') as "orcid!",
            COALESCE(a.homepage_url, '') as "homepage_url!",
            COALESCE(a.google_scholar_id, '') as "google_scholar_id!",
            COALESCE(ast.publication_count, 0) as "publication_count!",
            COALESCE(ast.leadership_count, 0) as "leadership_count!",
            COALESCE(array_to_string(ast.venues, ', '), '') as "venues!",
            COALESCE(ast.first_year::text, '') as "first_year!",
            COALESCE(ast.last_year::text, '') as "last_year!"
        FROM authors a
        LEFT JOIN author_stats ast ON a.id = ast.id
        WHERE a.slug = $1
        "#,
        slug
    )
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .ok_or(StatusCode::NOT_FOUND)?;

    let author_id = author.id;

    // Get publications
    let publications: Vec<PublicationItem> = sqlx::query!(
        r#"
        SELECT
            p.title,
            c.venue as "conference_venue!",
            c.year as "conference_year!",
            LOWER(c.venue) || '-' || c.year::text as "conference_slug!",
            p.paper_type::text as "paper_type!",
            COALESCE(
                array_agg(a2.slug ORDER BY au2.author_position) FILTER (WHERE a2.id IS NOT NULL),
                ARRAY[]::text[]
            ) as "coauthor_slugs!",
            COALESCE(
                array_agg(a2.full_name ORDER BY au2.author_position) FILTER (WHERE a2.id IS NOT NULL),
                ARRAY[]::text[]
            ) as "coauthor_names!",
            COALESCE(
                array_agg(au2.is_presenter ORDER BY au2.author_position) FILTER (WHERE a2.id IS NOT NULL),
                ARRAY[]::boolean[]
            ) as "coauthor_is_speaker!",
            COALESCE(bool_or(au.is_presenter), false) as "presenter_is_self!",
            COALESCE(p.arxiv_ids, ARRAY[]::text[]) as "arxiv_ids!",
            COALESCE(p.abstract, '') as "abstract_text!",
            COALESCE(p.video_url, '') as "video_url!",
            COALESCE(p.award, '') as "award!"
        FROM authorships au
        JOIN publications p ON au.publication_id = p.id
        JOIN conferences c ON p.conference_id = c.id
        LEFT JOIN authorships au2 ON p.id = au2.publication_id AND au2.author_id != $1
        LEFT JOIN authors a2 ON au2.author_id = a2.id
        WHERE au.author_id = $1
        GROUP BY p.id, p.title, c.venue, c.year, p.paper_type, p.arxiv_ids, p.abstract, p.video_url, p.award
        ORDER BY c.year DESC, c.venue
        "#,
        author_id
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error fetching publications: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .into_iter()
    .map(|row| {
        let coauthors: Vec<CoauthorRef> = row
            .coauthor_slugs
            .into_iter()
            .zip(row.coauthor_names)
            .zip(row.coauthor_is_speaker)
            .map(|((slug, name), is_speaker)| CoauthorRef {
                slug,
                name,
                is_speaker,
            })
            .collect();
        PublicationItem {
            title: row.title,
            conference_venue: row.conference_venue,
            conference_year: row.conference_year,
            conference_slug: row.conference_slug,
            paper_type: row.paper_type,
            coauthors,
            arxiv_ids: row.arxiv_ids,
            abstract_text: row.abstract_text,
            video_url: row.video_url,
            presenter_is_self: row.presenter_is_self,
            award: row.award,
        }
    })
    .collect();

    // Get committee roles
    let committee_roles: Vec<CommitteeRoleItem> = sqlx::query!(
        r#"
        SELECT
            c.venue as "conference_venue!",
            c.year as "conference_year!",
            LOWER(c.venue) || '-' || c.year::text as "conference_slug!",
            cr.committee::text as "committee_type!",
            cr.position::text as "position!",
            COALESCE(cr.role_title, '') as "role_title!"
        FROM committee_roles cr
        JOIN conferences c ON cr.conference_id = c.id
        WHERE cr.author_id = $1
        ORDER BY c.year DESC, c.venue, cr.committee
        "#,
        author_id
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error fetching committee roles: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .into_iter()
    .map(|row| CommitteeRoleItem {
        conference_venue: row.conference_venue,
        conference_year: row.conference_year,
        conference_slug: row.conference_slug,
        committee_label: committee_full_name(&row.committee_type).to_string(),
        committee_type: row.committee_type,
        position: row.position,
        role_title: row.role_title,
    })
    .collect();

    // Get coauthors
    let coauthors = sqlx::query!(
        r#"
        SELECT
            a.slug as "coauthor_slug!",
            a.full_name as coauthor_name,
            cp.collaboration_count
        FROM coauthor_pairs cp
        JOIN authors a ON (
            CASE
                WHEN cp.author1_id = $1 THEN cp.author2_id
                ELSE cp.author1_id
            END = a.id
        )
        WHERE cp.author1_id = $1 OR cp.author2_id = $1
        ORDER BY cp.collaboration_count DESC, a.full_name
        LIMIT 20
        "#,
        author_id
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error fetching coauthors: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .into_iter()
    .map(|row| CoauthorItem {
        coauthor_slug: row.coauthor_slug,
        coauthor_name: row.coauthor_name,
        collaboration_count: row.collaboration_count.unwrap_or(0),
    })
    .collect();

    // True distinct-collaborator count (the `coauthors` list above is LIMIT 20).
    let collaborator_count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) as "count!"
        FROM coauthor_pairs
        WHERE author1_id = $1 OR author2_id = $1
        "#,
        author_id
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        tracing::error!("Database error counting collaborators: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let (talks, posters): (Vec<PublicationItem>, Vec<PublicationItem>) = publications
        .into_iter()
        .partition(|p| p.paper_type != "poster");

    let contribution = build_contribution_graph(&talks, &posters, &committee_roles);

    let initials = compute_initials(&author.full_name);

    // Committee-service counts by type for the stat tiles.
    let pc_count = committee_roles
        .iter()
        .filter(|r| r.committee_type == "PC")
        .count();
    let sc_count = committee_roles
        .iter()
        .filter(|r| r.committee_type == "SC")
        .count();
    let oc_count = committee_roles
        .iter()
        .filter(|r| r.committee_type == "OC")
        .count();

    let json_ld = {
        let mut same_as = Vec::new();
        if !author.orcid.is_empty() {
            same_as.push(format!("https://orcid.org/{}", author.orcid));
        }
        if !author.google_scholar_id.is_empty() {
            same_as.push(format!("https://scholar.google.com/citations?user={}", author.google_scholar_id));
        }
        let mut person = serde_json::json!({
            "@context": "https://schema.org",
            "@type": "Person",
            "name": author.full_name,
            "url": format!("{}/authors/{}", crate::utils::public_base_url(), author.slug),
        });
        // No givenName/familyName: the DB's given_name/family_name are normalized
        // match keys (lowercase, accents stripped), not display names.
        if !author.affiliation.is_empty() {
            person["affiliation"] = serde_json::json!({"@type": "Organization", "name": author.affiliation});
        }
        if !author.orcid.is_empty() {
            person["identifier"] = serde_json::json!(format!("https://orcid.org/{}", author.orcid));
        }
        if !author.homepage_url.is_empty() {
            same_as.push(author.homepage_url.clone());
        }
        if !same_as.is_empty() {
            person["sameAs"] = serde_json::json!(same_as);
        }
        crate::utils::json_ld(&person)
    };

    let venues = join_with_and(
        &author
            .venues
            .split(", ")
            .filter(|v| !v.is_empty())
            .map(crate::handlers::export::display_venue)
            .collect::<Vec<_>>()
            .join(", "),
    );
    let meta_description = author_meta_description(&AuthorSummary {
        name: &author.full_name,
        affiliation: &author.affiliation,
        talks: talks.len(),
        posters: posters.len(),
        committee_roles: committee_roles.len(),
        venues: &venues,
        first_year: &author.first_year,
        last_year: &author.last_year,
    });

    let template = AuthorDetailTemplate {
        json_ld,
        meta_description,
        author: AuthorDetail {
            slug: author.slug,
            full_name: author.full_name,
            initials,
            affiliation: author.affiliation,
            orcid: author.orcid,
            homepage_url: author.homepage_url,
            google_scholar_id: author.google_scholar_id,
            publication_count: author.publication_count,
            leadership_count: author.leadership_count,
            venues,
            first_year: author.first_year,
            last_year: author.last_year,
        },
        talks,
        posters,
        committee_roles,
        pc_count,
        sc_count,
        oc_count,
        coauthors,
        collaborator_count,
        contribution,
    };

    match template.render() {
        Ok(html) => Ok(Html(html).into_response()),
        Err(e) => {
            tracing::error!("Template error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

struct AuthorSummary<'a> {
    name: &'a str,
    affiliation: &'a str,
    talks: usize,
    posters: usize,
    committee_roles: usize,
    /// Already joined for prose ("QCrypt, QIP and TQC").
    venues: &'a str,
    first_year: &'a str,
    last_year: &'a str,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The page's `<meta name="description">`, which search engines show as the
/// snippet: "Jane Doe (Example University): 3 talks and 2 posters at QCrypt, QIP
/// and TQC, 2024–2026. …". Unique per author, unlike the site default.
fn author_meta_description(a: &AuthorSummary) -> String {
    let mut s = a.name.to_string();
    if !a.affiliation.is_empty() {
        s.push_str(&format!(" ({})", a.affiliation));
    }
    let mut parts = Vec::new();
    if a.talks > 0 {
        parts.push(plural(a.talks, "talk", "talks"));
    }
    if a.posters > 0 {
        parts.push(plural(a.posters, "poster", "posters"));
    }
    if a.committee_roles > 0 {
        parts.push(plural(a.committee_roles, "committee role", "committee roles"));
    }
    if parts.is_empty() {
        s.push_str(" on QuantumDB");
    } else {
        s.push_str(": ");
        s.push_str(&join_with_and(&parts.join(", ")));
        if !a.venues.is_empty() {
            s.push_str(" at ");
            s.push_str(a.venues);
        }
        match (a.first_year, a.last_year) {
            ("", _) | (_, "") => {}
            (f, l) if f == l => s.push_str(&format!(" in {f}")),
            (f, l) => s.push_str(&format!(", {f}–{l}")),
        }
    }
    s.push_str(". Talks, posters, co-authors and committee service at the QIP, QCrypt and TQC conferences.");
    s
}

/// "QIP, QCRYPT, TQC" → "QIP, QCRYPT and TQC" (for the prose masthead line).
fn join_with_and(list: &str) -> String {
    match list.rsplit_once(", ") {
        Some((head, last)) => format!("{head} and {last}"),
        None => list.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{author_meta_description, join_with_and, AuthorSummary};

    fn summary<'a>(talks: usize, posters: usize, roles: usize, first: &'a str, last: &'a str) -> AuthorSummary<'a> {
        AuthorSummary {
            name: "Ada Example",
            affiliation: "Uni X",
            talks,
            posters,
            committee_roles: roles,
            venues: "QCrypt and QIP",
            first_year: first,
            last_year: last,
        }
    }

    #[test]
    fn meta_description_lists_counts_venues_and_years() {
        assert_eq!(
            author_meta_description(&summary(3, 2, 0, "2024", "2026")),
            "Ada Example (Uni X): 3 talks and 2 posters at QCrypt and QIP, 2024–2026. \
             Talks, posters, co-authors and committee service at the QIP, QCrypt and TQC conferences."
        );
    }

    #[test]
    fn meta_description_singular_and_single_year() {
        let d = author_meta_description(&summary(0, 1, 1, "2019", "2019"));
        assert!(d.starts_with("Ada Example (Uni X): 1 poster and 1 committee role at QCrypt and QIP in 2019."), "{d}");
    }

    #[test]
    fn meta_description_without_contributions() {
        let d = author_meta_description(&summary(0, 0, 0, "", ""));
        assert!(d.starts_with("Ada Example (Uni X) on QuantumDB. "), "{d}");
    }

    #[test]
    fn joins_venue_lists() {
        assert_eq!(join_with_and("QIP, QCRYPT, TQC"), "QIP, QCRYPT and TQC");
        assert_eq!(join_with_and("QIP, TQC"), "QIP and TQC");
        assert_eq!(join_with_and("QIP"), "QIP");
        assert_eq!(join_with_and(""), "");
    }
}
