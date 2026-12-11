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
fn gap_row(skill: &str, current: &str, target: &str, status: &str) -> String {
    let current = if current == "Unrecorded" {
        "Not assessed"
    } else {
        current
    };
    let label = match status {
        "Missing" => "Not assessed",
        "Insufficient" => "Below target",
        "Satisfied" => "Target met",
        other => other,
    };
    format!(
        r#"<tr><th scope="row">{skill}</th><td>{current}</td><td>{target}</td><td><span class="badge {status}">{label}</span></td></tr>"#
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
    assert!(get("/profiles").await.1.contains(
        "Build your skills with personalized learning paths that adapt as you progress."
    ));
    assert!(
        get("/profiles/1?target=430")
            .await
            .1
            .contains("Python is a broader skill for FastAPI.")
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
            "Python is a broader skill for FastAPI.",
        ),
        ("skill=75&action=dismiss", "No related skills found"),
        (
            "skill=75&action=required&level=Intermediate",
            &gap_row("Python", "Unrecorded", "Intermediate", "Missing"),
        ),
        (
            "skill=75&action=known&level=Beginner",
            &gap_row("Python", "Beginner", "Intermediate", "Insufficient"),
        ),
        (
            "skill=75&action=known&level=Intermediate",
            &gap_row("Python", "Intermediate", "Intermediate", "Satisfied"),
        ),
        (
            "skill=75&action=remove-known",
            &gap_row("Python", "Unrecorded", "Intermediate", "Missing"),
        ),
        (
            "skill=75&action=required&level=Expert",
            &gap_row("Python", "Unrecorded", "Expert", "Missing"),
        ),
    ] {
        assert_eq!(
            request(&app, edit, Some(form)).await.0,
            StatusCode::SEE_OTHER
        );
        assert!(get(work).await.1.contains(expected), "{expected}");
    }
    let page = get(work).await.1;
    for expected in [
        "id=\"relationship-heading\"",
        "class=\"relationship-map\"",
        "marker-end=\"url(#arrow-prerequisite)\"",
        "marker-end=\"url(#arrow-taxonomy)\"",
        "milestone-ready",
        "milestone-blocked",
        ">Not assessed<",
        "Text version of the skill map",
        "Requires Python at",
        "Related skill: Python.",
    ] {
        assert!(page.contains(expected), "{expected}");
    }
    assert_eq!(
        request(&app, edit, Some("skill=75&action=remove-required"))
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    assert!(!get(work).await.1.contains("<th scope=\"row\">Python</th>"));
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
        "Demo DSL",
        "relationship-node status-",
        "Text version of the skill map",
        &gap_row("Demo DSL", "Unrecorded", "Advanced", "Missing"),
        &gap_row("FastAPI", "Unrecorded", "Beginner", "Missing"),
    ] {
        assert!(page.contains(expected), "{expected}");
    }
}

#[tokio::test]
async fn relationship_map_is_empty_without_requirements() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("empty-map.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool);
    request(&app, "/profiles", Some(PROFILE)).await;
    let page = request(&app, "/profiles/1", None).await.1;
    assert!(page.contains("Add target skills to see how they connect."));
    assert!(!page.contains("relationship-node status-"));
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
                Some("Check your name, experience, summary and goal.")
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
        Some("Choose an existing workspace and skill.")
    );
    pool.close().await;
    let (status, body, _, message) = request(&app, "/profiles", None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, "Something went wrong. Try again.");
    assert_eq!(message.as_deref(), Some("Something went wrong. Try again."));
}

