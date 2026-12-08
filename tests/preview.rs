use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

async fn submit(body: &str) -> (StatusCode, String) {
    submit_with_type(body, Some("application/x-www-form-urlencoded")).await
}

async fn submit_with_type(body: &str, content_type: Option<&str>) -> (StatusCode, String) {
    let mut request = Request::post("/gaps/preview").header("hx-request", "true");
    if let Some(content_type) = content_type {
        request = request.header("content-type", content_type);
    }
    let request = request.body(Body::from(body.to_owned())).unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 256_000).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn submit_native(body: &str) -> (StatusCode, String) {
    let request = Request::post("/gaps/preview")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 256_000).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn preview_section<'a>(html: &'a str, kind: &str) -> &'a str {
    let marker = format!("data-preview-list=\"{kind}\"");
    let after = html.split(&marker).nth(1).unwrap();
    let end = if kind == "known" {
        "data-preview-list=\"required\""
    } else {
        "<template"
    };
    after.split(end).next().unwrap()
}

#[tokio::test]
async fn root_redirects_to_the_profile_directory() {
    let request = Request::get("/").body(Body::empty()).unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(response.headers()["location"], "/profiles");
}

#[tokio::test]
async fn preview_page_connects_the_goal_form_to_the_fragment() {
    let request = Request::get("/preview").body(Body::empty()).unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    let bytes = to_bytes(response.into_body(), 256_000).await.unwrap();
    let page = std::str::from_utf8(&bytes).unwrap();
    for expected in [
        "Explore your skill gaps",
        "Compare what you know",
        "href=\"/preview\" aria-current=\"page\"",
        "htmx.min.js",
        "hx-post=\"/gaps/preview\"",
        "hx-target=\"#preview\"",
        "id=\"preview\"",
        "id=\"preview-form\"",
        "id=\"preview-error\" role=\"alert\"",
        "name=\"editable\" value=\"1\"",
        "data-preview-list=\"known\"",
        "data-preview-list=\"required\"",
        "What you already know",
        "What you want to learn",
        "Changes not analyzed yet",
        "Your skill gap analysis",
        "Analyze skill gaps to see your results.",
        "Ready to start learning?",
        "Remove",
        "Add current skill",
        "Add target skill",
        "id=\"analyze-gaps\"",
        "id=\"preview-status\"",
        "value=\"75\"",
        "value=\"430\"",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
}

#[tokio::test]
async fn editable_preview_compares_levels_and_preserves_draft_natively() {
    let body = "editable=1&k=75&kl=Beginner&r=75&rl=Intermediate&r=430&rl=Beginner&k=&kl=Beginner&r=&rl=Beginner";
    let (status, fragment) = submit(body).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!fragment.contains("<!doctype html>"));
    for expected in [
        "id=\"analyze-gaps\"",
        "Your skill gap analysis",
        "<span class=\"gap-summary-value\">0</span><span class=\"gap-summary-label\">Target met</span>",
        "<span class=\"gap-summary-value\">1</span><span class=\"gap-summary-label\">Below target</span>",
        "<span class=\"gap-summary-value\">1</span><span class=\"gap-summary-label\">Not assessed</span>",
        "<tr><th scope=\"row\">Python</th><td>Beginner</td><td>Intermediate</td><td><span class=\"badge Insufficient\">Below target</span></td></tr>",
        "<tr><th scope=\"row\">FastAPI</th><td>Not assessed</td><td>Beginner</td><td><span class=\"badge Missing\">Not assessed</span></td></tr>",
    ] {
        assert!(fragment.contains(expected), "missing {expected}");
    }

    let request = Request::post("/gaps/preview")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), 256_000).await.unwrap();
    let page = std::str::from_utf8(&bytes).unwrap();
    for expected in [
        "<!doctype html>",
        "Compare what you know",
        "Ready to start learning?",
        "Create learner workspace",
        "name=\"editable\" value=\"1\"",
        "<option value=\"75\" selected>Python</option>",
        "<option selected>Intermediate</option>",
        "<option value=\"430\" selected>FastAPI</option>",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
}

