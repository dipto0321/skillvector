mod analysis;
mod coach;
mod domain;
mod planning;
mod preview;
mod workspace;
pub use workspace::{configured_routes as configured_workspace_routes, routes as workspace_routes};
pub mod storage;

use std::{io, sync::Arc};

use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, Redirect},
    routing::{get, post},
};
use domain::{FASTAPI, Goal, Skill, load_catalog, missing_skills};
use preview::{Action, Draft, Editor, Selection};

struct PreviewGoal {
    required: Vec<Skill>,
    catalog: Vec<Skill>,
}

pub fn router() -> io::Result<Router> {
    router_for_goal(FASTAPI)
}

fn router_for_goal(config: Goal) -> io::Result<Router> {
    let catalog = load_catalog(include_str!("../data/skills.json"))?;
    let required = config
        .required
        .iter()
        .map(|id| {
            catalog
                .get(id)
                .filter(|_| config.required.iter().filter(|other| *other == id).count() == 1)
                .cloned()
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("duplicate or missing goal skill {id}"),
                    )
                })
        })
        .collect::<io::Result<_>>()?;
    let mut catalog: Vec<_> = catalog.into_values().collect();
    catalog.sort_by_cached_key(|skill| skill.name.to_lowercase());
    let goal = Arc::new(PreviewGoal { required, catalog });
    Ok(Router::new()
        .route("/", get(|| async { Redirect::to("/profiles") }))
        .route("/preview", get(home))
        .route(
            "/assets/skillvector.css",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/css")],
                    include_str!("../assets/skillvector.css"),
                )
            }),
        )
        .route(
            "/assets/vector.svg",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "image/svg+xml")],
                    include_str!("../assets/vector.svg"),
                )
            }),
        )
        .route("/gaps/preview", post(preview))
        .layer(DefaultBodyLimit::max(16384))
        .with_state(goal))
}

#[derive(Template)]
#[template(path = "home.html")]
struct Home<'a> {
    editor: Editor<'a>,
}

#[derive(Template)]
#[template(path = "gaps.html")]
struct Gaps<'a> {
    missing: Vec<&'a Skill>,
}

#[derive(Template)]
#[template(path = "preview_result.html")]
struct PreviewResult<'a> {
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
    let draft = Draft {
        known: Vec::new(),
        required: goal
            .required
            .iter()
            .map(|skill| Selection {
                id: skill.id,
                level: analysis::Level::Intermediate,
            })
            .collect(),
    };
    render(Home {
        editor: Editor::new(&goal, draft),
    })
}

async fn preview(
    State(goal): State<Arc<PreviewGoal>>,
    headers: HeaderMap,
    Form(fields): Form<Vec<(String, String)>>,
) -> WebResult {
    let action = Action::parse(&fields)?;
    if fields.iter().any(|(key, _)| key == "editable") {
        let mut draft = Draft::parse(&fields, &goal)?;
        let (analyzed, stale) = match action {
            Action::Analyze => (true, false),
            Action::AddKnown => {
                draft.known.push(Selection {
                    id: 0,
                    level: analysis::Level::Beginner,
                });
                (false, true)
            }
            Action::AddTarget => {
                draft.required.push(Selection {
                    id: 0,
                    level: analysis::Level::Beginner,
                });
                (false, true)
            }
            Action::RemoveKnown(index) => {
                if index >= draft.known.len() {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "Choose a valid, unique skill and level for each row.",
                    ));
                }
                draft.known.remove(index);
                (false, true)
            }
            Action::RemoveTarget(index) => {
                if index >= draft.required.len() {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "Choose a valid, unique skill and level for each row.",
                    ));
                }
                draft.required.remove(index);
                (false, true)
            }
        };
        let editor = Editor::new(&goal, draft).with_analysis(analyzed, stale);
        return if headers
            .get("hx-request")
            .is_some_and(|value| value == "true")
        {
            render(editor)
        } else {
            render(Home { editor })
        };
    }
    // Older open pages submit only checked IDs against the original sample.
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
    let missing = missing_skills(&goal.required, &known);
    if headers
        .get("hx-request")
        .is_some_and(|value| value == "true")
    {
        render(Gaps { missing })
    } else {
        render(PreviewResult { missing })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_goal_configuration_prevents_startup() {
        for (required, invalid_id) in [(&[75, 99999][..], 99999), (&[75, 75][..], 75)] {
            let config = Goal {
                title: "Test goal",
                required,
            };
            let error = router_for_goal(config).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert_eq!(
                error.to_string(),
                format!("duplicate or missing goal skill {invalid_id}")
            );
        }
    }
}
