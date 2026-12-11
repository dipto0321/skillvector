use crate::{
    analysis::{Assessment, Entry, Level, Suggestion, suggestions},
    coach::{self, Context, Groq, Guidance, Provider},
    planning::{Plan, RULES, plan},
    storage::{self, Details, Profile},
};
use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::HeaderName},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::SqlitePool;
use std::collections::HashMap;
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
// Error messages travel in the body and, for HTMX fragment failures, also in
// the x-workspace-message header. HTTP header values must be ASCII, so build
// the status and body first and attach the header only when the message can be
// represented. A non-ASCII message must degrade to a missing header instead of
// discarding the intended response.
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let mut response = (self.0, self.1).into_response();
        if let Ok(value) = HeaderValue::from_str(self.1) {
            response
                .headers_mut()
                .insert(HeaderName::from_static("x-workspace-message"), value);
        }
        response
    }
}
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Self(
                StatusCode::NOT_FOUND,
                "That profile or skill no longer exists.",
            ),
            sqlx::Error::Database(ref error) if error.is_unique_violation() => {
                Self(StatusCode::CONFLICT, "That skill is already in your list.")
            }
            sqlx::Error::Database(ref error) if error.is_foreign_key_violation() => Self(
                StatusCode::BAD_REQUEST,
                "Choose an existing workspace and skill.",
            ),
            _ => Self(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong. Try again.",
            ),
        }
    }
}
fn page(template: impl Template) -> Result<Html<String>, Error> {
    template.render().map(Html).map_err(|_| {
        Error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "We couldn't load this workspace. Try again.",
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
            "Check your name, experience, summary and goal.",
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
struct RelationshipNode<'a> {
    name: &'a str,
    x: i32,
    y: i32,
    target: Level,
    known: Option<Level>,
    status: Assessment,
    milestone: &'static str,
    milestone_class: &'static str,
    studied: Option<Level>,
    study_complete: bool,
    broader: Option<&'a str>,
}
struct RelationshipEdge {
    path: String,
    kind: &'static str,
    description: String,
}
struct RelationshipMap<'a> {
    width: i32,
    height: i32,
    nodes: Vec<RelationshipNode<'a>>,
    edges: Vec<RelationshipEdge>,
    text: Vec<String>,
    omitted: usize,
}

fn prerequisite_edge(sx: i32, sy: i32, tx: i32, ty: i32, from: &str, to: &str) -> RelationshipEdge {
    let (start, end) = if tx > sx {
        ((sx + 196, sy + 56), (tx, ty + 56))
    } else {
        ((sx + 98, sy + 112), (tx + 98, ty))
    };
    let mx = (start.0 + end.0) / 2;
    RelationshipEdge {
        path: format!(
            "M {} {} C {} {}, {} {}, {} {}",
            start.0, start.1, mx, start.1, mx, end.1, end.0, end.1
        ),
        kind: "prerequisite",
        description: format!("{from} is required before {to}"),
    }
}

fn taxonomy_edge(sx: i32, sy: i32, tx: i32, ty: i32, from: &str, to: &str) -> RelationshipEdge {
    let (sx, sy, tx, ty) = (sx + 98, sy, tx + 98, ty);
    RelationshipEdge {
        path: format!(
            "M {} {} C {} {}, {} {}, {} {}",
            sx,
            sy,
            sx,
            sy - 16,
            tx,
            ty - 16,
            tx,
            ty
        ),
        kind: "taxonomy",
        description: format!("{from} is a broader skill for {to}"),
    }
}

fn relationship_map<'a>(entries: &'a [Entry], path: &Plan<'a>) -> RelationshipMap<'a> {
    let mut depths: Vec<(&str, usize)> = Vec::new();
    let mut rows = [0usize; 3];
    let mut nodes = Vec::new();
    let mut positions = HashMap::new();

    for step in path.steps.iter().take(8) {
        let depth = step
            .dependencies
            .iter()
            .filter_map(|dependency| {
                depths
                    .iter()
                    .find(|(name, _)| *name == dependency.name)
                    .map(|(_, depth)| depth + 1)
            })
            .max()
            .unwrap_or(0);
        depths.push((step.entry.name.as_str(), depth));
        let column = depth.min(2);
        let row = rows[column];
        rows[column] += 1;
        let x = 24 + column as i32 * 212;
        let y = 24 + row as i32 * 124;
        positions.insert(step.entry.name.as_str(), (x, y));
        let (milestone, milestone_class) = if step.cleared {
            ("Complete", "cleared")
        } else if step.ready {
            ("Ready", "ready")
        } else {
            ("Blocked", "blocked")
        };
        let broader = step
            .entry
            .parent_id
            .and_then(|id| entries.iter().find(|entry| entry.id == id))
            .map(|entry| entry.name.as_str());
        nodes.push(RelationshipNode {
            name: &step.entry.name,
            x,
            y,
            target: step.target,
            known: step.entry.known,
            status: step.entry.assessment(&step.target),
            milestone,
            milestone_class,
            studied: step.entry.studied,
            study_complete: step.study_complete,
            broader,
        });
    }

    let height = (rows.iter().copied().max().unwrap_or(0) as i32 * 124 + 32).max(156);
    let mut edges = Vec::new();
    for step in path.steps.iter().take(8) {
        let Some(&(sx, sy)) = positions.get(step.entry.name.as_str()) else {
            continue;
        };
        for dependency in &step.dependencies {
            if let Some(&(px, py)) = positions.get(dependency.name) {
                edges.push(prerequisite_edge(
                    px,
                    py,
                    sx,
                    sy,
                    dependency.name,
                    &step.entry.name,
                ));
            }
        }
        if let Some(parent) = step
            .entry
            .parent_id
            .and_then(|id| path.steps.iter().find(|candidate| candidate.entry.id == id))
            && let Some(&(px, py)) = positions.get(parent.entry.name.as_str())
        {
            edges.push(taxonomy_edge(
                px,
                py,
                sx,
                sy,
                &parent.entry.name,
                &step.entry.name,
            ));
        }
    }

    let mut text = Vec::with_capacity(path.steps.len());
    for step in &path.steps {
        let current = step
            .entry
            .known
            .map_or_else(|| "unrecorded".into(), |level| level.to_string());
        let mut line = format!(
            "{} — you: {current}; target: {}; status: {}; milestone: {}.",
            step.entry.name,
            step.target,
            step.entry.assessment(&step.target),
            if step.cleared {
                "complete"
            } else if step.ready {
                "ready"
            } else {
                "blocked"
            }
        );
        if let Some(studied) = step.entry.studied {
            if step.study_complete {
                line.push_str(&format!(" Study completed at {studied}."));
            } else {
                line.push_str(&format!(" Study: {studied}."));
            }
        }
        if let Some(parent) = step
            .entry
            .parent_id
            .and_then(|id| entries.iter().find(|entry| entry.id == id))
        {
            line.push_str(&format!(" Related skill: {}.", parent.name));
        }
        for dependency in &step.dependencies {
            line.push_str(&format!(
                " Requires {} at {}.",
                dependency.name, dependency.target
            ));
        }
        text.push(line);
    }

    let width = (nodes.iter().map(|node| node.x + 196).max().unwrap_or(220) + 24).max(344);

    RelationshipMap {
        width,
        height,
        omitted: path.steps.len().saturating_sub(nodes.len()),
        nodes,
        edges,
        text,
    }
}

#[derive(Template)]
#[template(path = "workspace.html")]
struct Workspace<'a> {
    coach: Panel,
    path: Plan<'a>,
    graph: RelationshipMap<'a>,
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
            "Choose a skill from the library.",
        ));
    }
    let needle = filter.q.trim().to_lowercase();
    let matches = entries
        .iter()
        .filter(|entry| entry.name.to_lowercase().contains(&needle))
        .collect();
    let path = plan(&entries, RULES)
        .map_err(|message| Error(StatusCode::INTERNAL_SERVER_ERROR, message))?;
    let graph = relationship_map(&entries, &path);
    page(Workspace {
        coach: Panel::new(&profile, &entries, &path),
        changed: entries
            .iter()
            .find(|entry| Some(entry.id) == filter.changed),
        path,
        graph,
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
            "That action isn't available.",
        ));
    }
    let level = match (data.action.as_str(), data.level) {
        ("known" | "required", None) => {
            return Err(Error(StatusCode::BAD_REQUEST, "Choose a level."));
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
            "Enter a skill name and choose where it belongs.",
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
                "This step changed. Refresh the page and try again.",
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
            "This workspace changed. Review it again before deleting.",
        ));
    }
    storage::delete_workspace(&pool, id, &form.stamp, coach::stamp)
        .await
        .map_err(|error| match error {
            storage::DeleteError::Database(error) => Error::from(error),
            storage::DeleteError::Stale => Error(
                StatusCode::CONFLICT,
                "This workspace changed. Review it again before deleting.",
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
            "Add a target skill to get coaching."
        } else if completed {
            "All milestones are complete."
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
        self.message = "Your workspace changed. Reopen it for the latest guidance.".into();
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
            "Use one line, up to 400 characters.",
        ));
    }
    coach.focus = focus.to_owned();
    ctx.focus = coach.focus.clone();
    let Ok(_permit) = slots.try_acquire() else {
        coach.message = "Guidance is already being generated. Try again when it finishes.".into();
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
            coach.message = "AI guidance is ready.".into();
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
#[cfg(test)]
mod graph_tests;
#[cfg(test)]
mod error_tests {
    use super::*;
    use axum::body::to_bytes;

    #[tokio::test]
    async fn a_non_ascii_message_keeps_status_and_body_without_a_header() {
        let message = "That action isn’t available.";
        let response = Error(StatusCode::BAD_REQUEST, message).into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(response.headers().get("x-workspace-message").is_none());
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        assert_eq!(std::str::from_utf8(&body).unwrap(), message);
    }
}
