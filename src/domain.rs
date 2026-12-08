use std::{collections::HashMap, io};

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub(crate) struct Skill {
    pub id: u32,
    pub name: String,
    pub parent_id: Option<u32>,
}

pub(crate) struct Goal {
    pub title: &'static str,
    pub required: &'static [u32],
}

pub(crate) const FASTAPI: Goal = Goal {
    title: "Build a FastAPI service",
    required: &[75, 430],
};

pub(crate) type Catalog = HashMap<u32, Skill>;

pub(crate) fn load_catalog(source: &str) -> io::Result<Catalog> {
    let skills: Vec<Skill> = serde_json::from_str(source)?;
    let mut catalog = Catalog::new();
    for skill in skills {
        if skill.name.trim().is_empty() || catalog.insert(skill.id, skill).is_some() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid skill"));
        }
    }
    for skill in catalog.values() {
        if skill.parent_id.is_some_and(|id| !catalog.contains_key(&id)) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "unknown parent"));
        }
    }
    Ok(catalog)
}

pub(crate) fn missing_skills<'a>(required: &'a [Skill], known: &[u32]) -> Vec<&'a Skill> {
    required
        .iter()
        .filter(|skill| !known.contains(&skill.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goal_order_is_preserved_and_parents_are_optional() {
        let mut catalog = load_catalog(include_str!("../data/skills.json")).unwrap();
        let required = [catalog.remove(&430).unwrap(), catalog.remove(&92).unwrap()];
        let missing = missing_skills(&required, &[75, 75]);
        assert_eq!(
            missing.iter().map(|skill| skill.id).collect::<Vec<_>>(),
            [430, 92]
        );
        assert!(missing_skills(&required, &[92, 430]).is_empty());
    }

    #[test]
    fn rejects_duplicate_ids_and_dangling_parents() {
        assert!(load_catalog(r#"[{"id":1,"name":"A"},{"id":1,"name":"B"}]"#).is_err());
        assert!(load_catalog(r#"[{"id":1,"name":"A","parent_id":2}]"#).is_err());
    }
}
