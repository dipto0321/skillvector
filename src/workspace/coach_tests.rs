use super::*;
use crate::coach::Failure;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use tokio::sync::{Mutex, Notify};
use tower::ServiceExt;

#[derive(Clone, Default)]
struct Recording {
    inputs: Arc<Mutex<Vec<serde_json::Value>>>,
    pause: bool,
    started: Arc<Notify>,
    release: Arc<Notify>,
    fail: bool,
    exercise: Option<String>,
}
impl Provider for Recording {
    async fn generate(&self, context: &Context) -> Result<Guidance, Failure> {
        self.inputs
            .lock()
            .await
            .push(serde_json::to_value(context).unwrap());
        self.started.notify_one();
        if self.pause {
            self.release.notified().await;
        }
        if self.fail {
            return Err(Failure::RateLimited);
        }
        Ok(Guidance {
            strategy: "<script>privateExample()</script>".into(),
            rationale: "Practice".into(),
            objectives: vec!["An objective".into()],
            exercises: vec![
                self.exercise
                    .clone()
                    .unwrap_or_else(|| "One exercise".into()),
            ],
            criteria: vec!["Two test cases".into()],
        })
    }
}
async fn fixture() -> (tempfile::TempDir, SqlitePool, i64) {
    let dir = tempfile::tempdir().unwrap();
    let pool = storage::open(&dir.path().join("coach.sqlite"))
        .await
        .unwrap();
    let id = storage::save(
        &pool,
        None,
        &Details {
            name: "Private Learner".into(),
            years: 4,
            summary: "Built SQL for private@example.org".into(),
            goal_title: "Ship a FastAPI service for SecretCompany".into(),
            goal_type: "project".into(),
        },
    )
    .await
    .unwrap();
    (dir, pool, id)
}
async fn snapshot(pool: &SqlitePool, id: i64) -> String {
    let (p, rows) = storage::workspace(pool, id).await.unwrap();
    coach::stamp(&p, &rows)
}
async fn post_coach(app: Router, id: i64, stamp: String) -> String {
    let res = app
        .oneshot(
            Request::post(format!("/profiles/{id}/coach"))
                .header("content-type", "application/x-www-form-urlencoded")
                .header("HX-Request", "true")
                .body(Body::from(format!("stamp={stamp}")))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body =
        String::from_utf8(to_bytes(res.into_body(), 200_000).await.unwrap().to_vec()).unwrap();
    assert!(body.starts_with("<div id=\"coach-content\">") && !body.contains("<html"));
    body
}
async fn post_coach_native(app: Router, id: i64, stamp: String) -> String {
    let res = app
        .oneshot(
            Request::post(format!("/profiles/{id}/coach"))
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(format!("stamp={stamp}")))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body =
        String::from_utf8(to_bytes(res.into_body(), 200_000).await.unwrap().to_vec()).unwrap();
    assert!(body.starts_with("<!doctype html>"));
    body
}
async fn get_page(app: Router, uri: &str) -> String {
    let res = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    String::from_utf8(to_bytes(res.into_body(), 200_000).await.unwrap().to_vec()).unwrap()
}
#[tokio::test]
async fn guidance_tracks_persisted_inputs_and_preserves_learner_state() {
    let (_dir, pool, id) = fixture().await;
    let provider = Recording::default();
    let app = routes_with_provider(pool.clone(), provider.clone());
    for skill in [75, 430] {
        storage::edit_skill(&pool, id, skill, "required", Level::Intermediate)
            .await
            .unwrap();
    }
    let stamp = snapshot(&pool, id).await;
    let result = post_coach(app.clone(), id, stamp.clone()).await;
    assert!(
        result.contains("AI-generated guidance from Groq")
            && result.contains("privateExample()")
            && !result.contains("<script>privateExample")
    );
    assert_eq!(snapshot(&pool, id).await, stamp);
    let failed = routes_with_provider(
        pool.clone(),
        Recording {
            fail: true,
            ..Recording::default()
        },
    );
    let fallback = post_coach(failed, id, stamp.clone()).await;
    assert!(
        fallback.contains("Local guidance (not AI-generated)")
            && fallback.contains("Retry AI guidance")
            && fallback.contains("Python")
    );
    assert_eq!(snapshot(&pool, id).await, stamp);
    storage::complete(&pool, id, 75, Level::Intermediate)
        .await
        .ok()
        .unwrap();
    storage::edit_skill(&pool, id, 75, "known", Level::Beginner)
        .await
        .unwrap();
    storage::edit_skill(&pool, id, 430, "required", Level::Advanced)
        .await
        .unwrap();
    assert_stale(&post_coach(app.clone(), id, stamp).await);
    post_coach(app, id, snapshot(&pool, id).await).await;
    let inputs = provider.inputs.lock().await;
    assert_eq!(inputs.len(), 2);
    assert_eq!(inputs[0]["milestone"], "Python");
    assert_eq!(inputs[0]["experience_topics"][0], "SQL");
    assert!(
        inputs[0]["goal_topics"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("FastAPI"))
    );
    let sent = inputs[0].to_string();
    for private in [
        "Private Learner",
        "private@example.org",
        "SecretCompany",
        "profile_id",
    ] {
        assert!(!sent.contains(private));
    }
    assert_eq!(inputs[1]["milestone"], "FastAPI");
    assert_eq!(inputs[1]["target"], "Advanced");
    assert_eq!(
        inputs[1]["known"][0],
        serde_json::json!(["Python", "Beginner"])
    );
    assert_eq!(inputs[0]["requirements"][1]["blocked"], true);
    assert_eq!(
        inputs[1]["requirements"][0]["studied_through"],
        "Intermediate"
    );
    assert_eq!(
        inputs[1]["requirements"][0]["recorded_proficiency"],
        "Beginner"
    );
    assert_eq!(inputs[1]["cleared"], 1);
}
#[tokio::test]
async fn no_provider_call_for_empty_or_finished_path() {
    let (_dir, pool, id) = fixture().await;
    let provider = Recording::default();
    let app = routes_with_provider(pool.clone(), provider.clone());
    assert!(
        post_coach(app.clone(), id, snapshot(&pool, id).await)
            .await
            .contains("Confirm a requirement")
    );
    for action in ["known", "required"] {
        storage::edit_skill(&pool, id, 75, action, Level::Intermediate)
            .await
            .unwrap();
    }
    assert!(
        post_coach(app, id, snapshot(&pool, id).await)
            .await
            .contains("All current milestones are cleared")
    );
    assert!(provider.inputs.lock().await.is_empty());
}
#[tokio::test]
async fn concurrent_edit_discards_delayed_result_and_duplicate_submission() {
    let (_dir, pool, id) = fixture().await;
    storage::edit_skill(&pool, id, 75, "required", Level::Beginner)
        .await
        .unwrap();
    let provider = Recording {
        pause: true,
        ..Recording::default()
    };
    let app = routes_with_provider(pool.clone(), provider.clone());
    let stamp = snapshot(&pool, id).await;
    let delayed = tokio::spawn(post_coach(app.clone(), id, stamp.clone()));
    provider.started.notified().await;
    assert!(post_coach(app, id, stamp).await.contains("already running"));
    storage::edit_skill(&pool, id, 75, "required", Level::Expert)
        .await
        .unwrap();
    provider.release.notify_one();
    let result = delayed.await.unwrap();
    assert_stale(&result);
    assert_eq!(provider.inputs.lock().await.len(), 1);
}

fn assert_stale(body: &str) {
    assert!(body.contains("role=\"status\" id=\"coach-status\">Your learning context changed."));
    assert!(
        body.contains("id=\"coach-recover\"")
            && !body.contains("id=\"coach-form\"")
            && !body.contains("id=\"coach-advice\"")
            && !body.contains("<h3>")
    );
}
#[tokio::test]
async fn future_skill_exercise_yields_current_milestone_practice() {
    let (_dir, pool, id) = fixture().await;
    for skill in [75, 430] {
        storage::edit_skill(&pool, id, skill, "required", Level::Intermediate)
            .await
            .unwrap();
    }
    let app = routes_with_provider(
        pool.clone(),
        Recording {
            exercise: Some("Build a service with FastAPI.".into()),
            ..Recording::default()
        },
    );
    let html = post_coach(app, id, snapshot(&pool, id).await).await;
    assert!(
        html.contains("Local guidance")
            && html.contains("SQL experience")
            && html.contains("small Python example")
    );
    assert!(
        html.contains("expected and actual output")
            && !html.contains("Build a service with FastAPI")
    );
}

#[tokio::test]
async fn native_stale_post_returns_a_full_recovery_page() {
    let (_dir, pool, id) = fixture().await;
    let app = routes(pool);
    let response = app
        .oneshot(
            Request::post(format!("/profiles/{id}/coach"))
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("stamp=obsolete"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let html = String::from_utf8(
        to_bytes(response.into_body(), 200_000)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(html.starts_with("<!doctype html>") && html.contains("<main id=\"main-content\""));
    assert_stale(&html);
    assert!(html.contains(&format!("id=\"coach-recover\" href=\"/profiles/{id}\"")));
}

#[tokio::test]
async fn coach_actions_match_embedded_completed_and_standalone_states() {
    let (_dir, pool, id) = fixture().await;
    storage::edit_skill(&pool, id, 75, "required", Level::Intermediate)
        .await
        .unwrap();
    let app = routes_with_provider(pool.clone(), Recording::default());
    let stamp = snapshot(&pool, id).await;

    let generated = post_coach(app.clone(), id, stamp.clone()).await;
    assert!(
        !generated.contains("coach-recover") && !generated.contains("Reopen current workspace")
    );
    assert!(generated.contains("id=\"generate-coach\""));

    let standalone = post_coach_native(app.clone(), id, stamp).await;
    assert!(standalone.contains("id=\"coach-return\""));
    assert!(!standalone.contains("id=\"coach-recover\""));

    storage::complete(&pool, id, 75, Level::Intermediate)
        .await
        .ok()
        .unwrap();
    let workspace = get_page(app.clone(), "/profiles/1").await;
    assert!(workspace.contains("id=\"coach-review\" href=\"#skills\""));
    assert!(!workspace.contains("id=\"coach-recover\""));

    let completed = post_coach_native(app, id, snapshot(&pool, id).await).await;
    assert!(completed.contains("All current milestones are cleared"));
    assert!(completed.contains("id=\"coach-return\""));
    assert!(!completed.contains("id=\"coach-recover\""));
}

async fn post_coach_focus(app: Router, id: i64, stamp: &str, focus: &str) -> (StatusCode, String) {
    let res = app
        .oneshot(
            Request::post(format!("/profiles/{id}/coach"))
                .header("content-type", "application/x-www-form-urlencoded")
                .header("HX-Request", "true")
                .body(Body::from(format!("stamp={stamp}&focus={focus}")))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body =
        String::from_utf8(to_bytes(res.into_body(), 200_000).await.unwrap().to_vec()).unwrap();
    (status, body)
}

#[tokio::test]
async fn coach_focus_is_validated_forwarded_and_read_only() {
    let (_dir, pool, id) = fixture().await;
    storage::edit_skill(&pool, id, 75, "required", Level::Intermediate)
        .await
        .unwrap();
    let provider = Recording::default();
    let app = routes_with_provider(pool.clone(), provider.clone());
    let stamp = snapshot(&pool, id).await;

    let (status, html) = post_coach_focus(app.clone(), id, &stamp, "SQL+joins").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("id=\"coach-focus\"") && html.contains("value=\"SQL joins\""));
    assert_eq!(snapshot(&pool, id).await, stamp);
    assert_eq!(provider.inputs.lock().await[0]["focus"], "SQL joins");

    post_coach(app.clone(), id, stamp.clone()).await;
    assert!(provider.inputs.lock().await[1].get("focus").is_none());
    assert_eq!(snapshot(&pool, id).await, stamp);

    for focus in ["bad%0Aline", &"x".repeat(401)] {
        let (status, message) = post_coach_focus(app.clone(), id, &stamp, focus).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            message,
            "Enter a single-line focus of up to 400 characters."
        );
    }
    assert_eq!(provider.inputs.lock().await.len(), 2);
    assert_eq!(snapshot(&pool, id).await, stamp);
}
