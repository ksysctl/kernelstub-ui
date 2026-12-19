use super::{conflicts, warnings::warnings};
use crate::boot::{matching, reordered};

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
        let pairs = matching(saved, wanted);
        let removed: Vec<String> = saved
            .iter()
            .zip(&pairs)
            .filter(|(_, pair)| pair.is_none())
            .map(|(o, _)| o.clone())
            .collect();
        let added = wanted
            .iter()
            .enumerate()
            .filter(|(j, _)| !pairs.contains(&Some(*j)))
            .map(|(_, o)| o.clone())
            .collect::<Vec<_>>();
        let reordered = reordered(&pairs);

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
