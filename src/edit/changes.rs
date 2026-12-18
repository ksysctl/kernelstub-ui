use super::warnings::warnings;

/// The difference between the saved options and the wanted ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<String>,
    pub removed: Vec<String>,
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

        let warnings = warnings(&added, &removed, wanted);
        Self {
            added,
            removed,
            warnings,
        }
    }
}
