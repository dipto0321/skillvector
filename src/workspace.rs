use crate::{
    analysis::{Entry, Level, Suggestion, suggestions},
    coach::{self, Context, Groq, Guidance, Provider},
    planning::{Plan, RULES, plan},
    storage::{self, Details, Profile},
};
use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode, header::HeaderName},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::Semaphore;

pub fn routes(pool: SqlitePool) -> Router {
    routes_with_provider(pool, Groq::default())
}
pub fn configured_routes(pool: SqlitePool) -> Router {
    routes_with_provider(pool, Groq::from_environment())
}

fn routes_with_provider<P: Provider>(pool: SqlitePool, provider: P) -> Router {
    let coach = Router::new()
        .route("/profiles/{id}/coach", post(generate::<P>))
        .with_state((pool.clone(), provider, Arc::new(Semaphore::new(1))));
    Router::new()
        .route("/profiles", get(index).post(create))
        .route("/profiles/{id}", get(show).post(update))
        .route("/profiles/{id}/skills", post(edit))
        .route("/profiles/{id}/custom", post(custom))
        .route("/profiles/{id}/complete", post(complete))
        .route(
            "/profiles/{id}/delete",
            get(confirm_delete).post(delete_workspace),
        )
        .with_state(pool)
        .merge(coach)
        .layer(DefaultBodyLimit::max(8192))
}
struct Error(StatusCode, &'static str);
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (
            self.0,
            [(HeaderName::from_static("x-workspace-message"), self.1)],
            self.1,
        )
            .into_response()
    }
}
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => {
                Self(StatusCode::NOT_FOUND, "Profile or skill was not found.")
            }
            sqlx::Error::Database(ref error) if error.is_unique_violation() => Self(
                StatusCode::CONFLICT,
                "That skill already exists. Select it from the catalog.",
            ),
            sqlx::Error::Database(ref error) if error.is_foreign_key_violation() => Self(
                StatusCode::BAD_REQUEST,
                "Select an existing profile and skill.",
            ),
            _ => Self(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not access the workspace. Please retry.",
            ),
        }
    }
}
fn page(template: impl Template) -> Result<Html<String>, Error> {
    template.render().map(Html).map_err(|_| {
        Error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not display the workspace.",
        )
    })
}
#[derive(Template)]
#[template(path = "profiles.html")]
struct Index {
    deleted: bool,
    profiles: Vec<Profile>,
    profile: Profile,
}
#[derive(Default, Deserialize)]
struct DirectoryQuery {
    #[serde(default)]
    deleted: bool,
}
async fn index(
    State(pool): State<SqlitePool>,
    Query(query): Query<DirectoryQuery>,
) -> Result<Html<String>, Error> {
    page(Index {
        deleted: query.deleted,
        profiles: storage::profiles(&pool).await?,
        profile: Profile {
            id: 0,
            name: String::new(),
            years: 0,
            summary: String::new(),
            goal_title: crate::domain::FASTAPI.title.into(),
            goal_type: "project".into(),
        },
    })
}
fn check(data: &Details) -> Result<(), Error> {
    if data.valid() {
        Ok(())
    } else {
        Err(Error(
            StatusCode::BAD_REQUEST,
            "Check the name, experience (0-80 years), summary and goal fields.",
        ))
    }
}
fn saved(id: i64) -> Redirect {
    Redirect::to(&format!("/profiles/{id}?saved=true"))
}
async fn create(
    State(pool): State<SqlitePool>,
    Form(data): Form<Details>,
) -> Result<Redirect, Error> {
    check(&data)?;
    Ok(saved(storage::save(&pool, None, &data).await?))
}
async fn update(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Form(data): Form<Details>,
) -> Result<Redirect, Error> {
    check(&data)?;
    Ok(saved(storage::save(&pool, Some(id), &data).await?))
}
#[derive(Default, Deserialize)]
struct Filter {
    #[serde(default)]
    q: String,
    target: Option<i64>,
    changed: Option<i64>,
    #[serde(default)]
    saved: bool,
}
#[derive(Template)]
#[template(path = "workspace.html")]
struct Workspace<'a> {
    coach: Panel,
    path: Plan<'a>,
    changed: Option<&'a Entry>,
    known_count: usize,
    gap_count: usize,
    profile: Profile,
    entries: &'a [Entry],
    matches: Vec<&'a Entry>,
    suggestions: Vec<Suggestion<'a>>,
    q: String,
    saved: bool,
}
async fn show(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Query(filter): Query<Filter>,
) -> Result<Html<String>, Error> {
    let (profile, entries) = storage::workspace(&pool, id).await?;
    if filter
        .target
        .is_some_and(|id| !entries.iter().any(|row| row.id == id && id > 0))
    {
        return Err(Error(
            StatusCode::BAD_REQUEST,
            "Select an official discovery target.",
        ));
    }
    let needle = filter.q.trim().to_lowercase();
    let matches = entries
        .iter()
        .filter(|entry| entry.name.to_lowercase().contains(&needle))
        .collect();
    let path = plan(&entries, RULES)
        .map_err(|message| Error(StatusCode::INTERNAL_SERVER_ERROR, message))?;
    page(Workspace {
        coach: Panel::new(&profile, &entries, &path),
        changed: entries
            .iter()
            .find(|entry| Some(entry.id) == filter.changed),
        path,
        known_count: entries.iter().filter(|entry| entry.known.is_some()).count(),
        gap_count: entries
            .iter()
            .filter(|entry| {
                entry.required.is_some_and(|target| {
                    entry.assessment(&target) != crate::analysis::Assessment::Satisfied
                })
            })
            .count(),
        profile,
        matches,
        suggestions: suggestions(&entries, filter.target),
        entries: &entries,
        q: filter.q,
        saved: filter.saved,
    })
}
#[derive(Deserialize)]
struct Edit {
    skill: i64,
    action: String,
    level: Option<Level>,
}
async fn edit(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Form(data): Form<Edit>,
) -> Result<Redirect, Error> {
    if !matches!(
        data.action.as_str(),
        "required" | "known" | "dismiss" | "remove-known" | "remove-required"
    ) {
        return Err(Error(
            StatusCode::BAD_REQUEST,
            "Choose a valid skill action.",
        ));
    }
    let level = match (data.action.as_str(), data.level) {
        ("known" | "required", None) => {
            return Err(Error(
                StatusCode::BAD_REQUEST,
                "Select a proficiency level.",
            ));
        }
        (_, value) => value.unwrap_or(Level::Beginner),
    };
    storage::edit_skill(&pool, id, data.skill, &data.action, level).await?;
    Ok(Redirect::to(&format!(
        "/profiles/{id}?saved=true&changed={}",
        data.skill
    )))
}
#[derive(Deserialize)]
struct Custom {
    name: String,
    action: String,
    level: Level,
}
async fn custom(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Form(data): Form<Custom>,
) -> Result<Redirect, Error> {
    if !storage::valid_name(&data.name, 80) || !matches!(data.action.as_str(), "required" | "known")
    {
        return Err(Error(
            StatusCode::BAD_REQUEST,
            "Enter a skill name of 1-80 characters and choose a destination.",
        ));
    }
    storage::custom(&pool, id, &data.name, &data.action, data.level).await?;
    Ok(saved(id))
}

