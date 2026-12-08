use std::{
    collections::{HashMap, HashSet},
    fmt,
};

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    sqlx::Type,
    serde::Serialize,
    serde::Deserialize,
)]
#[repr(i32)]
pub(crate) enum Level {
    Beginner = 1,
    Intermediate,
    Advanced,
    Expert,
}

impl Level {
    pub const ALL: [Self; 4] = [
        Self::Beginner,
        Self::Intermediate,
        Self::Advanced,
        Self::Expert,
    ];
}
impl fmt::Display for Level {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

#[derive(sqlx::FromRow)]
pub(crate) struct Entry {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub known: Option<Level>,
    pub required: Option<Level>,
    pub studied: Option<Level>,
    pub dismissed: bool,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Assessment {
    Missing,
    Insufficient,
    Satisfied,
}
impl fmt::Display for Assessment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}
impl Assessment {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Missing => "Not assessed",
            Self::Insufficient => "Below target",
            Self::Satisfied => "Target met",
        }
    }
}
impl Entry {
    pub fn assessment(&self, target: &Level) -> Assessment {
        assess(self.known, *target)
    }
}

pub(crate) fn assess(current: Option<Level>, target: Level) -> Assessment {
    match current {
        None => Assessment::Missing,
        Some(current) if current < target => Assessment::Insufficient,
        Some(_) => Assessment::Satisfied,
    }
}

pub(crate) struct Suggestion<'a> {
    pub skill: &'a Entry,
    pub source: &'a str,
}

pub(crate) fn suggestions(entries: &[Entry], selected: Option<i64>) -> Vec<Suggestion<'_>> {
    let index: HashMap<_, _> = entries.iter().map(|entry| (entry.id, entry)).collect();
    let mut emitted = HashSet::new();
    let mut result = Vec::new();
    for source in entries
        .iter()
        .filter(|entry| entry.required.is_some() || Some(entry.id) == selected)
    {
        let mut visited = HashSet::from([source.id]);
        let mut parent = source.parent_id;
        while let Some(skill) = parent.and_then(|id| index.get(&id).copied()) {
            if !visited.insert(skill.id) {
                break;
            }
            if skill.required.is_none() && !skill.dismissed && emitted.insert(skill.id) {
                result.push(Suggestion {
                    skill,
                    source: &source.name,
                });
            }
            parent = skill.parent_id;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(id: i64, parent_id: Option<i64>) -> Entry {
        Entry {
            id,
            name: id.to_string(),
            parent_id,
            known: None,
            required: None,
            studied: None,
            dismissed: false,
        }
    }
    #[test]
    fn relationships_drive_bounded_unique_suggestions() {
        let mut rows = vec![
            entry(1, Some(2)),
            entry(2, Some(3)),
            entry(3, Some(1)),
            entry(4, None),
        ];
        rows[0].required = Some(Level::Expert);
        let ids = |rows: &[Entry]| {
            suggestions(rows, Some(2))
                .iter()
                .map(|item| item.skill.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&rows), [2, 3]);
        rows[0].parent_id = Some(4);
        rows[1].parent_id = Some(999);
        assert_eq!(ids(&rows), [4]);
    }
    #[test]
    fn compares_named_levels() {
        let mut skill = entry(1, None);
        assert_eq!(skill.assessment(&Level::Intermediate), Assessment::Missing);
        skill.known = Some(Level::Beginner);
        assert_eq!(
            skill.assessment(&Level::Intermediate),
            Assessment::Insufficient
        );
        skill.known = Some(Level::Expert);
        assert_eq!(
            skill.assessment(&Level::Intermediate),
            Assessment::Satisfied
        );
    }
}
