mod common;

use axum_test::TestServer;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

/// Helper to create a test server
async fn setup() -> TestServer {
    let pool = common::create_test_pool().await;
    let app = common::create_test_app(pool);
    TestServer::new(app).unwrap()
}

/// Generate a unique year for test conferences (to avoid unique constraint violations)
fn unique_test_year() -> i32 {
    use std::sync::atomic::{AtomicI32, Ordering};
    static COUNTER: AtomicI32 = AtomicI32::new(5000);
    // Each call gets a unique year starting from 5000
    COUNTER.fetch_add(1, Ordering::SeqCst)
}

// ============================================================================
// Conference API Tests
// ============================================================================

#[tokio::test]
async fn test_list_conferences() {
    let server = setup().await;

    let response = server.get("/conferences").await;
    response.assert_status_ok();

    // Should return an array
    let conferences: Vec<serde_json::Value> = response.json();
    assert!(!conferences.is_empty(), "Should have seeded conference data");
}

#[tokio::test]
async fn test_list_and_retrieve_existing_conferences() {
    let server = setup().await;

    // List all conferences
    let response = server.get("/conferences").await;
    response.assert_status_ok();
    let conferences: Vec<serde_json::Value> = response.json();

    // Print summary of conferences found
    println!("Found {} conferences", conferences.len());

    // Verify we have data
    assert!(!conferences.is_empty(), "Should have seeded conference data");

    // Try to retrieve each of the first 5 conferences by ID
    let test_count = std::cmp::min(5, conferences.len());
    for conference in conferences.iter().take(test_count) {
        let id = conference["id"].as_str().expect("Conference should have an id");
        let venue = conference["venue"].as_str().unwrap_or("unknown");
        let year = conference["year"].as_i64().unwrap_or(0);

        println!("Retrieving conference: {} {} (id: {})", venue, year, id);

        // Retrieve the conference by ID
        let response = server.get(&format!("/conferences/{}", id)).await;
        response.assert_status_ok();

        let fetched: serde_json::Value = response.json();

        // Verify the fetched conference matches
        assert_eq!(fetched["id"], conference["id"], "Conference ID should match");
        assert_eq!(fetched["venue"], conference["venue"], "Conference venue should match");
        assert_eq!(fetched["year"], conference["year"], "Conference year should match");

        // Verify required fields are present
        assert!(fetched["id"].is_string(), "id should be a string");
        assert!(fetched["venue"].is_string(), "venue should be a string");
        assert!(fetched["year"].is_number(), "year should be a number");
        assert!(fetched["created_at"].is_string(), "created_at should be present");
        assert!(fetched["updated_at"].is_string(), "updated_at should be present");
    }

    // Verify we tested all we intended to
    println!("Successfully retrieved {} conferences by ID", test_count);
}

