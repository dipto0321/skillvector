use crate::{
    analysis::{Entry, Level, Suggestion, suggestions},
    planning::{Plan, RULES, plan},
    storage::{self, Details, Profile},
};
use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{StatusCode, header::HeaderName},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::SqlitePool;

pub fn routes(pool: SqlitePool) -> Router {
    Router::new()
        .route("/profiles", get(index).post(create))
        .route("/profiles/{id}", get(show).post(update))
        .route("/profiles/{id}/skills", post(edit))
        .route("/profiles/{id}/custom", post(custom))
        .route("/profiles/{id}/complete", post(complete))
        .layer(DefaultBodyLimit::max(8192))
        .with_state(pool)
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
    profiles: Vec<Profile>,
    profile: Profile,
}
async fn index(State(pool): State<SqlitePool>) -> Result<Html<String>, Error> {
    page(Index {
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
    path: Plan<'a>,
    changed: Option<&'a Entry>,
    has_known: bool,
    has_required: bool,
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
    page(Workspace {
        changed: entries
            .iter()
            .find(|entry| Some(entry.id) == filter.changed),
        path: plan(&entries, RULES)
            .map_err(|message| Error(StatusCode::INTERNAL_SERVER_ERROR, message))?,
        has_known: entries.iter().any(|entry| entry.known.is_some()),
        has_required: entries.iter().any(|entry| entry.required.is_some()),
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
