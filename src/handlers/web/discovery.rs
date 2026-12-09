//! Discovery files for crawlers and AI agents: robots.txt, sitemap.xml, llms.txt,
//! plus the Google Search Console verification file.

use askama::Template;
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use sqlx::PgPool;

use crate::handlers::web::authors::AUTHOR_INDEX_LETTERS;
use crate::utils::{
    public_base_url, xml_escape, CONTACT_EMAIL, DATA_LICENSE_URL, HOW_TO_CITE, SOURCE_REPO,
};

const CACHE_CONTROL: &str = "public, max-age=3600";

fn text(content_type: &'static str, body: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(content_type)),
            (header::CACHE_CONTROL, HeaderValue::from_static(CACHE_CONTROL)),
        ],
        body,
    )
        .into_response()
}

fn db_err(e: sqlx::Error) -> StatusCode {
    tracing::error!("Discovery query failed: {e:?}");
    StatusCode::INTERNAL_SERVER_ERROR
}

/// Every crawler, AI crawlers included, is welcome. Only the admin routes are off limits.
pub async fn robots_txt() -> Response {
    let base = public_base_url();
    text(
        "text/plain; charset=utf-8",
        format!(
            "# QuantumDB: open data (CC0) on the QIP, QCrypt and TQC conferences.\n\
             # Agents: see {base}/llms.txt for bulk exports (one request per conference).\n\
             User-agent: *\n\
             Allow: /\n\
             Disallow: /admin/\n\
             \n\
             Sitemap: {base}/sitemap.xml\n"
        ),
    )
}

/// Google Search Console ownership proof for https://quantumdb.iaqi.org/ (HTML-file method).
/// The token belongs to the IAQI Google account; removing this route un-verifies the site.
pub const GOOGLE_SITE_VERIFICATION: &str = "google0bfcb07478a021f4";

pub async fn google_site_verification() -> Response {
    text(
        "text/html; charset=utf-8",
        format!("google-site-verification: {GOOGLE_SITE_VERIFICATION}.html"),
    )
}

/// Router fallback for unmatched paths. A GET/HEAD of a trailing-slash URL
/// (`/authors/x/`) is 308-redirected to its slash-less form; everything else is a
/// plain 404. Without this, unknown paths used to fall through to the auth layer
/// and answer 401, which crawlers record as an access error.
pub async fn fallback(method: Method, uri: Uri) -> Response {
    if method == Method::GET || method == Method::HEAD {
        if let Some(target) = trailing_slash_redirect(&uri) {
            return Redirect::permanent(&target).into_response();
        }
    }
    (StatusCode::NOT_FOUND, "Not Found").into_response()
}

