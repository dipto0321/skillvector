use super::*;
use crate::analysis::{Entry, Level};

fn entry(
    id: i64,
    name: &str,
    parent_id: Option<i64>,
    known: Option<Level>,
    required: Option<Level>,
    studied: Option<Level>,
) -> Entry {
    Entry {
        id,
        name: name.into(),
        parent_id,
        known,
        required,
        studied,
        dismissed: false,
    }
}

#[test]
fn map_distinguishes_prerequisite_and_taxonomy_edges() {
    let entries = vec![
        entry(75, "Python", None, None, Some(Level::Intermediate), None),
        entry(
            430,
            "FastAPI",
            Some(75),
            None,
            Some(Level::Intermediate),
            None,
        ),
    ];
    let path = plan(&entries, RULES).unwrap();
    let map = relationship_map(&entries, &path);

    assert_eq!(map.nodes.len(), 2);
    assert_eq!(map.text.len(), 2);
    assert_eq!(map.omitted, 0);
    assert!(
        map.edges
            .iter()
            .any(|edge| edge.kind == "prerequisite" && edge.description.contains("Python"))
    );
    assert!(
        map.edges
            .iter()
            .any(|edge| edge.kind == "taxonomy" && edge.description.contains("broader"))
    );
}

#[test]
fn study_credit_does_not_become_recorded_proficiency() {
    let entries = vec![entry(
        75,
        "Python",
        None,
        Some(Level::Beginner),
        Some(Level::Intermediate),
        Some(Level::Intermediate),
    )];
    let path = plan(&entries, &[]).unwrap();
    let map = relationship_map(&entries, &path);
    let node = &map.nodes[0];

    assert_eq!(node.status, Assessment::Insufficient);
    assert_eq!(node.milestone_class, "cleared");
    assert_eq!(node.studied, Some(Level::Intermediate));
    assert!(map.text[0].contains("Study completed at Intermediate"));
}

#[test]
fn map_caps_larger_requirement_sets_but_keeps_full_text() {
    let entries: Vec<_> = (1..=10)
        .map(|id| {
            entry(
                id,
                &format!("Synthetic {id}"),
                None,
                None,
                Some(Level::Beginner),
                None,
            )
        })
        .collect();
    let path = plan(&entries, &[]).unwrap();
    let map = relationship_map(&entries, &path);

    assert_eq!(map.nodes.len(), 8);
    assert_eq!(map.text.len(), 10);
    assert_eq!(map.omitted, 2);
    assert!(map.edges.is_empty());
}
