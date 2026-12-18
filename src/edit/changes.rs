use super::{conflicts, warnings::warnings};

/// The difference between the saved options and the wanted ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    /// Whether the options that stay are in a different order.
    pub reordered: bool,
    pub warnings: Vec<String>,
}

impl Changes {
    pub fn between(saved: &[String], wanted: &[String]) -> Self {
        let missing_from = |from: &[String], other: &[String]| -> Vec<String> {
            from.iter()
                .filter(|o| !other.contains(o))
                .cloned()
                .collect()
        };
        let added = missing_from(wanted, saved);
        let removed = missing_from(saved, wanted);

        let reordered = !saved
            .iter()
            .filter(|o| wanted.contains(o))
            .eq(wanted.iter().filter(|o| saved.contains(o)));

        let mut warnings = warnings(&added, &removed, wanted);
        warnings.extend(conflicts(wanted).into_iter().map(|c| c.problem));
        Self {
            added,
            removed,
            reordered,
            warnings,
        }
    }
}