#[derive(Deserialize)]
struct Completion {
    skill: i64,
    level: Level,
}
async fn complete(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Form(data): Form<Completion>,
) -> Result<Redirect, Error> {
    storage::complete(&pool, id, data.skill, data.level)
        .await
        .map_err(|error| match error {
            storage::CompletionError::Database(error) => Error::from(error),
            storage::CompletionError::InvalidPlan(message) => {
                Error(StatusCode::INTERNAL_SERVER_ERROR, message)
            }
            storage::CompletionError::Stale => Error(
                StatusCode::CONFLICT,
                "This step is no longer actionable at that target. Refresh the path.",
            ),
        })?;
    Ok(saved(id))
}

#[derive(Template)]
#[template(path = "delete_workspace.html")]
struct DeletePage {
    profile: Profile,
    stamp: String,
}

async fn confirm_delete(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Html<String>, Error> {
    let (profile, entries) = storage::workspace(&pool, id).await?;
    let stamp = coach::stamp(&profile, &entries);
    page(DeletePage { profile, stamp })
}

#[derive(Deserialize)]
struct DeleteConfirmation {
    confirmation: String,
    stamp: String,
}
async fn delete_workspace(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Form(form): Form<DeleteConfirmation>,
) -> Result<Redirect, Error> {
    if form.confirmation != "delete" {
        return Err(Error(
            StatusCode::CONFLICT,
            "Review the current workspace before confirming deletion.",
        ));
    }
    storage::delete_workspace(&pool, id, &form.stamp, coach::stamp)
        .await
        .map_err(|error| match error {
            storage::DeleteError::Database(error) => Error::from(error),
            storage::DeleteError::Stale => Error(
                StatusCode::CONFLICT,
                "Review the current workspace before confirming deletion.",
            ),
        })?;
    Ok(Redirect::to("/profiles?deleted=true"))
}

struct Panel {
    id: i64,
    stamp: String,
    milestone: Option<String>,
    message: String,
    advice: Option<Guidance>,
    retry: bool,
    completed: bool,
    recovery: bool,
    standalone: bool,
    focus: String,
}
impl Panel {
    fn new(profile: &Profile, entries: &[Entry], path: &Plan<'_>) -> Self {
        let milestone = path
            .steps
            .iter()
            .find(|s| s.ready)
            .map(|s| format!("{} · {}", s.entry.name, s.target));
        let completed = !path.steps.is_empty() && milestone.is_none();
        let message = if path.steps.is_empty() {
            "Confirm a requirement to get coaching."
        } else if completed {
            "All current milestones are cleared."
        } else {
            ""
        };
        Self {
            id: profile.id,
            stamp: coach::stamp(profile, entries),
            milestone,
            message: message.into(),
            advice: None,
            retry: false,
            completed,
            recovery: false,
            standalone: false,
            focus: String::new(),
        }
    }
    fn response(mut self, fragment: bool) -> Result<Response, Error> {
        self.standalone = !fragment;
        Ok((
            [(axum::http::header::CACHE_CONTROL, "no-store")],
            if fragment {
                page(CoachContent { coach: self })?
            } else {
                page(CoachPage { coach: self })?
            },
        )
            .into_response())
    }

    fn stale(mut self) -> Self {
        self.recovery = true;
        self.milestone = None;
        self.completed = false;
        self.recovery = true;
        self.message =
            "Your learning context changed. Reopen the workspace for the current milestone.".into();
        self
    }
}
#[derive(Template)]
#[template(path = "coach_page.html")]
struct CoachPage {
    coach: Panel,
}
#[derive(Template)]
#[template(path = "coach_content.html")]
struct CoachContent {
    coach: Panel,
}
#[derive(Deserialize)]
struct Generate {
    #[serde(default)]
    focus: String,
    stamp: String,
}

async fn generate<P: Provider>(
    State((pool, provider, slots)): State<(SqlitePool, P, Arc<Semaphore>)>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Form(form): Form<Generate>,
) -> Result<Response, Error> {
    let (profile, entries) = storage::workspace(&pool, id).await?;
    let path = plan(&entries, RULES)
        .map_err(|message| Error(StatusCode::INTERNAL_SERVER_ERROR, message))?;
    let fragment = headers
        .get("hx-request")
        .is_some_and(|value| value == "true");
    let mut coach = Panel::new(&profile, &entries, &path);
    if form.stamp != coach.stamp {
        return coach.stale().response(fragment);
    }
    let Some(mut ctx) = Context::current(&profile, &entries, &path) else {
        return coach.response(fragment);
    };
    let focus = form.focus.trim();
    if focus.chars().count() > 400 || focus.chars().any(char::is_control) {
        return Err(Error(
            StatusCode::BAD_REQUEST,
            "Enter a single-line focus of up to 400 characters.",
        ));
    }
    coach.focus = focus.to_owned();
    ctx.focus = coach.focus.clone();
    let Ok(_permit) = slots.try_acquire() else {
        coach.message =
            "A coaching request is already running. Wait for it to finish before retrying.".into();
        coach.retry = true;
        return coach.response(fragment);
    };
    let result = provider.generate(&ctx).await;
    let (latest, rows) = storage::workspace(&pool, id).await?;
    if coach::stamp(&latest, &rows) != coach.stamp {
        return coach.stale().response(fragment);
    }
    let result = result.and_then(|advice| {
        if advice.references_blocked_practice(&path) {
            Err(coach::Failure::Invalid)
        } else {
            Ok(advice)
        }
    });
    coach.advice = Some(match result {
        Ok(advice) => {
            coach.message = "AI-generated guidance from Groq.".into();
            advice
        }
        Err(error) => {
            coach.message = format!("Local guidance (not AI-generated). {error}");
            coach.retry = true;
            if !coach.focus.is_empty() {
                coach.message.push_str(" This local plan covers the milestone generally and cannot tailor the exercises to your requested focus.");
            }
            ctx.fallback(path.next.unwrap_or("this skill"))
        }
    });
    coach.response(fragment)
}

#[cfg(test)]
mod coach_tests;
