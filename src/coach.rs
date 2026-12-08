//! Only the bounded technical projection can cross the provider boundary.
mod groq;
use crate::{
    analysis::{Entry, Level},
    planning::Plan,
    storage::Profile,
};
pub(crate) use groq::Groq;
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hash, Hasher},
    sync::LazyLock,
};

pub(crate) trait Provider: Clone + Send + Sync + 'static {
    fn generate(&self, context: &Context)
    -> impl Future<Output = Result<Guidance, Failure>> + Send;
}

#[derive(thiserror::Error, Debug, PartialEq)]
pub(crate) enum Failure {
    #[error("Check the local Groq key and model configuration.")]
    Configuration,
    #[error("Groq could not authenticate this request. Check the configured key.")]
    Authentication,
    #[error("Groq is rate limiting requests. Wait before retrying.")]
    RateLimited,
    #[error("The coach timed out. Try again later.")]
    Timeout,
    #[error("The provider could not be reached. Check your connection.")]
    Network,
    #[error("Groq denied access. Check the model permissions for the configured key.")]
    Permission,
    #[error("Groq rejected this request. Check model availability and request compatibility.")]
    Rejected,
    #[error("The provider response exceeded the coach size limit.")]
    Oversized,
    #[error("The provider reached the output token limit before finishing guidance.")]
    Truncated,
    #[error("Groq could not serve this request. Check the model or try later.")]
    Provider,
    #[error("The provider returned incomplete or unusable guidance.")]
    Invalid,
}

#[derive(Serialize)]
pub(crate) struct Context {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub focus: String,
    years: i64,
    experience_topics: Vec<String>,
    goal_type: String,
    goal_topics: Vec<String>,
    milestone: String,
    target: Level,
    proficiency: Option<Level>,
    previous_study: Option<Level>,
    known: Vec<(String, Level)>,
    requirements: Vec<Requirement>,
    cleared: usize,
    total: usize,
}

#[derive(Serialize)]
struct Requirement {
    skill: String,
    target: Level,
    recorded_proficiency: Option<Level>,
    studied_through: Option<Level>,
    blocked: bool,
}