#[tokio::test]
async fn unknown_edit_action_keeps_the_intended_client_error_response() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("action.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool);
    assert_eq!(
        request(&app, "/profiles", Some(PROFILE)).await.0,
        StatusCode::SEE_OTHER
    );
    let (status, body, _, message) =
        request(&app, "/profiles/1/skills", Some("skill=75&action=bogus")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, "That action isn't available.");
    assert_eq!(message.as_deref(), Some("That action isn't available."));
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
    let report = page
        .split_once("<tbody>")
        .unwrap()
        .1
        .split_once("</tbody>")
        .unwrap()
        .0;
    assert_eq!(report.matches("<tr>").count(), 2);
    let fastapi = report
        .find(&gap_row("FastAPI", "Unrecorded", "Expert", "Missing"))
        .unwrap();
    let python = report
        .find(&gap_row("Python", "Expert", "Advanced", "Satisfied"))
        .unwrap();
    assert!(fastapi < python);
    assert!(
        request(&app, "/profiles/2", None)
            .await
            .1
            .contains("Add a target skill to see your gaps.")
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
            .contains(&gap_row(
                "Example tool",
                "Beginner",
                "Advanced",
                "Insufficient"
            ))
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
        Some("This step changed. Refresh the page and try again.")
    );
    assert!(
        request(&app, "/profiles/1", None)
            .await
            .1
            .contains("Requires Python at Intermediate.")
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
    assert!(page.contains("<dt>Known skills</dt><dd>0</dd>"));
    assert!(page.contains("<dt>Proficiency gaps</dt><dd>2</dd>"));
    assert!(page.contains("value=\"1\" max=\"2\""));
    assert!(page.contains("Next milestone: <strong>FastAPI"));
    assert!(page.contains(&gap_row("Python", "Unrecorded", "Intermediate", "Missing")));
    assert!(page.contains("Requires Python at Intermediate · met."));
    assert!(page.contains("milestone-cleared"));
    assert!(page.contains("Study completed."));
    assert!(page.contains("Assess proficiency"));
    assert!(page.contains("You can do this later."));
    assert!(page.contains("Study completed."));
    assert!(page.contains("relationship-node status-"));

    assert_eq!(
        request(&app, edit, Some("skill=75&action=known&level=Beginner"))
            .await
            .0,
        303
    );
    let page = request(&app, "/profiles/1", None).await.1;
    assert!(page.contains(&gap_row(
        "Python",
        "Beginner",
        "Intermediate",
        "Insufficient"
    )));
    assert!(page.contains("Below target: Beginner now; Intermediate needed."));
    assert!(page.contains("Study completed."));
    assert!(page.contains("Assess proficiency"));
    assert!(page.contains("relationship-node status-Insufficient"));

    assert_eq!(
        request(&app, edit, Some("skill=75&action=known&level=Intermediate"))
            .await
            .0,
        303
    );
    let page = request(&app, "/profiles/1", None).await.1;
    assert!(page.contains("<dt>Known skills</dt><dd>1</dd>"));
    assert!(page.contains(&gap_row(
        "Python",
        "Intermediate",
        "Intermediate",
        "Satisfied"
    )));
    assert!(page.contains("relationship-node status-Satisfied"));
    assert!(page.contains("Study completed."));
    assert!(page.contains("FastAPI · Beginner"));
    assert!(!page.contains("Assess proficiency"));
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
    assert!(page.contains("0 of 1 milestones complete"));
    assert!(page.contains("Study credit kept: Python at Intermediate"));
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
                .contains(&format!("{expected} milestones complete"))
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
        assert!(page.contains(&format!("Path updated for Python: target {level}")));
        for control in [
            r#"<select id="requirement-75-level" aria-label="Level for Python requirement""#,
            r#"<button id="requirement-75-update" aria-label="Update Python requirement""#,
            r#"<button aria-label="Remove Python requirement""#,
        ] {
            assert_eq!(page.matches(control).count(), 1);
        }
    }
}

