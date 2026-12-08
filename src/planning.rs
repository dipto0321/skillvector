use crate::analysis::{Assessment, Entry, Level};
use std::collections::{HashMap, HashSet};

// (prerequisite, dependent). Rules apply only when both are confirmed.
pub(crate) const RULES: &[(i64, i64)] = &[(75, 430)];

pub(crate) struct Prerequisite<'a> {
    pub name: &'a str,
    pub target: Level,
    pub cleared: bool,
}

pub(crate) struct Step<'a> {
    pub entry: &'a Entry,
    pub target: Level,
    pub dependencies: Vec<Prerequisite<'a>>,
    pub cleared: bool,
    pub ready: bool,
    pub study_complete: bool,
    pub proficiency_met: bool,
}

pub(crate) struct Plan<'a> {
    pub steps: Vec<Step<'a>>,
    pub next: Option<&'a str>,
    pub cleared: usize,
}

fn ordered<'a>(
    mut pending: Vec<&'a Entry>,
    rules: &[(i64, i64)],
) -> Result<Vec<&'a Entry>, &'static str> {
    pending.sort_by_cached_key(|entry| (entry.name.to_ascii_lowercase(), entry.id));
    let mut remaining: HashSet<_> = pending.iter().map(|entry| entry.id).collect();
    let mut result = Vec::new();
    while !pending.is_empty() {
        let index = pending
            .iter()
            .position(|entry| {
                !rules
                    .iter()
                    .any(|(before, after)| *after == entry.id && remaining.contains(before))
            })
            .ok_or("Cycle in learning path prerequisites.")?;
        let entry = pending.remove(index);
        remaining.remove(&entry.id);
        result.push(entry);
    }
    Ok(result)
}

pub(crate) fn plan<'a>(
    entries: &'a [Entry],
    rules: &[(i64, i64)],
) -> Result<Plan<'a>, &'static str> {
    let catalog: HashMap<_, _> = entries.iter().map(|entry| (entry.id, entry)).collect();
    let mut endpoints = HashSet::new();
    for &(before, after) in rules {
        endpoints.extend([before, after]);
    }
    let graph = endpoints
        .iter()
        .map(|id| {
            catalog
                .get(id)
                .copied()
                .ok_or("Unknown prerequisite skill.")
        })
        .collect::<Result<Vec<_>, _>>()?;
    ordered(graph, rules)?;

    let active = entries
        .iter()
        .filter(|entry| entry.required.is_some())
        .collect();
    let mut steps = Vec::new();
    let mut cleared = 0;
    let mut next = None;
    for entry in ordered(active, rules)? {
        let Some(target) = entry.required else {
            continue;
        };
        let dependencies: Vec<_> = steps
            .iter()
            .filter_map(|step: &Step| {
                rules
                    .contains(&(step.entry.id, entry.id))
                    .then_some(Prerequisite {
                        name: &step.entry.name,
                        target: step.target,
                        cleared: step.cleared,
                    })
            })
            .collect();
        let proficiency_met = entry.assessment(&target) == Assessment::Satisfied;
        let study_complete = entry.studied >= Some(target);
        let done = proficiency_met || study_complete;
        let ready = !done && dependencies.iter().all(|dependency| dependency.cleared);
        if done {
            cleared += 1;
        }
        if ready && next.is_none() {
            next = Some(entry.name.as_str());
        }
        steps.push(Step {
            entry,
            target,
            dependencies,
            cleared: done,
            ready,
            study_complete,
            proficiency_met,
        });
    }
    Ok(Plan {
        steps,
        next,
        cleared,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: i64, name: &str) -> Entry {
        Entry {
            id,
            name: name.into(),
            parent_id: None,
            known: None,
            required: Some(Level::Intermediate),
            dismissed: false,
            studied: None,
        }
    }

    #[test]
    fn stable_topological_order_handles_independent_and_multiple_prerequisites() {
        let mut rows = vec![row(3, "Alpha"), row(2, "B"), row(1, "b"), row(4, "Delta")];
        for _ in 0..2 {
            let path = plan(&rows, &[(2, 3), (1, 3)]).unwrap();
            assert_eq!(
                path.steps
                    .iter()
                    .map(|step| step.entry.id)
                    .collect::<Vec<_>>(),
                [1, 2, 3, 4]
            );
            assert!(!path.steps[2].ready);
            assert!(path.steps[3].ready);
            rows.reverse();
        }
        rows.iter_mut().find(|r| r.id == 1).unwrap().known = Some(Level::Expert);
        rows.iter_mut().find(|r| r.id == 2).unwrap().studied = Some(Level::Intermediate);
        assert_eq!(plan(&rows, &[(2, 3), (1, 3)]).unwrap().next, Some("Alpha"));
    }

    #[test]
    fn empty_path_and_inactive_rules_are_validated() {
        let mut rows = vec![row(1, "A"), row(2, "B")];
        rows[0].required = None;
        rows[1].required = None;
        assert_eq!(plan(&rows, &[(1, 2)]).unwrap().next, None);
        assert!(plan(&rows, &[(1, 2), (2, 1)]).is_err());
        assert!(plan(&rows, &[(1, 99)]).is_err());
        rows[1].required = Some(Level::Beginner);
        assert_eq!(plan(&rows, &[(1, 2)]).unwrap().next, Some("B"));
    }
}
