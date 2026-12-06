mod domain;

use std::{io, sync::Arc};

use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, State},
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use domain::{FASTAPI, Skill, load_catalog, missing_skills};

struct PreviewGoal {
    title: &'static str,
    required: Vec<Skill>,
}

pub fn router() -> io::Result<Router> {
    let mut catalog = load_catalog(include_str!("../data/skills.json"))?;
    let required = FASTAPI
        .required
        .iter()
        .map(|id| {
            catalog.remove(id).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("duplicate or missing goal skill {id}"),
                )
            })
        })
        .collect::<io::Result<_>>()?;
    let goal = Arc::new(PreviewGoal {
        title: FASTAPI.title,
        required,
    });
    Ok(Router::new()
        .route("/", get(home))
        .route("/gaps/preview", post(preview))
        .layer(DefaultBodyLimit::max(4096))
        .with_state(goal))
}

#[derive(Template)]
#[template(path = "home.html")]
struct Home<'a> {
    goal: &'a PreviewGoal,
}

#[derive(Template)]
#[template(path = "gaps.html")]
struct Gaps<'a> {
    missing: Vec<&'a Skill>,
}

type WebResult = Result<Html<String>, (StatusCode, &'static str)>;

fn render(template: impl Template) -> WebResult {
    template.render().map(Html).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not display the preview.",
        )
    })
}

async fn home(State(goal): State<Arc<PreviewGoal>>) -> WebResult {
    render(Home { goal: &goal })
}

async fn preview(
    State(goal): State<Arc<PreviewGoal>>,
    Form(fields): Form<Vec<(String, String)>>,
) -> WebResult {
    let mut known = Vec::new();
    for (field, value) in fields {
        let invalid = (
            StatusCode::BAD_REQUEST,
            "Select skills from the displayed goal.",
        );
        let id = value.parse::<u32>().map_err(|_| invalid)?;
        if field != "known" || !goal.required.iter().any(|skill| skill.id == id) {
            return Err(invalid);
        }
        if !known.contains(&id) {
            known.push(id);
        }
    }
    render(Gaps {
        missing: missing_skills(&goal.required, &known),
    })
}