#[tokio::test]
async fn workspace_deletion_is_confirmed_post_only_and_cascades_to_owned_records() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("delete.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool.clone());
    for profile in [
        "name=Alpha&years=3&summary=&goal_title=First&goal_type=project",
        "name=Beta&years=4&summary=&goal_title=Second&goal_type=project",
    ] {
        assert_eq!(request(&app, "/profiles", Some(profile)).await.0, 303);
    }
    for id in [1, 2] {
        assert_eq!(
            request(
                &app,
                &format!("/profiles/{id}/skills"),
                Some("skill=75&action=required&level=Intermediate"),
            )
            .await
            .0,
            303
        );
    }
    assert_eq!(
        request(
            &app,
            "/profiles/1/skills",
            Some("skill=75&action=known&level=Beginner"),
        )
        .await
        .0,
        303
    );
    assert_eq!(
        request(
            &app,
            "/profiles/1/complete",
            Some("skill=75&level=Intermediate"),
        )
        .await
        .0,
        303
    );

    let (status, page, _, _) = request(&app, "/profiles/1/delete", None).await;
    assert_eq!(status, 200);
    for expected in [
        "Delete Alpha’s workspace?",
        "method=\"post\" action=\"/profiles/1/delete\"",
        "name=\"confirmation\" value=\"delete\"",
        "href=\"/profiles/1#profile-details\"",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
    assert_eq!(request(&app, "/profiles/1", None).await.0, 200);
    let stamp = page
        .split("name=\"stamp\" value=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();

    for form in [
        format!("confirmation=nope&stamp={stamp}"),
        "confirmation=delete&stamp=obsolete".into(),
    ] {
        let (status, _, _, message) = request(&app, "/profiles/1/delete", Some(&form)).await;
        assert_eq!(status, 409);
        assert_eq!(
            message.as_deref(),
            Some("This workspace changed. Review it again before deleting.")
        );
    }
    assert_eq!(request(&app, "/profiles/1", None).await.0, 200);

    assert_eq!(
        request(
            &app,
            "/profiles/1",
            Some("name=Alpha&years=3&summary=Edited&goal_title=Changed&goal_type=project"),
        )
        .await
        .0,
        303
    );
    let (status, _, _, message) = request(
        &app,
        "/profiles/1/delete",
        Some(&format!("confirmation=delete&stamp={stamp}")),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(
        message.as_deref(),
        Some("This workspace changed. Review it again before deleting.")
    );
    let page = request(&app, "/profiles/1/delete", None).await.1;
    let stamp = page
        .split("name=\"stamp\" value=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();

    let (status, _, location, _) = request(
        &app,
        "/profiles/1/delete",
        Some(&format!("confirmation=delete&stamp={stamp}")),
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(location, "/profiles?deleted=true");
    let directory = request(&app, "/profiles?deleted=true", None).await.1;
    assert!(directory.contains("role=\"status\">Workspace deleted."));
    assert!(directory.contains("Beta"));
    assert!(!directory.contains("Alpha"));
    assert_eq!(request(&app, "/profiles/1", None).await.0, 404);
    assert_eq!(request(&app, "/profiles/1/delete", None).await.0, 404);
    assert_eq!(
        request(
            &app,
            "/profiles/1/delete",
            Some(&format!("confirmation=delete&stamp={stamp}")),
        )
        .await
        .0,
        404
    );

    let owned: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM memberships WHERE profile_id=1)
              + (SELECT count(*) FROM dismissals WHERE profile_id=1)
              + (SELECT count(*) FROM study_completions WHERE profile_id=1)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(owned, 0);
    let beta: i64 = sqlx::query_scalar("SELECT count(*) FROM memberships WHERE profile_id=2")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(beta, 1);
    let shared_skill: i64 = sqlx::query_scalar("SELECT count(*) FROM skills WHERE id=75")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(shared_skill, 1);

    let (status, _, location, _) = request(
        &app,
        "/profiles",
        Some("name=Gamma&years=2&summary=&goal_title=Third&goal_type=project"),
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(location, "/profiles/3?saved=true");
}

#[tokio::test]
async fn migration_0003_upgrades_a_legacy_database_and_retires_deleted_ids() {
    let dir = tempfile::tempdir().unwrap();
    let legacy = dir.path().join("legacy-migrations");
    std::fs::create_dir(&legacy).unwrap();
    std::fs::write(
        legacy.join("0001_workspace.sql"),
        include_str!("../migrations/0001_workspace.sql"),
    )
    .unwrap();
    std::fs::write(
        legacy.join("0002_study_completions.sql"),
        include_str!("../migrations/0002_study_completions.sql"),
    )
    .unwrap();
    let path = dir.path().join("legacy.db");
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true)
        .foreign_keys(true);
    let legacy_pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    sqlx::migrate::Migrator::new(legacy.as_path())
        .await
        .unwrap()
        .run(&legacy_pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO profiles(id,name,years,summary,goal_title,goal_type) VALUES(5,'Legacy',2,'','Old goal','project')")
        .execute(&legacy_pool)
        .await
        .unwrap();
    legacy_pool.close().await;

    let pool = skillpath::storage::open(&path).await.unwrap();
    let floor: i64 = sqlx::query_scalar("SELECT retired_through FROM profile_id_floor")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(floor, 0);
    let app = skillpath::workspace_routes(pool.clone());
    let (status, _, location, _) = request(
        &app,
        "/profiles",
        Some("name=After+upgrade&years=2&summary=&goal_title=New+goal&goal_type=project"),
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(location, "/profiles/6?saved=true");
    sqlx::query("DELETE FROM profiles WHERE id=6")
        .execute(&pool)
        .await
        .unwrap();
    let (status, _, location, _) = request(
        &app,
        "/profiles",
        Some("name=After+delete&years=2&summary=&goal_title=Next+goal&goal_type=project"),
    )
    .await;
    assert_eq!(status, 303);
    assert_eq!(location, "/profiles/7?saved=true");
}

#[tokio::test]
async fn existing_proficiency_does_not_imply_completed_study() {
    let dir = tempfile::tempdir().unwrap();
    let pool = skillpath::storage::open(&dir.path().join("proficiency-only.db"))
        .await
        .unwrap();
    let app = skillpath::workspace_routes(pool);
    request(&app, "/profiles", Some(PROFILE)).await;
    for form in [
        "skill=75&action=required&level=Intermediate",
        "skill=75&action=known&level=Intermediate",
    ] {
        assert_eq!(request(&app, "/profiles/1/skills", Some(form)).await.0, 303);
    }
    let page = request(&app, "/profiles/1", None).await.1;
    assert!(page.contains("Target met at Intermediate."));
    assert!(page.contains("Target met through your recorded proficiency."));
    assert!(page.contains("relationship-node status-Satisfied"));
    assert!(!page.contains("Study completed."));
    assert!(!page.contains("Assess proficiency"));
}