#[tokio::test]
async fn editable_preview_rejects_duplicates_unknown_skills_and_bad_levels() {
    for body in [
        "editable=1&k=999&kl=Beginner",
        "editable=1&k=75&kl=Beginner&k=75&kl=Advanced",
        "editable=1&k=75&kl=Guru",
        "editable=1&k=75",
        "editable=1&k=75&kl=Beginner&kl=Advanced",
        "editable=1&known=75",
        "editable=1&action=bogus",
        "editable=1&action=remove-known:9&k=75&kl=Beginner",
        "editable=1&action=remove-known:x&k=75&kl=Beginner",
    ] {
        let (status, message) = submit(body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(
            message, "Choose a valid, unique skill and level for each row.",
            "{body}"
        );
    }
}

#[tokio::test]
async fn preview_add_and_remove_actions_preserve_the_draft_and_mark_it_stale() {
    let (status, fragment) =
        submit("editable=1&action=add-known&k=75&kl=Beginner&r=75&rl=Intermediate").await;
    assert_eq!(status, StatusCode::OK);
    assert!(fragment.contains("Your skills have changed. Analyze again to update the results."));
    assert!(!fragment.contains("<table>"));
    assert_eq!(
        preview_section(&fragment, "known")
            .matches("class=\"preview-row\"")
            .count(),
        2
    );
    assert!(fragment.contains("<option value=\"75\" selected>Python</option>"));

    let (status, fragment) =
        submit("editable=1&action=add-target&k=75&kl=Beginner&r=75&rl=Intermediate").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        preview_section(&fragment, "required")
            .matches("class=\"preview-row\"")
            .count(),
        2
    );

    let (status, fragment) = submit(
        "editable=1&action=remove-known:0&k=75&kl=Beginner&k=430&kl=Beginner&r=75&rl=Intermediate",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        preview_section(&fragment, "known")
            .matches("class=\"preview-row\"")
            .count(),
        1
    );

    let (status, fragment) = submit(
        "editable=1&action=remove-known:1&k=75&kl=Beginner&k=&kl=Beginner&r=75&rl=Intermediate",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        preview_section(&fragment, "known")
            .matches("class=\"preview-row\"")
            .count(),
        1
    );
    assert!(fragment.contains("<option value=\"75\" selected>Python</option>"));
}

#[tokio::test]
async fn preview_add_and_remove_actions_work_in_native_navigation() {
    let (status, page) =
        submit_native("editable=1&action=add-known&k=75&kl=Beginner&r=75&rl=Intermediate").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.starts_with("<!doctype html>"));
    assert!(page.contains("Your skills have changed. Analyze again to update the results."));
    assert_eq!(
        preview_section(&page, "known")
            .matches("class=\"preview-row\"")
            .count(),
        2
    );
}

#[tokio::test]
async fn preview_matches_browser_checkbox_submissions() {
    for (form, expected) in [
        ("", vec!["Python", "FastAPI"]),
        ("known=75&known=75", vec!["FastAPI"]),
        ("known=430", vec!["Python"]),
        ("known=75&known=430", vec![]),
    ] {
        let (status, fragment) = submit(form).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!fragment.contains("<html"));
        let skills: Vec<_> = fragment
            .lines()
            .filter_map(|line| line.trim().strip_prefix("<li>")?.strip_suffix("</li>"))
            .collect();
        assert_eq!(skills, expected);
        assert_eq!(
            fragment.contains("You’re ready for this goal."),
            expected.is_empty()
        );
    }
}

#[tokio::test]
async fn invalid_submissions_receive_client_errors() {
    for form in [
        "known=75&known=xyz",
        "known=99999",
        "known=92",
        "known=4294967296",
        "known=",
        "other=75",
    ] {
        let (status, message) = submit(form).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(message, "Select skills from the displayed goal.");
    }
    assert_eq!(
        submit(&"x".repeat(16385)).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
}

#[tokio::test]
async fn preview_requires_a_form_content_type() {
    for content_type in [None, Some("application/json")] {
        assert_eq!(
            submit_with_type("known=75", content_type).await.0,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
    }
}

#[tokio::test]
async fn percent_encoded_valid_id_is_resolved() {
    let (status, body) = submit("known=%37%35").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<li>FastAPI</li>"));
    assert!(!body.contains("<li>Python</li>"));
}

#[tokio::test]
async fn percent_encoded_invalid_id_is_rejected() {
    for form in ["known=%39%32", "known=%78"] {
        let (status, message) = submit(form).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(message, "Select skills from the displayed goal.");
    }
}

#[tokio::test]
async fn native_preview_returns_branded_results_and_navigation() {
    let request = Request::post("/gaps/preview")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("known=75"))
        .unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), 16384).await.unwrap();
    let page = std::str::from_utf8(&bytes).unwrap();
    for expected in [
        "<!doctype html>",
        "Your skill gaps · SkillVector",
        "<li>FastAPI</li>",
        "Back to quick preview",
    ] {
        assert!(page.contains(expected), "{expected}");
    }
    assert!(!page.contains("<li>Python</li>"));
}
