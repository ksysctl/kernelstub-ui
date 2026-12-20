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

/// Pairs saved with wanted options. `removed` are saved positions the user removed: they are
/// paired last, so among equal options the chosen copy is the one left unpaired. It is only a
/// hint: a listed option that is wanted still pairs, so no option is hidden or invented.
fn pairs(saved: &[String], wanted: &[String], removed: &[usize]) -> Vec<Option<usize>> {
    let kept: Vec<usize> = (0..saved.len()).filter(|i| !removed.contains(i)).collect();
    let kept_options: Vec<String> = kept.iter().map(|&i| saved[i].clone()).collect();
    let mut pairs = vec![None; saved.len()];
    for (&i, pair) in kept.iter().zip(matching(&kept_options, wanted)) {
        pairs[i] = pair;
    }
    for i in (0..saved.len()).filter(|i| removed.contains(i)) {
        pairs[i] = (0..wanted.len()).find(|j| !pairs.contains(&Some(*j)) && wanted[*j] == saved[i]);
    }
    pairs
}

/// The wanted options in order, with removed ones back where they were saved.
pub fn rows(saved: &[String], wanted: &[String], removed: &[usize]) -> Vec<Row> {
    let pairs = pairs(saved, wanted, removed);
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
pub fn put_back(
    position: usize,
    saved: &[String],
    wanted: &[String],
    removed: &[usize],
) -> Vec<String> {
    let pairs = pairs(saved, wanted, removed);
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
