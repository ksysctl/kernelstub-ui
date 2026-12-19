use crate::boot::matching;

/// One line of the options list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub option: String,
    /// Position in the saved options, if it is one of them.
    pub saved: Option<usize>,
    /// Position in the wanted options, or none if it is being removed.
    pub wanted: Option<usize>,
}

/// The wanted options in order, with removed ones back where they were saved.
pub fn rows(saved: &[String], wanted: &[String]) -> Vec<Row> {
    let pairs = matching(saved, wanted);
    let mut rows: Vec<Row> = wanted
        .iter()
        .enumerate()
        .map(|(j, option)| Row {
            option: option.clone(),
            saved: pairs.iter().position(|p| *p == Some(j)),
            wanted: Some(j),
        })
        .collect();
    for (i, option) in saved
        .iter()
        .enumerate()
        .filter(|(i, _)| pairs[*i].is_none())
    {
        let at = (0..i)
            .rev()
            .find_map(|k| rows.iter().position(|r| r.saved == Some(k)))
            .map_or(0, |at| at + 1);
        let row = Row {
            option: option.clone(),
            saved: Some(i),
            wanted: None,
        };
        rows.insert(at, row);
    }
    rows
}

/// Puts a removed option back, after the saved option before it that is still wanted.
/// Does nothing if the position is not a removed option.
pub fn put_back(position: usize, saved: &[String], wanted: &[String]) -> Vec<String> {
    let pairs = matching(saved, wanted);
    let mut wanted = wanted.to_vec();
    if pairs.get(position) == Some(&None) {
        let at = pairs[..position]
            .iter()
            .rev()
            .find_map(|p| *p)
            .map_or(0, |j| j + 1);
        wanted.insert(at, saved[position].clone());
    }
    wanted
}
