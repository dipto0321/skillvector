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
    let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn home_connects_the_goal_form_to_the_fragment() {
    let request = Request::get("/").body(Body::empty()).unwrap();
    let response = skillpath::router().unwrap().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
    let page = std::str::from_utf8(&bytes).unwrap();
    for expected in [
        "Build a FastAPI service",
        "htmx.min.js",
        "hx-post=\"/gaps/preview\"",
        "hx-target=\"#preview\"",
        "id=\"preview\"",
        "id=\"preview-form\"",
        "id=\"preview-error\" role=\"alert\"",
        "adaptive learning path",
        "personalized AI coaching",
        "value=\"75\"",
        "value=\"430\"",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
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
            fragment.contains("No gaps for this goal."),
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
        submit(&"x".repeat(4097)).await.0,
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
        "Preview results · SkillVector",
        "<li>FastAPI</li>",
        "Return to quick gap preview",
    ] {
        assert!(page.contains(expected), "{expected}");
    }
    assert!(!page.contains("<li>Python</li>"));
}
