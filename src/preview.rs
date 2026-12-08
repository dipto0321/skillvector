use crate::{
    PreviewGoal,
    analysis::{Assessment, Level, assess},
};
use askama::Template;
use axum::http::StatusCode;

pub(super) struct Selection {
    pub id: u32,
    pub level: Level,
}
pub(super) struct Draft {
    pub known: Vec<Selection>,
    pub required: Vec<Selection>,
}
type Invalid = (StatusCode, &'static str);
const INVALID: Invalid = (
    StatusCode::BAD_REQUEST,
    "Choose valid skills and levels. Use each skill once per list.",
);

impl Draft {
    pub fn parse(fields: &[(String, String)], goal: &PreviewGoal) -> Result<Self, Invalid> {
        if fields
            .iter()
            .any(|(key, _)| !matches!(key.as_str(), "editable" | "k" | "kl" | "r" | "rl"))
        {
            return Err(INVALID);
        }
        let rows = |ids: &str, levels: &str| -> Result<Vec<Selection>, Invalid> {
            let mut levels = fields.iter().filter(|(k, _)| k == levels);
            let mut rows = Vec::new();
            for (_, id) in fields.iter().filter(|(k, _)| k == ids) {
                let (_, name) = levels.next().ok_or(INVALID)?;
                let level = Level::ALL
                    .into_iter()
                    .find(|l| l.to_string() == *name)
                    .ok_or(INVALID)?;
                if id.is_empty() {
                    continue;
                }
                let id = id.parse().map_err(|_| INVALID)?;
                if !goal.catalog.iter().any(|skill| skill.id == id)
                    || rows.iter().any(|s: &Selection| s.id == id)
                {
                    return Err(INVALID);
                }
                rows.push(Selection { id, level });
            }
            if levels.next().is_some() {
                return Err(INVALID);
            }
            Ok(rows)
        };
        Ok(Self {
            known: rows("k", "kl")?,
            required: rows("r", "rl")?,
        })
    }
}

struct Comparison<'a> {
    name: &'a str,
    current: Option<Level>,
    required: Level,
    status: Assessment,
}

#[derive(Template)]
#[template(path = "preview_editor.html")]
pub(super) struct Editor<'a> {
    pub goal: &'a PreviewGoal,
    draft: Draft,
    comparisons: Vec<Comparison<'a>>,
}
impl<'a> Editor<'a> {
    pub fn new(goal: &'a PreviewGoal, draft: Draft) -> Self {
        let comparisons = draft
            .required
            .iter()
            .filter_map(|row| {
                let skill = goal.catalog.iter().find(|skill| skill.id == row.id)?;
                let current = draft.known.iter().find(|k| k.id == row.id).map(|k| k.level);
                Some(Comparison {
                    name: &skill.name,
                    current,
                    required: row.level,
                    status: assess(current, row.level),
                })
            })
            .collect();
        Self {
            goal,
            draft,
            comparisons,
        }
    }
}
