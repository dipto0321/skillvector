use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

async fn submit(body: &str) -> (StatusCode, String) {
    let request = Request::post("/gaps/preview")
        .header("content-type", "application/x-www-form-urlencoded")
        .header("hx-request", "true")
        .body(Body::from(body.to_owned()))
        .unwrap();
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
        "known=",
        "other=75",
    ] {
        assert_eq!(submit(form).await.0, StatusCode::BAD_REQUEST);
    }
    assert_eq!(
        submit(&"x".repeat(4097)).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
}