#[tokio::test]
async fn test_get_conference_not_found() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.get(&format!("/conferences/{}", fake_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
#[serial]
async fn test_conference_crud() {
    let server = setup().await;
    let test_year = unique_test_year();

    // Create a new conference
    let create_body = json!({
        "venue": "QIP",
        "year": test_year,
        "city": "Test City",
        "country": "Test Country",
        "country_code": "TC",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/conferences").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create conference: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let conference_id = created["id"].as_str().expect("Created conference should have an id");

    // Read the created conference
    let response = server.get(&format!("/conferences/{}", conference_id)).await;
    response.assert_status_ok();
    let fetched: serde_json::Value = response.json();
    assert_eq!(fetched["venue"], "QIP");
    assert_eq!(fetched["year"], test_year);
    assert_eq!(fetched["city"], "Test City");

    // Update the conference
    let update_body = json!({
        "venue": "QIP",
        "year": test_year,
        "city": "Updated City",
        "modifier": "test_user"
    });

    let response = server
        .put(&format!("/conferences/{}", conference_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["city"], "Updated City");

    // Delete the conference
    let response = server.delete(&format!("/conferences/{}", conference_id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    // Verify it's deleted
    let response = server.get(&format!("/conferences/{}", conference_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
async fn test_conference_venue_validation() {
    let server = setup().await;

    // Try to create with invalid venue - rejected by the CHECK constraint,
    // surfaced as a 400 (client error), not a 500.
    let create_body = json!({
        "venue": "INVALID",
        "year": unique_test_year(),
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/conferences").json(&create_body).await;
    response.assert_status(axum::http::StatusCode::BAD_REQUEST);
}

// ============================================================================
// Author API Tests
// ============================================================================

#[tokio::test]
async fn test_list_authors() {
    let server = setup().await;

    let response = server.get("/authors").await;
    response.assert_status_ok();

    let authors: Vec<serde_json::Value> = response.json();
    // May be empty if no authors seeded, that's ok
    assert!(authors.is_empty() || !authors.is_empty());
}

#[tokio::test]
#[serial]
async fn test_author_crud() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create a new author
    let create_body = json!({
        "full_name": format!("Test Author {}", unique_suffix),
        "family_name": "Author",
        "given_name": "Test",
        "orcid": "0000-0001-2345-6789",
        "homepage_url": "https://example.com",
        "affiliation": "Test University",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/authors").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create author: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let author_id = created["id"].as_str().expect("Created author should have an id");
    assert!(created["full_name"].as_str().unwrap().contains("Test Author"));
    assert!(created["normalized_name"].as_str().unwrap().contains("test author"));

    // Read the created author
    let response = server.get(&format!("/authors/{}", author_id)).await;
    response.assert_status_ok();

    // Update the author
    let update_body = json!({
        "affiliation": "Updated University",
        "modifier": "test_user"
    });

    let response = server
        .put(&format!("/authors/{}", author_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["affiliation"], "Updated University");

    // Delete the author
    let response = server.delete(&format!("/authors/{}", author_id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);
}

#[tokio::test]
#[serial]
async fn test_author_search() {
    let server = setup().await;
    let unique_id = Uuid::new_v4().simple().to_string();

    // Create an author to search for
    let create_body = json!({
        "full_name": format!("Searchable{} Person", unique_id),
        "family_name": "Person",
        "given_name": format!("Searchable{}", unique_id),
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/authors").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create author: {} - {}", response.status_code(), body);
    }
    let created: serde_json::Value = response.json();
    let author_id = created["id"].as_str().unwrap();

    // Search for the author
    let response = server.get(&format!("/authors?search=Searchable{}", unique_id)).await;
    response.assert_status_ok();
    let authors: Vec<serde_json::Value> = response.json();
    assert!(authors.iter().any(|a| a["full_name"].as_str().unwrap().contains(&unique_id)));

    // Cleanup
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
async fn test_author_pagination() {
    let server = setup().await;

    let response = server.get("/authors?limit=5&offset=0").await;
    response.assert_status_ok();
    let authors: Vec<serde_json::Value> = response.json();
    assert!(authors.len() <= 5);
}

#[tokio::test]
async fn test_author_orcid_validation() {
    let server = setup().await;

    // Try to create with invalid ORCID format
    let create_body = json!({
        "full_name": "Invalid ORCID Author",
        "orcid": "invalid-orcid",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/authors").json(&create_body).await;
    // Rejected by the ORCID CHECK constraint, surfaced as a 400 (client error).
    response.assert_status(axum::http::StatusCode::BAD_REQUEST);
}

// ============================================================================
// Publication API Tests
// ============================================================================

#[tokio::test]
async fn test_list_publications() {
    let server = setup().await;

    let response = server.get("/publications").await;
    response.assert_status_ok();

    let publications: Vec<serde_json::Value> = response.json();
    // May be empty, that's ok
    assert!(publications.is_empty() || !publications.is_empty());
}

#[tokio::test]
#[serial]
async fn test_publication_crud() {
    let server = setup().await;

    // First, get a conference ID to use
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create a new publication
    let create_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("test-pub-{}", Uuid::new_v4()),
        "title": "Test Publication Title",
        "abstract": "This is a test abstract for the publication.",
        "paper_type": "regular",
        "arxiv_ids": ["2301.12345"],
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/publications").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create publication: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let pub_id = created["id"].as_str().expect("Created publication should have an id");
    assert_eq!(created["title"], "Test Publication Title");

    // Read the created publication
    let response = server.get(&format!("/publications/{}", pub_id)).await;
    response.assert_status_ok();

    // Update the publication
    let update_body = json!({
        "title": "Updated Publication Title",
        "modifier": "test_user"
    });

    let response = server
        .put(&format!("/publications/{}", pub_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["title"], "Updated Publication Title");

    // Delete the publication
    let response = server.delete(&format!("/publications/{}", pub_id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);
}

#[tokio::test]
#[serial]
async fn test_publication_full_text_search() {
    let server = setup().await;

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create a publication with specific searchable content
    let unique_term = format!("quantumentanglement{}", Uuid::new_v4().simple());
    let create_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("search-test-{}", Uuid::new_v4()),
        "title": format!("Research on {}", unique_term),
        "abstract": "Exploring quantum entanglement in distributed systems.",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/publications").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create publication: {} - {}", response.status_code(), body);
    }
    let created: serde_json::Value = response.json();
    let pub_id = created["id"].as_str().unwrap();

    // Search for it
    let response = server
        .get(&format!("/publications?search={}", unique_term))
        .await;
    response.assert_status_ok();
    let results: Vec<serde_json::Value> = response.json();
    assert!(!results.is_empty(), "Should find the publication by search");

    // Cleanup
    server.delete(&format!("/publications/{}", pub_id)).await;
}

#[tokio::test]
#[serial]
async fn test_publication_search_by_abstract() {
    let server = setup().await;

    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Unique term lives ONLY in the abstract (not the title), so a match proves
    // the abstract (weight B) portion of search_vector is exercised.
    let unique_term = format!("quantumdecoherence{}", Uuid::new_v4().simple());
    let create_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("abstract-search-{}", Uuid::new_v4()),
        "title": "A Generic Publication Title",
        "abstract": format!("This work investigates {} at scale.", unique_term),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create publication: {} - {}", response.status_code(), body);
    }
    let created: serde_json::Value = response.json();
    let pub_id = created["id"].as_str().unwrap();

    let response = server
        .get(&format!("/publications?search={}", unique_term))
        .await;
    response.assert_status_ok();
    let results: Vec<serde_json::Value> = response.json();
    assert!(
        results.iter().any(|p| p["id"].as_str() == Some(pub_id)),
        "Should find the publication by a term in its abstract"
    );

    // Cleanup
    server.delete(&format!("/publications/{}", pub_id)).await;
}

#[tokio::test]
#[serial]
async fn test_publication_search_by_author_name() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Unique author token lives ONLY in the author name — not the title or
    // abstract — so a match proves author names (weight C, trigger-maintained
    // author_names_text) are folded into the publication search_vector.
    let author_token = format!("zzqauthor{}", unique_suffix);
    let author_body = json!({
        "full_name": format!("Testy {}", author_token),
        "family_name": author_token,
        "given_name": "Testy",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create author: {} - {}", response.status_code(), body);
    }
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("author-search-{}", unique_suffix),
        "title": "Publication with no searchable token in title or abstract",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    let authorship_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": format!("Testy {}", author_token),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create authorship: {} - {}", response.status_code(), body);
    }
    let authorship: serde_json::Value = response.json();
    let authorship_id = authorship["id"].as_str().unwrap();

    // Search by the author's name — the publication should be found.
    let response = server
        .get(&format!("/publications?search={}", author_token))
        .await;
    response.assert_status_ok();
    let results: Vec<serde_json::Value> = response.json();
    assert!(
        results.iter().any(|p| p["id"].as_str() == Some(publication_id)),
        "Should find the publication by its author's name"
    );

    // Cleanup: authorship -> publication -> author
    server.delete(&format!("/authorships/{}", authorship_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_publication_search_author_stemmable_surname() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // "Childs" is stemmed by the english config to "child" but kept intact by
    // the simple config. Author names are stored 'simple', so a search for
    // "Childs" only matches via the OR-ed simple tsquery in the handler — this
    // test guards that branch against regressions.
    let author_body = json!({
        "full_name": format!("Stem Test {} Childs", unique_suffix),
        "family_name": "Childs",
        "given_name": format!("Stem Test {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("stem-search-{}", unique_suffix),
        "title": "Publication authored by a stemmable surname",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    let authorship_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": format!("S. T. Childs {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship_body).await;
    let authorship: serde_json::Value = response.json();
    let authorship_id = authorship["id"].as_str().unwrap();

    // Searching the stemmable surname must still find the publication.
    let response = server.get("/publications?search=Childs").await;
    response.assert_status_ok();
    let results: Vec<serde_json::Value> = response.json();
    assert!(
        results.iter().any(|p| p["id"].as_str() == Some(publication_id)),
        "Should find the publication by a stemmable author surname via the simple tsquery"
    );

    // Cleanup: authorship -> publication -> author
    server.delete(&format!("/authorships/{}", authorship_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_publication_search_authorship_removal() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Verifies the authorships DELETE trigger recomputes author_names_text:
    // after unlinking the author, the publication must no longer match the
    // author's name.
    let author_token = format!("zzqremoval{}", unique_suffix);
    let author_body = json!({
        "full_name": format!("Removed {}", author_token),
        "family_name": author_token,
        "given_name": "Removed",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("removal-search-{}", unique_suffix),
        "title": "Publication whose author link will be removed",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    let authorship_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": format!("Removed {}", author_token),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship_body).await;
    let authorship: serde_json::Value = response.json();
    let authorship_id = authorship["id"].as_str().unwrap();

    // Before removal: the author name matches.
    let response = server
        .get(&format!("/publications?search={}", author_token))
        .await;
    let results: Vec<serde_json::Value> = response.json();
    assert!(
        results.iter().any(|p| p["id"].as_str() == Some(publication_id)),
        "Publication should match the author's name while the authorship exists"
    );

    // Remove the authorship — the DELETE trigger should clear author_names_text.
    server.delete(&format!("/authorships/{}", authorship_id)).await;

    // After removal: the author name no longer matches this publication.
    let response = server
        .get(&format!("/publications?search={}", author_token))
        .await;
    response.assert_status_ok();
    let results: Vec<serde_json::Value> = response.json();
    assert!(
        !results.iter().any(|p| p["id"].as_str() == Some(publication_id)),
        "Publication should no longer match the author's name after the authorship is removed"
    );

    // Cleanup
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_authorship_removal_drops_presenter() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // A presenter is a flag on the authorship row, so removing the presenter's
    // authorship must succeed and leave the publication with no presenters.
    let author_token = format!("zzqpresenter{}", unique_suffix);
    let author_body = json!({
        "full_name": format!("Presenter {}", author_token),
        "family_name": author_token,
        "given_name": "Presenter",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("presenter-clear-{}", unique_suffix),
        "title": "Publication whose presenter's authorship will be removed",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Link the author as the talk's presenter.
    let authorship_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": format!("Presenter {}", author_token),
        "is_presenter": true,
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship_body).await;
    let authorship: serde_json::Value = response.json();
    assert_eq!(authorship["is_presenter"], true);
    let authorship_id = authorship["id"].as_str().unwrap();

    let response = server.get(&format!("/publications/{}", publication_id)).await;
    response.assert_status_ok();
    let before: serde_json::Value = response.json();
    assert_eq!(
        before["presenter_author_ids"],
        json!([author_id]),
        "Presenter should be set before its authorship is removed"
    );

    let response = server
        .delete(&format!("/authorships/{}", authorship_id))
        .await;
    assert_eq!(
        response.status_code().as_u16(),
        204,
        "Deleting the presenter's authorship must succeed; got {}",
        response.status_code()
    );

    let response = server.get(&format!("/publications/{}", publication_id)).await;
    response.assert_status_ok();
    let after: serde_json::Value = response.json();
    assert_eq!(
        after["presenter_author_ids"],
        json!([]),
        "presenter_author_ids must be empty after the presenter's authorship is removed"
    );

    // Cleanup
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
async fn test_publication_filter_by_conference() {
    let server = setup().await;

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let response = server
        .get(&format!("/publications?conference_id={}", conference_id))
        .await;
    response.assert_status_ok();
}

// ============================================================================
// Committee Role API Tests
// ============================================================================

#[tokio::test]
async fn test_list_committee_roles() {
    let server = setup().await;

    let response = server.get("/committees").await;
    response.assert_status_ok();

    let roles: Vec<serde_json::Value> = response.json();
    assert!(roles.is_empty() || !roles.is_empty());
}

#[tokio::test]
#[serial]
async fn test_committee_role_crud() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // First, create an author
    let author_body = json!({
        "full_name": format!("Committee Member {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create author: {} - {}", response.status_code(), body);
    }
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create a committee role
    let create_body = json!({
        "conference_id": conference_id,
        "author_id": author_id,
        "committee": "PC",
        "position": "member",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/committees").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create committee role: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let role_id = created["id"].as_str().expect("Created role should have an id");
    assert_eq!(created["committee"], "PC");
    assert_eq!(created["position"], "member");

    // Read the role
    let response = server.get(&format!("/committees/{}", role_id)).await;
    response.assert_status_ok();

    // Update the role
    let update_body = json!({
        "position": "chair",
        "role_title": "PC Chair",
        "modifier": "test_user"
    });

    let response = server
        .put(&format!("/committees/{}", role_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["position"], "chair");
    assert_eq!(updated["role_title"], "PC Chair");

    // Delete the role
    let response = server.delete(&format!("/committees/{}", role_id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    // Cleanup author
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
async fn test_committee_filter_by_conference() {
    let server = setup().await;

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let response = server
        .get(&format!("/committees?conference_id={}", conference_id))
        .await;
    response.assert_status_ok();
}

#[tokio::test]
#[serial]
async fn test_committee_filter_by_author() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create an author
    let author_body = json!({
        "full_name": format!("Filter Test Author {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    let response = server
        .get(&format!("/committees?author_id={}", author_id))
        .await;
    response.assert_status_ok();

    // Cleanup
    server.delete(&format!("/authors/{}", author_id)).await;
}

// ============================================================================
// Edge Cases and Error Handling
// ============================================================================

#[tokio::test]
async fn test_get_nonexistent_author() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.get(&format!("/authors/{}", fake_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
async fn test_get_nonexistent_publication() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.get(&format!("/publications/{}", fake_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
async fn test_get_nonexistent_committee_role() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.get(&format!("/committees/{}", fake_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
async fn test_delete_nonexistent_conference() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.delete(&format!("/conferences/{}", fake_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
async fn test_delete_nonexistent_author() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.delete(&format!("/authors/{}", fake_id)).await;
    response.assert_status_not_found();
}

// ============================================================================
// Authorship API Tests
// ============================================================================

#[tokio::test]
async fn test_list_authorships() {
    let server = setup().await;

    let response = server.get("/authorships").await;
    response.assert_status_ok();

    let authorships: Vec<serde_json::Value> = response.json();
    // May be empty, that's ok
    assert!(authorships.is_empty() || !authorships.is_empty());
}

#[tokio::test]
async fn test_get_nonexistent_authorship() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.get(&format!("/authorships/{}", fake_id)).await;
    response.assert_status_not_found();
}

#[tokio::test]
#[serial]
async fn test_authorship_crud() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // First, create an author
    let author_body = json!({
        "full_name": format!("Authorship Test Author {}", unique_suffix),
        "family_name": "Author",
        "given_name": "Authorship Test",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create author: {} - {}", response.status_code(), body);
    }
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get a conference ID and create a publication
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("authorship-test-{}", unique_suffix),
        "title": "Test Publication for Authorship",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create publication: {} - {}", response.status_code(), body);
    }
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Create an authorship (link author to publication)
    let create_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": format!("A. T. Author {}", unique_suffix),
        "affiliation": "Test University",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/authorships").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create authorship: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let authorship_id = created["id"].as_str().expect("Created authorship should have an id");
    assert_eq!(created["author_position"], 1);
    assert_eq!(created["affiliation"], "Test University");

    // Read the authorship
    let response = server.get(&format!("/authorships/{}", authorship_id)).await;
    response.assert_status_ok();

    // Update the authorship
    let update_body = json!({
        "author_position": 2,
        "affiliation": "Updated University",
        "modifier": "test_user"
    });

    let response = server
        .put(&format!("/authorships/{}", authorship_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["author_position"], 2);
    assert_eq!(updated["affiliation"], "Updated University");

    // Delete the authorship
    let response = server.delete(&format!("/authorships/{}", authorship_id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    // Verify it's deleted
    let response = server.get(&format!("/authorships/{}", authorship_id)).await;
    response.assert_status_not_found();

    // Cleanup: delete publication and author
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_authorship_filter_by_publication() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create author
    let author_body = json!({
        "full_name": format!("Filter Pub Author {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get conference and create publication
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("filter-pub-test-{}", unique_suffix),
        "title": "Filter Test Publication",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Create authorship
    let authorship_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": "Filter Author",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship_body).await;
    let authorship: serde_json::Value = response.json();
    let authorship_id = authorship["id"].as_str().unwrap();

    // Filter by publication_id
    let response = server
        .get(&format!("/authorships?publication_id={}", publication_id))
        .await;
    response.assert_status_ok();
    let authorships: Vec<serde_json::Value> = response.json();
    assert!(!authorships.is_empty(), "Should find authorship by publication");

    // Cleanup
    server.delete(&format!("/authorships/{}", authorship_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_authorship_filter_by_author() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create author
    let author_body = json!({
        "full_name": format!("Filter Auth Author {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get conference and create publication
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("filter-auth-test-{}", unique_suffix),
        "title": "Filter Auth Test Publication",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Create authorship
    let authorship_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": "Filter Auth Author",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship_body).await;
    let authorship: serde_json::Value = response.json();
    let authorship_id = authorship["id"].as_str().unwrap();

    // Filter by author_id
    let response = server
        .get(&format!("/authorships?author_id={}", author_id))
        .await;
    response.assert_status_ok();
    let authorships: Vec<serde_json::Value> = response.json();
    assert!(!authorships.is_empty(), "Should find authorship by author");

    // Cleanup
    server.delete(&format!("/authorships/{}", authorship_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
async fn test_delete_nonexistent_authorship() {
    let server = setup().await;

    let fake_id = Uuid::new_v4();
    let response = server.delete(&format!("/authorships/{}", fake_id)).await;
    response.assert_status_not_found();
}

// ============================================================================
// Metadata and Affiliation Tests
// ============================================================================

#[tokio::test]
#[serial]
async fn test_committee_role_with_affiliation_and_metadata() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create an author
    let author_body = json!({
        "full_name": format!("Metadata Test Author {}", unique_suffix),
        "family_name": "TestAuthor",
        "given_name": "Metadata",
        "affiliation": "MIT",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create a committee role with affiliation and metadata
    let create_body = json!({
        "conference_id": conference_id,
        "author_id": author_id,
        "committee": "PC",
        "position": "chair",
        "affiliation": "MIT CSAIL",
        "metadata": {
            "source_type": "archive",
            "source_description": "Verified from archived program committee page"
        },
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/committees").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create committee role with metadata: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let role_id = created["id"].as_str().expect("Created role should have an id");
    
    // Verify affiliation and metadata fields are present and correct
    assert_eq!(created["committee"], "PC");
    assert_eq!(created["position"], "chair");
    assert_eq!(created["affiliation"], "MIT CSAIL");
    assert!(created["metadata"].is_object(), "metadata should be an object");
    assert_eq!(created["metadata"]["source_type"], "archive");
    assert_eq!(created["metadata"]["source_description"], "Verified from archived program committee page");

    // Read the role back to verify persistence
    let response = server.get(&format!("/committees/{}", role_id)).await;
    response.assert_status_ok();
    let fetched: serde_json::Value = response.json();
    assert_eq!(fetched["affiliation"], "MIT CSAIL");
    assert_eq!(fetched["metadata"]["source_type"], "archive");

    // Update the affiliation and metadata
    let update_body = json!({
        "affiliation": "MIT Media Lab",
        "metadata": {
            "source_type": "manual",
            "source_description": "Updated affiliation from personal knowledge",
            "source_date": "2025-12-30"
        },
        "modifier": "test_update"
    });

    let response = server
        .put(&format!("/committees/{}", role_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["affiliation"], "MIT Media Lab");
    assert_eq!(updated["metadata"]["source_type"], "manual");
    assert_eq!(updated["metadata"]["source_description"], "Updated affiliation from personal knowledge");
    assert_eq!(updated["metadata"]["source_date"], "2025-12-30");

    // Cleanup
    server.delete(&format!("/committees/{}", role_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_committee_role_without_metadata_defaults_to_empty_object() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create an author
    let author_body = json!({
        "full_name": format!("Default Meta Author {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create a committee role without affiliation or metadata
    let create_body = json!({
        "conference_id": conference_id,
        "author_id": author_id,
        "committee": "SC",
        "position": "member",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/committees").json(&create_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let created: serde_json::Value = response.json();
    let role_id = created["id"].as_str().unwrap();
    
    // Verify affiliation is null and metadata is empty object
    assert!(created["affiliation"].is_null(), "affiliation should be null when not provided");
    assert!(created["metadata"].is_object(), "metadata should be an object");
    assert_eq!(created["metadata"].as_object().unwrap().len(), 0, "metadata should be empty object");

    // Cleanup
    server.delete(&format!("/committees/{}", role_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_authorship_with_metadata() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create an author
    let author_body = json!({
        "full_name": format!("Authorship Meta Author {}", unique_suffix),
        "family_name": "MetaAuthor",
        "given_name": "Authorship",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get a conference ID and create a publication
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("meta-test-{}", unique_suffix),
        "title": "Test Publication with Metadata",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Create an authorship with affiliation and metadata
    let create_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": "Alice Quantum",
        "affiliation": "MIT CSAIL",
        "metadata": {
            "source_type": "hotcrp",
            "source_url": "hotcrp-qip2024.json",
            "source_description": "Imported from HotCRP export"
        },
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/authorships").json(&create_body).await;
    if !response.status_code().is_success() {
        let body = response.text();
        panic!("Failed to create authorship with metadata: {} - {}", response.status_code(), body);
    }

    let created: serde_json::Value = response.json();
    let authorship_id = created["id"].as_str().expect("Created authorship should have an id");
    
    // Verify affiliation and metadata fields
    assert_eq!(created["author_position"], 1);
    assert_eq!(created["published_as_name"], "Alice Quantum");
    assert_eq!(created["affiliation"], "MIT CSAIL");
    assert!(created["metadata"].is_object(), "metadata should be an object");
    assert_eq!(created["metadata"]["source_type"], "hotcrp");
    assert_eq!(created["metadata"]["source_url"], "hotcrp-qip2024.json");
    assert_eq!(created["metadata"]["source_description"], "Imported from HotCRP export");

    // Read the authorship back to verify persistence
    let response = server.get(&format!("/authorships/{}", authorship_id)).await;
    response.assert_status_ok();
    let fetched: serde_json::Value = response.json();
    assert_eq!(fetched["affiliation"], "MIT CSAIL");
    assert_eq!(fetched["metadata"]["source_type"], "hotcrp");

    // Update the metadata
    let update_body = json!({
        "affiliation": "Caltech",
        "metadata": {
            "source_type": "proceedings",
            "source_description": "Updated from published proceedings"
        },
        "modifier": "test_user"
    });

    let response = server
        .put(&format!("/authorships/{}", authorship_id))
        .json(&update_body)
        .await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["affiliation"], "Caltech");
    assert_eq!(updated["metadata"]["source_type"], "proceedings");
    assert_eq!(updated["metadata"]["source_description"], "Updated from published proceedings");

    // Cleanup
    server.delete(&format!("/authorships/{}", authorship_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

#[tokio::test]
#[serial]
async fn test_authorship_metadata_empty_by_default() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create an author
    let author_body = json!({
        "full_name": format!("No Meta Author {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let author: serde_json::Value = response.json();
    let author_id = author["id"].as_str().unwrap();

    // Get a conference ID and create a publication
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("no-meta-{}", unique_suffix),
        "title": "Publication without metadata",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Create an authorship without metadata
    let create_body = json!({
        "publication_id": publication_id,
        "author_id": author_id,
        "author_position": 1,
        "published_as_name": "No Meta Author",
        "creator": "test_user",
        "modifier": "test_user"
    });

    let response = server.post("/authorships").json(&create_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let created: serde_json::Value = response.json();
    let authorship_id = created["id"].as_str().unwrap();

    // Verify metadata defaults to empty object
    assert!(created["metadata"].is_object(), "metadata should be an object");
    assert_eq!(created["metadata"].as_object().unwrap().len(), 0, "metadata should be empty object");

    // Cleanup
    server.delete(&format!("/authorships/{}", authorship_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author_id)).await;
}

// ============================================================================
// New Talk/Publication Features Tests
// ============================================================================

#[tokio::test]
#[serial]
async fn test_publication_with_presenter() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Create two authors
    let author1_body = json!({
        "full_name": format!("Author One {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author1_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let author1: serde_json::Value = response.json();
    let author1_id = author1["id"].as_str().unwrap();

    let author2_body = json!({
        "full_name": format!("Author Two {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authors").json(&author2_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let author2: serde_json::Value = response.json();
    let author2_id = author2["id"].as_str().unwrap();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create publication without presenter
    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("presenter-test-{}", unique_suffix),
        "title": "Publication with Presenter Test",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // A new publication has no presenters
    assert_eq!(publication["presenter_author_ids"], json!([]), "no presenters initially");
    assert_eq!(publication["presenter_names"], json!([]), "no non-author presenters initially");

    // Author one presents from the start; author two is added as a plain author
    let authorship1_body = json!({
        "publication_id": publication_id,
        "author_id": author1_id,
        "author_position": 1,
        "published_as_name": format!("Author One {}", unique_suffix),
        "is_presenter": true,
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship1_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let authorship1: serde_json::Value = response.json();
    let authorship1_id = authorship1["id"].as_str().unwrap();
    assert_eq!(authorship1["is_presenter"], true);

    let authorship2_body = json!({
        "publication_id": publication_id,
        "author_id": author2_id,
        "author_position": 2,
        "published_as_name": format!("Author Two {}", unique_suffix),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/authorships").json(&authorship2_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let authorship2: serde_json::Value = response.json();
    let authorship2_id = authorship2["id"].as_str().unwrap();
    assert_eq!(authorship2["is_presenter"], false, "is_presenter defaults to false");

    let response = server.get(&format!("/publications/{}", publication_id)).await;
    response.assert_status_ok();
    let one: serde_json::Value = response.json();
    assert_eq!(one["presenter_author_ids"], json!([author1_id]));

    // Make author two a presenter as well: a talk can have several presenters
    let response = server
        .put(&format!("/authorships/{}", authorship2_id))
        .json(&json!({"is_presenter": true, "modifier": "test_user"}))
        .await;
    response.assert_status_ok();
    let updated_authorship: serde_json::Value = response.json();
    assert_eq!(updated_authorship["is_presenter"], true);

    let response = server.get(&format!("/publications/{}", publication_id)).await;
    response.assert_status_ok();
    let both: serde_json::Value = response.json();
    assert_eq!(
        both["presenter_author_ids"],
        json!([author1_id, author2_id]),
        "both presenters, in author order"
    );

    // An update that omits is_presenter leaves the flag alone
    let response = server
        .put(&format!("/authorships/{}", authorship2_id))
        .json(&json!({"affiliation": "Somewhere", "modifier": "test_user"}))
        .await;
    response.assert_status_ok();
    let kept: serde_json::Value = response.json();
    assert_eq!(kept["is_presenter"], true);

    // Cleanup
    server.delete(&format!("/authorships/{}", authorship1_id)).await;
    server.delete(&format!("/authorships/{}", authorship2_id)).await;
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/authors/{}", author1_id)).await;
    server.delete(&format!("/authors/{}", author2_id)).await;
}

#[tokio::test]
#[serial]
async fn test_new_paper_types() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Test plenary paper type
    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("plenary-test-{}", unique_suffix),
        "title": "Plenary Talk Test",
        "paper_type": "plenary",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication: serde_json::Value = response.json();
    let plenary_id = publication["id"].as_str().unwrap();
    assert_eq!(publication["paper_type"].as_str().unwrap(), "plenary", "paper_type should be plenary");

    // Test plenary_short paper type
    let pub_body2 = json!({
        "conference_id": conference_id,
        "canonical_key": format!("plenary-short-test-{}", unique_suffix),
        "title": "Short Plenary Talk Test",
        "paper_type": "plenary_short",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body2).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication2: serde_json::Value = response.json();
    let plenary_short_id = publication2["id"].as_str().unwrap();
    assert_eq!(publication2["paper_type"].as_str().unwrap(), "plenary_short", "paper_type should be plenary_short");

    // Test plenary_long paper type
    let pub_body3 = json!({
        "conference_id": conference_id,
        "canonical_key": format!("plenary-long-test-{}", unique_suffix),
        "title": "Long Plenary Talk Test",
        "paper_type": "plenary_long",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body3).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication3: serde_json::Value = response.json();
    let plenary_long_id = publication3["id"].as_str().unwrap();
    assert_eq!(publication3["paper_type"].as_str().unwrap(), "plenary_long", "paper_type should be plenary_long");

    // Cleanup
    server.delete(&format!("/publications/{}", plenary_id)).await;
    server.delete(&format!("/publications/{}", plenary_short_id)).await;
    server.delete(&format!("/publications/{}", plenary_long_id)).await;
}

#[tokio::test]
#[serial]
async fn test_proceedings_track_flag() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create publication without is_proceedings_track (should default to false)
    let pub_body1 = json!({
        "conference_id": conference_id,
        "canonical_key": format!("workshop-track-{}", unique_suffix),
        "title": "Workshop Track Publication",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body1).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication1: serde_json::Value = response.json();
    let workshop_id = publication1["id"].as_str().unwrap();
    assert_eq!(publication1["is_proceedings_track"].as_bool().unwrap(), false, "is_proceedings_track should default to false");

    // Create publication with is_proceedings_track set to true
    let pub_body2 = json!({
        "conference_id": conference_id,
        "canonical_key": format!("proceedings-track-{}", unique_suffix),
        "title": "Proceedings Track Publication",
        "is_proceedings_track": true,
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body2).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication2: serde_json::Value = response.json();
    let proceedings_id = publication2["id"].as_str().unwrap();
    assert_eq!(publication2["is_proceedings_track"].as_bool().unwrap(), true, "is_proceedings_track should be true");

    // Update workshop track publication to proceedings track
    let update_body = json!({
        "is_proceedings_track": true,
        "modifier": "test_user"
    });
    let response = server.put(&format!("/publications/{}", workshop_id)).json(&update_body).await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["is_proceedings_track"].as_bool().unwrap(), true, "is_proceedings_track should be updated to true");

    // Cleanup
    server.delete(&format!("/publications/{}", workshop_id)).await;
    server.delete(&format!("/publications/{}", proceedings_id)).await;
}

#[tokio::test]
#[serial]
async fn test_talk_scheduling() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Create publication with scheduling fields
    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("scheduling-test-{}", unique_suffix),
        "title": "Talk with Scheduling Info",
        "talk_date": "2024-03-15",
        "talk_time": "14:30:00",
        "duration_minutes": 25,
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap();

    // Verify scheduling fields are set correctly
    assert_eq!(publication["talk_date"].as_str().unwrap(), "2024-03-15", "talk_date should be set");
    assert_eq!(publication["talk_time"].as_str().unwrap(), "14:30:00", "talk_time should be set");
    assert_eq!(publication["duration_minutes"].as_i64().unwrap(), 25, "duration_minutes should be 25");

    // Create publication without scheduling fields (all should be null)
    let pub_body2 = json!({
        "conference_id": conference_id,
        "canonical_key": format!("no-scheduling-{}", unique_suffix),
        "title": "Talk without Scheduling Info",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body2).await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let publication2: serde_json::Value = response.json();
    let publication2_id = publication2["id"].as_str().unwrap();
    assert!(publication2["talk_date"].is_null(), "talk_date should be null");
    assert!(publication2["talk_time"].is_null(), "talk_time should be null");
    assert!(publication2["duration_minutes"].is_null(), "duration_minutes should be null");

    // Update publication to add scheduling info
    let update_body = json!({
        "talk_date": "2024-03-16",
        "talk_time": "10:00:00",
        "duration_minutes": 45,
        "modifier": "test_user"
    });
    let response = server.put(&format!("/publications/{}", publication2_id)).json(&update_body).await;
    response.assert_status_ok();
    let updated: serde_json::Value = response.json();
    assert_eq!(updated["talk_date"].as_str().unwrap(), "2024-03-16", "talk_date should be updated");
    assert_eq!(updated["talk_time"].as_str().unwrap(), "10:00:00", "talk_time should be updated");
    assert_eq!(updated["duration_minutes"].as_i64().unwrap(), 45, "duration_minutes should be updated");

    // Cleanup
    server.delete(&format!("/publications/{}", publication_id)).await;
    server.delete(&format!("/publications/{}", publication2_id)).await;
}

#[tokio::test]
#[serial]
async fn test_short_paper_type_rejected() {
    let server = setup().await;
    let unique_suffix = Uuid::new_v4().simple().to_string();

    // Get a conference ID
    let response = server.get("/conferences").await;
    let conferences: Vec<serde_json::Value> = response.json();
    let conference_id = conferences[0]["id"].as_str().unwrap();

    // Try to create publication with 'short' paper type - should fail
    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("short-test-{}", unique_suffix),
        "title": "Short Paper Type Test",
        "paper_type": "short",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let response = server.post("/publications").json(&pub_body).await;
    // Should fail because 'short' is not a valid enum value anymore
    response.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_delete_conference_with_publications_conflicts() {
    let server = setup().await;

    // Create a conference and a publication that references it.
    let conf_body = json!({
        "venue": "QIP",
        "year": unique_test_year(),
        "creator": "test_user",
        "modifier": "test_user"
    });
    let conf: serde_json::Value = server.post("/conferences").json(&conf_body).await.json();
    let conference_id = conf["id"].as_str().unwrap();

    let pub_body = json!({
        "conference_id": conference_id,
        "canonical_key": format!("del-conflict-{}", Uuid::new_v4()),
        "title": "Blocks the parent delete",
        "creator": "test_user",
        "modifier": "test_user"
    });
    let pub_resp = server.post("/publications").json(&pub_body).await;
    pub_resp.assert_status(axum::http::StatusCode::CREATED);
    let pub_id = pub_resp.json::<serde_json::Value>()["id"].as_str().unwrap().to_string();

    // Deleting the still-referenced conference is a 409, not a 500.
    let response = server.delete(&format!("/conferences/{}", conference_id)).await;
    response.assert_status(axum::http::StatusCode::CONFLICT);

    // Remove the child, then the conference deletes cleanly.
    server
        .delete(&format!("/publications/{}", pub_id))
        .await
        .assert_status(axum::http::StatusCode::NO_CONTENT);
    server
        .delete(&format!("/conferences/{}", conference_id))
        .await
        .assert_status(axum::http::StatusCode::NO_CONTENT);
}

// ============================================================================
// Bulk export + discovery files
// ============================================================================

#[tokio::test]
async fn test_conference_export_json_and_csv() {
    let server = setup().await;
    // Slugs only parse for years 1990–2100, and a far-future year would sort
    // first in /conferences (other tests use conferences[0]). TQC 1991 is free.
    let year = 1991;
    let suffix = Uuid::new_v4().simple().to_string();

    let response = server
        .post("/conferences")
        .json(&json!({"venue": "TQC", "year": year, "city": "Testville", "creator": "test_user", "modifier": "test_user"}))
        .await;
    response.assert_status(axum::http::StatusCode::CREATED);
    let conference: serde_json::Value = response.json();
    let conference_id = conference["id"].as_str().unwrap().to_string();

    let mut author_ids = Vec::new();
    for name in ["Alice Exportfirst", "Bob Exportsecond"] {
        let response = server
            .post("/authors")
            .json(&json!({"full_name": format!("{name} {suffix}"), "creator": "test_user", "modifier": "test_user"}))
            .await;
        let author: serde_json::Value = response.json();
        author_ids.push(author["id"].as_str().unwrap().to_string());
    }

    let response = server
        .post("/publications")
        .json(&json!({
            "conference_id": conference_id,
            "canonical_key": format!("export-test-{suffix}"),
            "title": "Export, with a comma and \"quotes\"",
            "paper_type": "regular",
            "arxiv_ids": ["2401.00001"],
            "creator": "test_user",
            "modifier": "test_user"
        }))
        .await;
    let publication: serde_json::Value = response.json();
    let publication_id = publication["id"].as_str().unwrap().to_string();

    let names = [format!("Alice Exportfirst {suffix}"), format!("Bob Exportsecond {suffix}")];
    for (i, author_id) in author_ids.iter().enumerate() {
        let response = server
            .post("/authorships")
            .json(&json!({
                "publication_id": publication_id,
                "author_id": author_id,
                "author_position": i + 1,
                "published_as_name": names[i],
                "affiliation": if i == 1 { "Test University" } else { "" },
                // Both authors presented (a talk can have several presenters).
                "is_presenter": true,
                "creator": "test_user",
                "modifier": "test_user"
            }))
            .await;
        response.assert_status(axum::http::StatusCode::CREATED);
    }
    let response = server
        .post("/committees")
        .json(&json!({
            "conference_id": conference_id,
            "author_id": author_ids[0],
            "committee": "PC",
            "position": "chair",
            "creator": "test_user",
            "modifier": "test_user"
        }))
        .await;
    let role: serde_json::Value = response.json();
    let role_id = role["id"].as_str().unwrap().to_string();

    // JSON export: both slug forms resolve; authors are inline and ordered.
    let slug = format!("tqc-{year}");
    for path in [slug.clone(), format!("TQC{year}"), format!("{slug}.json")] {
        server.get(&format!("/export/conferences/{path}")).await.assert_status_ok();
    }
    let response = server.get(&format!("/export/conferences/{slug}")).await;
    let export: serde_json::Value = response.json();
    assert_eq!(export["dataset"]["license"], "CC0-1.0");
    assert_eq!(export["conference"]["slug"], slug);
    assert_eq!(export["conference"]["name"], format!("TQC {year}"));
    let pubs = export["publications"].as_array().unwrap();
    assert_eq!(pubs.len(), 1);
    let authors = pubs[0]["authors"].as_array().unwrap();
    assert_eq!(authors.len(), 2);
    assert!(authors[0]["name"].as_str().unwrap().starts_with("Alice Exportfirst"));
    assert_eq!(authors[0]["is_presenter"], true);
    assert_eq!(authors[1]["is_presenter"], true);
    assert_eq!(authors[1]["affiliation"], "Test University");
    assert!(authors[0]["affiliation"].is_null(), "empty affiliation is exported as null");
    assert_eq!(
        pubs[0]["presenters"],
        json!([format!("Alice Exportfirst {suffix}"), format!("Bob Exportsecond {suffix}")])
    );
    assert_eq!(export["committees"][0]["committee"], "program");
    assert_eq!(export["committees"][0]["position"], "chair");

    // talks.csv: canonical header, RFC 4180 quoting, `;`-joined lists.
    let response = server.get(&format!("/export/conferences/{slug}/talks.csv")).await;
    response.assert_status_ok();
    let csv = response.text();
    let mut lines = csv.lines();
    assert_eq!(lines.next().unwrap(), quantumdb::handlers::TALKS_CSV_HEADER.join(","));
    let row = lines.next().unwrap();
    assert!(row.contains("\"Export, with a comma and \"\"quotes\"\"\""), "row: {row}");
    // speakers column, then authors column: both list Alice and Bob.
    let both = format!("Alice Exportfirst {suffix};Bob Exportsecond {suffix}");
    assert!(row.contains(&format!(",{both},{both},")), "row: {row}");
    assert!(row.contains(";Test University"), "affiliations keep author order: {row}");
    assert!(row.contains("2401.00001"));

    // posters.csv is just the header for this conference.
    let response = server.get(&format!("/export/conferences/{slug}/posters.csv")).await;
    assert_eq!(response.text().lines().count(), 1);

    let response = server.get(&format!("/export/conferences/{slug}/committees.csv")).await;
    let csv = response.text();
    assert!(csv.starts_with("venue,year,committee_type,position,full_name,affiliation,role_title,author_slug\n"));
    assert!(csv.contains(&format!("TQC,{year},program,chair,Alice Exportfirst {suffix}")));

    // Index and sitemap list the new conference.
    let index: serde_json::Value = server.get("/export/all.json").await.json();
    assert!(index["conferences"].as_array().unwrap().iter().any(|c| c["slug"] == slug));
    let sitemap = server.get("/sitemap.xml").await.text();
    assert!(sitemap.contains(&format!("/conferences/{slug}</loc>")));

    // Cleanup
    server.delete(&format!("/committees/{role_id}")).await;
    server.delete(&format!("/publications/{publication_id}")).await;
    for id in &author_ids {
        server.delete(&format!("/authors/{id}")).await;
    }
    server.delete(&format!("/conferences/{conference_id}")).await;
}

#[tokio::test]
async fn test_export_unknown_conference_is_404() {
    let server = setup().await;
    for path in ["/export/conferences/qip-1", "/export/conferences/nonsense", "/export/conferences/qip-1/talks.csv"] {
        let response = server.get(path).await;
        assert_eq!(response.status_code().as_u16(), 404, "{path}");
    }
}

#[tokio::test]
async fn test_discovery_files() {
    let server = setup().await;

    let response = server.get("/robots.txt").await;
    response.assert_status_ok();
    let robots = response.text();
    assert!(robots.contains("User-agent: *") && robots.contains("Disallow: /admin/"));
    assert!(robots.contains("Sitemap: ") && robots.contains("/sitemap.xml"));

    let response = server.get("/llms.txt").await;
    response.assert_status_ok();
    assert!(response.header("content-type").to_str().unwrap().starts_with("text/markdown"));
    let llms = response.text();
    assert!(llms.starts_with("# QuantumDB"));
    assert!(llms.contains("/api/v1/export/conferences/") && llms.contains("CC0"));

    let response = server.get("/sitemap.xml").await;
    response.assert_status_ok();
    assert!(response.header("content-type").to_str().unwrap().starts_with("application/xml"));
    let sitemap = response.text();
    assert!(sitemap.contains("<urlset"));
    assert!(sitemap.contains("/authors?letter=a</loc>"), "sitemap lists the A–Z author index");
    assert!(!sitemap.contains("<lastmod>"), "lastmod is the rebuild date, so it is left out");

    let response = server.get("/google0bfcb07478a021f4.html").await;
    response.assert_status_ok();
    assert_eq!(response.text(), "google-site-verification: google0bfcb07478a021f4.html");

    let authors: serde_json::Value = server.get("/export/authors.json").await.json();
    assert!(!authors["authors"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn test_unknown_paths_are_404_not_401() {
    let server = setup().await;

    // Unknown paths used to fall through to the auth layer and answer 401.
    let response = server.get("/no-such-page").await;
    assert_eq!(response.status_code().as_u16(), 404);
    let response = server.post("/no-such-page").await;
    assert_eq!(response.status_code().as_u16(), 404);

    // Protected routes still require a token.
    let response = server.get("/admin/refresh-stats").await;
    assert_eq!(response.status_code().as_u16(), 401);

    // Trailing slash → permanent redirect to the canonical, slash-less URL.
    let response = server.get("/web/authors/some-slug/").await;
    assert_eq!(response.status_code().as_u16(), 308);
    assert_eq!(response.header("location"), "/web/authors/some-slug");
    let response = server.get("/web/authors/?letter=b").await;
    assert_eq!(response.status_code().as_u16(), 308);
    assert_eq!(response.header("location"), "/web/authors?letter=b");
}

#[tokio::test]
async fn test_author_pages_are_indexable() {
    let server = setup().await;
    let unique = uuid::Uuid::new_v4().simple().to_string();
    // Slugs start with the family name; a "zq" prefix keeps it in a small letter bucket.
    let family = format!("Zqindex{}", &unique[..8]);
    let response = server
        .post("/authors")
        .json(&serde_json::json!({
            "full_name": format!("Ada {family}"),
            "family_name": family,
            "given_name": "Ada",
            "creator": "test",
            "modifier": "test"
        }))
        .await;
    assert!(response.status_code().is_success(), "{}", response.text());
    let created: serde_json::Value = response.json();
    let id = created["id"].as_str().unwrap().to_string();
    // The slug is assigned by a DB trigger and not part of the API model.
    let pool = common::create_test_pool().await;
    let slug: String = sqlx::query_scalar("SELECT slug FROM authors WHERE id = $1::uuid")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .unwrap();

    // Detail page: own canonical URL and description, no lowercased name parts in JSON-LD.
    let response = server.get(&format!("/web/authors/{slug}")).await;
    response.assert_status_ok();
    let html = response.text();
    assert!(html.contains(&format!("<link rel=\"canonical\" href=\"{}/authors/{slug}\">", quantumdb::utils::public_base_url())), "canonical");
    assert!(html.contains(&format!("<meta name=\"description\" content=\"Ada {family} on QuantumDB.")), "description");
    assert!(!html.contains("givenName") && !html.contains("familyName"));

    // A–Z index: the letter bar on /authors, and plain links on the letter page.
    let html = server.get("/web/authors").await.text();
    assert!(html.contains("href=\"/authors?letter=z\""));
    let html = server.get("/web/authors?letter=z").await.text();
    assert!(html.contains(&format!("href=\"/authors/{slug}\"")), "author listed under Z");
    assert!(html.contains(&format!("href=\"{}/authors?letter=z\"", quantumdb::utils::public_base_url())), "letter page is self-canonical");

    // Anything but a single a–z letter is ignored.
    let html = server.get("/web/authors?letter=zq").await.text();
    assert!(!html.contains(&format!("href=\"/authors/{slug}\"")));
    assert!(html.contains(&format!("href=\"{}/authors\">", quantumdb::utils::public_base_url())));

    server.delete(&format!("/authors/{id}")).await;
}
