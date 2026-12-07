use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

async fn request(
    app: &Router,
    path: &str,
    form: Option<&str>,
) -> (StatusCode, String, String, Option<String>) {
    let mut req = Request::builder().uri(path);
    if form.is_some() {
        req = req
            .method("POST")
            .header("content-type", "application/x-www-form-urlencoded");
    }
    let response = app
        .clone()
        .oneshot(
            req.body(Body::from(form.unwrap_or_default().to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let message = response
        .headers()
        .get("x-workspace-message")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
    (
        status,
        String::from_utf8(bytes.to_vec()).unwrap(),
        location,
        message,
    )
}
const PROFILE: &str =
    "name=Sample&years=5&summary=API+work&goal_title=Build+an+API&goal_type=project";

#[tokio::test]
async fn saved_workspace_discovers_real_ancestors_and_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.db");
    let pool = skillpath::storage::open(&path).await.unwrap();
    let app = skillpath::workspace_routes(pool.clone());
    let (status, _, location, _) = request(&app, "/profiles", Some(PROFILE)).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location, "/profiles/1?saved=true");
    let work = "/profiles/1";
    let edit = "/profiles/1/skills";
    let get = |url| request(&app, url, None);
    assert!(
        get("/profiles/1?target=430")
            .await
            .1
            .contains("Python is an ancestor of FastAPI")
    );
    assert!(
        get("/profiles/1?q=FastAPI")
            .await
            .1
            .split("id=\"options\"")
            .nth(1)
            .unwrap()
            .split("</select>")
            .next()
            .unwrap()
            .contains("FastAPI")
    );
    for (form, expected) in [
        (
            "skill=430&action=required&level=Beginner",
            "Python is an ancestor of FastAPI",
        ),
        ("skill=75&action=dismiss", "No new ancestors"),
        (
            "skill=75&action=required&level=Intermediate",
            "Python · Missing",
        ),
        (
            "skill=75&action=known&level=Beginner",
            "Python · Insufficient",
        ),
        (
            "skill=75&action=known&level=Intermediate",
            "Python · Satisfied",
        ),
        ("skill=75&action=remove-known", "Python · Missing"),
        ("skill=75&action=required&level=Expert", "target Expert"),
    ] {
        assert_eq!(
            request(&app, edit, Some(form)).await.0,
            StatusCode::SEE_OTHER
        );
        assert!(get(work).await.1.contains(expected), "{expected}");
    }
    assert_eq!(
        request(&app, edit, Some("skill=75&action=remove-required"))
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    assert!(!get(work).await.1.contains("Python · Missing"));
    assert_eq!(
        request(
            &app,
            "/profiles/1/custom",
            Some("name=Demo+DSL&action=required&level=Advanced")
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        request(
            &app,
            work,
            Some("name=Learner&years=7&summary=Service+design&goal_title=Backend&goal_type=role")
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    drop(app);
    pool.close().await;
    let pool = skillpath::storage::open(&path).await.unwrap();
    let app = skillpath::workspace_routes(pool);
    let page = request(&app, work, None).await.1;
    for expected in [
        "Learner",
        "Backend",
        "Service design",
        "value=\"7\"",
        "Demo DSL · Missing · target Advanced",
        "FastAPI · Missing",
    ] {
        assert!(page.contains(expected), "{expected}");
    }
}
#[tokio::test]
async fn bad_requests_and_failed_transactions_are_controlled() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("test.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool.clone());
    assert_eq!(
        request(&app, "/profiles", Some(PROFILE)).await.0,
        StatusCode::SEE_OTHER
    );
    for (url, form, status) in [
        ("/profiles", PROFILE.replace("years=5", "years=-1"), 400),
        ("/profiles/1", PROFILE.replace("project", "unknown"), 400),
        (
            "/profiles/1/skills",
            "skill=99&action=known&level=Expert".into(),
            400,
        ),
        (
            "/profiles/1/skills",
            "skill=75&action=known&level=Unknown".into(),
            422,
        ),
        (
            "/profiles/1/custom",
            "name=Python&action=known&level=Expert".into(),
            409,
        ),
        (
            "/profiles/1/custom",
            "name=+&action=known&level=Expert".into(),
            400,
        ),
        (
            "/profiles/999/custom",
            "name=RolledBack&action=required&level=Expert".into(),
            400,
        ),
    ] {
        let (actual, _, _, message) = request(&app, url, Some(&form)).await;
        assert_eq!(actual.as_u16(), status, "{url}");
        if url == "/profiles" {
            assert_eq!(
                message.as_deref(),
                Some("Check the name, experience (0-80 years), summary and goal fields.")
            );
        }
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM skills WHERE id<0")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    assert_eq!(
        request(&app, "/profiles/1?target=99999", None).await.0,
        StatusCode::BAD_REQUEST
    );
    let (status, _, _, message) = request(
        &app,
        "/profiles/1/skills",
        Some("skill=999&action=known&level=Expert"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        message.as_deref(),
        Some("Select an existing profile and skill.")
    );
    pool.close().await;
    let (status, body, _, message) = request(&app, "/profiles", None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, "Could not access the workspace. Please retry.");
    assert_eq!(
        message.as_deref(),
        Some("Could not access the workspace. Please retry.")
    );
}

#[tokio::test]
async fn membership_edits_are_unique_ordered_and_scoped_to_one_learner() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("scope.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool.clone());
    for _ in 0..2 {
        assert_eq!(
            request(&app, "/profiles", Some(PROFILE)).await.0,
            StatusCode::SEE_OTHER
        );
    }
    for form in [
        "skill=75&action=required&level=Intermediate",
        "skill=430&action=required&level=Expert",
        "skill=75&action=required&level=Advanced",
        "skill=75&action=known&level=Expert",
    ] {
        assert_eq!(
            request(&app, "/profiles/1/skills", Some(form)).await.0,
            StatusCode::SEE_OTHER
        );
    }
    let page = request(&app, "/profiles/1", None).await.1;
    let report = page.split_once("<h2>Gap analysis</h2>").unwrap().1;
    assert_eq!(report.matches("<li>").count(), 2);
    assert!(report.find("FastAPI · Missing").unwrap() < report.find("Python · Satisfied").unwrap());
    assert!(
        request(&app, "/profiles/2", None)
            .await
            .1
            .contains("Confirm a requirement to calculate gaps.")
    );
    let custom = "name=Example+tool&action=known&level=Beginner";
    assert_eq!(
        request(&app, "/profiles/1/custom", Some(custom)).await.0,
        StatusCode::SEE_OTHER
    );
    let id: i64 = sqlx::query_scalar("SELECT id FROM skills WHERE name='Example tool'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(id < 0);
    assert_eq!(
        request(
            &app,
            "/profiles/1/skills",
            Some(&format!("skill={id}&action=required&level=Advanced"))
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    assert!(
        request(&app, "/profiles/1", None)
            .await
            .1
            .contains("Example tool · Insufficient")
    );
}

#[tokio::test]
async fn study_credit_survives_replanning_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("progress.db");
    let pool = skillpath::storage::open(&file).await.unwrap();
    let app = skillpath::workspace_routes(pool.clone());
    for _ in 0..2 {
        assert_eq!(request(&app, "/profiles", Some(PROFILE)).await.0, 303);
    }
    let edit = "/profiles/1/skills";
    let complete = "/profiles/1/complete";
    let python = "skill=75&level=Intermediate";
    let fastapi = "skill=430&level=Beginner";
    for (url, form, status) in [
        (edit, "skill=430&action=required&level=Beginner", 303),
        (edit, "skill=75&action=required&level=Intermediate", 303),
        (complete, fastapi, 409),
        (complete, "skill=75&level=Beginner", 409),
    ] {
        assert_eq!(request(&app, url, Some(form)).await.0, status);
    }
    let (blocked_status, _, _, blocked_message) = request(&app, complete, Some(fastapi)).await;
    assert_eq!(blocked_status, StatusCode::CONFLICT);
    assert_eq!(
        blocked_message.as_deref(),
        Some("This step is no longer actionable at that target. Refresh the path.")
    );
    assert!(
        request(&app, "/profiles/1", None)
            .await
            .1
            .contains("Prerequisite unmet: Python · Intermediate.")
    );
    let (a, b) = tokio::join!(
        request(&app, complete, Some(python)),
        request(&app, complete, Some(python))
    );
    assert_eq!((a.0.as_u16(), b.0.as_u16()), (303, 303));
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM study_completions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
    let page = request(&app, "/profiles/1", None).await.1;
    assert!(page.contains("Next study step: <strong>FastAPI"));
    assert!(page.contains("Python · Missing"));
    assert!(page.contains("Prerequisite satisfied: Python · Intermediate."));
    for (url, form, status) in [
        (edit, "skill=75&action=required&level=Advanced", 303),
        (complete, python, 409),
        (complete, fastapi, 409),
        (edit, "skill=75&action=remove-required", 303),
        (complete, python, 409),
    ] {
        assert_eq!(request(&app, url, Some(form)).await.0, status);
    }
    let page = request(&app, "/profiles/1", None).await.1;
    assert!(page.contains("0 of 1 current milestones"));
    assert!(page.contains("Retained study outside the current path: Python through Intermediate"));
    assert_eq!(request(&app, complete, Some(fastapi)).await.0, 303);
    drop(app);
    pool.close().await;
    let pool = skillpath::storage::open(&file).await.unwrap();
    let app = skillpath::workspace_routes(pool);
    for (profile, expected) in [(1, "2 of 2"), (2, "0 of 1")] {
        assert_eq!(
            request(
                &app,
                &format!("/profiles/{profile}/skills"),
                Some("skill=75&action=required&level=Beginner")
            )
            .await
            .0,
            303
        );
        assert!(
            request(&app, &format!("/profiles/{profile}"), None)
                .await
                .1
                .contains(&format!("{expected} current milestones"))
        );
    }
}

#[tokio::test]
async fn requirement_controls_keep_focus_ids_and_skill_names_across_updates() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("focus.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool);
    request(&app, "/profiles", Some(PROFILE)).await;
    for level in ["Beginner", "Advanced"] {
        let (status, _, location, _) = request(
            &app,
            "/profiles/1/skills",
            Some(&format!("skill=75&action=required&level={level}")),
        )
        .await;
        assert_eq!(status, 303);
        assert_eq!(location, "/profiles/1?saved=true&changed=75");
        let page = request(&app, &location, None).await.1;
        assert!(page.contains(&format!("Updated path for Python: target {level}")));
        for control in [
            r#"<select id="requirement-75-level" aria-label="Level for Python requirement""#,
            r#"<button id="requirement-75-update" aria-label="Update Python requirement""#,
            r#"<button aria-label="Remove Python requirement""#,
        ] {
            assert_eq!(page.matches(control).count(), 1);
        }
    }
}