// Use whole technical terms from a trusted vocabulary. Arbitrary free text,
// including custom labels, never enters the serialized request.
fn topics(text: &str, entries: &[Entry]) -> Vec<String> {
    let words = text.to_lowercase();
    let mut matches = Vec::new();
    for term in entries
        .iter()
        .filter(|e| e.id > 0)
        .map(|e| e.name.as_str())
        .chain([
            "API",
            "backend",
            "frontend",
            "testing",
            "deployment",
            "service",
            "data",
            "automation",
            "mobile",
            "web",
        ])
    {
        let needle = term.to_lowercase();
        if needle.is_empty() {
            continue;
        }
        if contains_term(&words, &needle) && !matches.iter().any(|seen| seen == term) {
            matches.push(term.to_owned());
            if matches.len() == 12 {
                break;
            }
        }
    }
    matches
}
fn contains_term(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(i, _)| {
        !text[..i].ends_with(char::is_alphanumeric)
            && !text[i + term.len()..].starts_with(char::is_alphanumeric)
    })
}
fn label(entry: &Entry) -> String {
    if entry.id > 0 {
        entry.name.clone()
    } else {
        "custom skill".into()
    }
}
impl Context {
    pub fn current(profile: &Profile, entries: &[Entry], path: &Plan<'_>) -> Option<Self> {
        let step = path.steps.iter().find(|step| step.ready)?;
        let mut known: Vec<_> = entries.iter().filter(|e| e.known.is_some()).collect();
        known.sort_by_key(|e| {
            (
                e.id != step.entry.id,
                e.required.is_none(),
                e.parent_id != step.entry.parent_id,
            )
        });
        Some(Self {
            focus: String::new(),
            years: profile.years,
            experience_topics: topics(&profile.summary, entries),
            goal_type: profile.goal_type.clone(),
            goal_topics: topics(&profile.goal_title, entries),
            milestone: label(step.entry),
            target: step.target,
            proficiency: step.entry.known,
            previous_study: step.entry.studied,
            known: known
                .into_iter()
                .filter_map(|e| Some((label(e), e.known?)))
                .take(12)
                .collect(),
            requirements: path
                .steps
                .iter()
                .take(12)
                .map(|s| Requirement {
                    skill: label(s.entry),
                    target: s.target,
                    recorded_proficiency: s.entry.known,
                    studied_through: s.entry.studied,
                    blocked: !s.ready && !s.cleared,
                })
                .collect(),
            cleared: path.cleared,
            total: path.steps.len(),
        })
    }
    pub fn fallback(&self, milestone: &str) -> Guidance {
        let base = self
            .experience_topics
            .first()
            .or_else(|| self.known.first().map(|(skill, _)| skill))
            .map(|topic| {
                format!("Choose a familiar input and expected output from your {topic} experience.")
            })
            .unwrap_or_else(|| {
                "Pick a small example and write down its input and expected output.".into()
            });
        let exercise = match self.target {
            Level::Beginner => "Follow one example, then reproduce it with a different input.",
            Level::Intermediate => {
                "Implement the behavior independently and add an edge-case test."
            }
            Level::Advanced => {
                "Compare two implementations and measure how each handles a boundary case."
            }
            Level::Expert => {
                "Design a stress case, measure the failure boundary and defend a mitigation."
            }
        };
        Guidance {
            strategy: format!("Practice one behavior in {milestone}. {base} Use the example as test data."),
            rationale: format!("Your path has cleared {} of {} milestones. This practice targets the next {} milestone.",self.cleared,self.total,self.target),
            objectives: vec![format!("Explain where {milestone} fits in the goal and identify one behavior you can test.")],
            exercises: vec![format!("Write a small {milestone} example for the chosen input. {exercise}")],
            criteria: vec!["Run the example with a typical input and a boundary input. For each, record the expected and actual output and verify that they match.".into()]
        }
    }
}

// Process-local freshness token. Include the full coaching inputs even where
// the smaller outbound projection omits or truncates details.
pub(crate) fn stamp(profile: &Profile, entries: &[Entry]) -> String {
    static KEY: LazyLock<RandomState> = LazyLock::new(RandomState::new);
    let mut hash = KEY.build_hasher();
    (
        profile.id,
        profile.years,
        &profile.summary,
        &profile.goal_type,
        &profile.goal_title,
    )
        .hash(&mut hash);
    for e in entries
        .iter()
        .filter(|e| e.required.is_some() || e.known.is_some() || e.studied.is_some())
    {
        (e.id, &e.name, e.known, e.required, e.studied).hash(&mut hash);
    }
    format!("{:016x}", hash.finish())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Guidance {
    pub strategy: String,
    pub rationale: String,
    pub objectives: Vec<String>,
    pub exercises: Vec<String>,
    pub criteria: Vec<String>,
}
impl Guidance {
    // A coach can explain a future requirement in the rationale. Practice and
    // assessment must be possible before that requirement becomes actionable.
    pub fn references_blocked_practice(&self, path: &Plan<'_>) -> bool {
        let practice = self
            .objectives
            .iter()
            .chain(&self.exercises)
            .chain(&self.criteria)
            .map(|s| s.to_lowercase())
            .collect::<Vec<_>>();
        path.steps
            .iter()
            .filter(|s| !s.ready && !s.cleared)
            .any(|s| {
                let needle = s.entry.name.to_lowercase();
                practice.iter().any(|item| contains_term(item, &needle))
            })
    }
    fn valid(&self) -> bool {
        let text = |s: &str| {
            !s.trim().is_empty() && s.chars().count() <= 600 && !s.chars().any(char::is_control)
        };
        text(&self.strategy)
            && text(&self.rationale)
            && [&self.objectives, &self.exercises, &self.criteria]
                .into_iter()
                .all(|items| (1..=4).contains(&items.len()) && items.iter().all(|s| text(s)))
    }
}
