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
    #[error("Groq could not serve this request. Check the model or try later.")]
    Provider,
    #[error("The provider returned incomplete or unusable guidance.")]
    Invalid,
}

#[derive(Serialize)]
pub(crate) struct Context {
    years: i64,
    experience_topics: Vec<String>,
    goal_type: String,
    goal_topics: Vec<String>,
    milestone: String,
    target: Level,
    proficiency: Option<Level>,
    previous_study: Option<Level>,
    known: Vec<(String, Level)>,
    requirements: Vec<(String, Level)>,
    cleared: usize,
    total: usize,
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
        if words.match_indices(&needle).any(|(i, _)| {
            !words[..i].ends_with(char::is_alphanumeric)
                && !words[i + needle.len()..].starts_with(char::is_alphanumeric)
        }) && !matches.iter().any(|seen| seen == term)
        {
            matches.push(term.to_owned());
            if matches.len() == 12 {
                break;
            }
        }
    }
    matches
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
                .map(|s| (label(s.entry), s.target))
                .collect(),
            cleared: path.cleared,
            total: path.steps.len(),
        })
    }
    pub fn fallback(&self, milestone: &str) -> Guidance {
        let base = self
            .known
            .first()
            .map(|(s, l)| format!("a {l} {s} task"))
            .unwrap_or_else(|| "a small worked example".into());
        let goal = self.goal_topics.join(" + ");
        let goal = if goal.is_empty() {
            self.goal_type.clone()
        } else {
            format!("{goal} {}", self.goal_type)
        };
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
            strategy: format!("Start with {base}. Rebuild one part using {milestone} for your {goal} goal."),
            rationale: format!("Your path has cleared {} of {} milestones. This practice targets the next {} milestone.",self.cleared,self.total,self.target),
            objectives: vec![format!("Explain where {milestone} fits in the goal and identify one behavior you can test.")],
            exercises: vec![format!("Choose one concrete input from {base}. Use {milestone} to implement it. {exercise}")],
            criteria: vec!["Demonstrate two passing checks and explain one implementation decision without following the example.".into()]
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