/// `/authors/x/?a=1` → `/authors/x?a=1`. None for `/`, for paths that aren't
/// slash-terminated, and for anything a browser could read as another host:
/// `//host/` → `//host` is protocol-relative, and browsers treat `\` like `/`,
/// so `/\host/` → `/\host` is too. Any backslash or control character is refused.
fn trailing_slash_redirect(uri: &Uri) -> Option<String> {
    let path = uri.path();
    if path.len() <= 1 || !path.ends_with('/') {
        return None;
    }
    if path.bytes().any(|b| b == b'\\' || b.is_ascii_control()) {
        return None;
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() || trimmed.starts_with("//") {
        return None;
    }
    Some(match uri.query() {
        Some(q) => format!("{trimmed}?{q}"),
        None => trimmed.to_string(),
    })
}

/// Every public page Google should index. No `<lastmod>`: production is rebuilt
/// from the CSVs, so every row's `updated_at` is the rebuild date. Claiming that
/// all 11k pages changed on each deploy teaches crawlers to ignore the field.
pub async fn sitemap_xml(State(pool): State<PgPool>) -> Result<Response, StatusCode> {
    let base = public_base_url();
    let conferences = sqlx::query_scalar!(
        r#"SELECT LOWER(venue) || '-' || year::text as "slug!" FROM conferences ORDER BY venue, year"#
    )
    .fetch_all(&pool)
    .await
    .map_err(db_err)?;
    let authors = sqlx::query_scalar!(r#"SELECT slug as "slug!" FROM authors ORDER BY slug"#)
        .fetch_all(&pool)
        .await
        .map_err(db_err)?;

    let static_paths: Vec<String> = ["/", "/conferences", "/authors", "/publications", "/about", "/llms.txt"]
        .iter()
        .map(|p| p.to_string())
        .chain(AUTHOR_INDEX_LETTERS.chars().map(|l| format!("/authors?letter={l}")))
        .collect();

    let mut xml = String::with_capacity(100 * (conferences.len() + authors.len() + static_paths.len()));
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    let mut url = |loc: String| {
        xml.push_str("  <url><loc>");
        xml.push_str(&xml_escape(&loc));
        xml.push_str("</loc></url>\n");
    };
    for path in static_paths {
        url(format!("{base}{path}"));
    }
    for slug in conferences {
        url(format!("{base}/conferences/{slug}"));
    }
    for slug in authors {
        url(format!("{base}/authors/{slug}"));
    }
    xml.push_str("</urlset>\n");
    Ok(text("application/xml; charset=utf-8", xml))
}

#[derive(Template)]
#[template(path = "llms.txt")]
struct LlmsTxtTemplate<'a> {
    base: &'a str,
    source_repo: &'a str,
    license_url: &'a str,
    how_to_cite: &'a str,
    contact: &'a str,
    conference_count: i64,
    talk_count: i64,
    poster_count: i64,
    author_count: i64,
    committee_count: i64,
    qip_years: String,
    qcrypt_years: String,
    tqc_years: String,
}

pub async fn llms_txt(State(pool): State<PgPool>) -> Result<Response, StatusCode> {
    let counts = sqlx::query!(
        r#"
        SELECT
            (SELECT COUNT(*) FROM conferences) as "conferences!",
            (SELECT COUNT(*) FROM publications WHERE paper_type <> 'poster') as "talks!",
            (SELECT COUNT(*) FROM publications WHERE paper_type = 'poster') as "posters!",
            (SELECT COUNT(*) FROM authors) as "authors!",
            (SELECT COUNT(*) FROM committee_roles) as "committee_roles!"
        "#
    )
    .fetch_one(&pool)
    .await
    .map_err(db_err)?;

    let spans = sqlx::query!(
        r#"SELECT venue, MIN(year) as "first!", MAX(year) as "last!" FROM conferences GROUP BY venue"#
    )
    .fetch_all(&pool)
    .await
    .map_err(db_err)?;
    let years = |venue: &str| {
        spans
            .iter()
            .find(|s| s.venue == venue)
            .map(|s| format!("{}–{}", s.first, s.last))
            .unwrap_or_else(|| "years vary".to_string())
    };

    let body = LlmsTxtTemplate {
        base: public_base_url(),
        source_repo: SOURCE_REPO,
        license_url: DATA_LICENSE_URL,
        how_to_cite: HOW_TO_CITE,
        contact: CONTACT_EMAIL,
        conference_count: counts.conferences,
        talk_count: counts.talks,
        poster_count: counts.posters,
        author_count: counts.authors,
        committee_count: counts.committee_roles,
        qip_years: years("QIP"),
        qcrypt_years: years("QCRYPT"),
        tqc_years: years("TQC"),
    }
    .render()
    .map_err(|e| {
        tracing::error!("llms.txt template error: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(text("text/markdown; charset=utf-8", body))
}

#[cfg(test)]
mod tests {
    use super::trailing_slash_redirect;
    use axum::http::Uri;

    fn redirect(uri: &str) -> Option<String> {
        trailing_slash_redirect(&uri.parse::<Uri>().unwrap())
    }

    #[test]
    fn strips_trailing_slashes_and_keeps_the_query() {
        assert_eq!(redirect("/authors/x/").as_deref(), Some("/authors/x"));
        assert_eq!(redirect("/authors//").as_deref(), Some("/authors"));
        assert_eq!(redirect("/authors/?letter=b").as_deref(), Some("/authors?letter=b"));
    }

    #[test]
    fn leaves_root_and_slashless_paths_alone() {
        assert_eq!(redirect("/"), None);
        assert_eq!(redirect("/authors/x"), None);
    }

    #[test]
    fn never_redirects_off_site() {
        // "//evil.example/" → "//evil.example" would be a protocol-relative URL.
        assert_eq!(redirect("//evil.example/"), None);
        assert_eq!(redirect("///"), None);
        // Browsers read "/\evil.example" as "//evil.example".
        assert_eq!(redirect("/\\evil.example/"), None);
        assert_eq!(redirect("/a\\b/"), None);
        // Percent-encoded backslash stays encoded in Location, so it is a plain path.
        assert_eq!(redirect("/%5Cevil.example/").as_deref(), Some("/%5Cevil.example"));
    }
}
