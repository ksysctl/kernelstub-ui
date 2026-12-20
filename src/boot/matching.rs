/// Pairs each entry of `a` with an equal entry of `b`, one to one.
/// Entries that keep their order are paired first, then the rest in order.
pub fn matching(a: &[String], b: &[String]) -> Vec<Option<usize>> {
    let mut pairs = vec![None; a.len()];
    let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    for (i, pair) in pairs.iter_mut().enumerate().take(prefix) {
        *pair = Some(i);
    }
    for k in 1..=suffix {
        pairs[a.len() - k] = Some(b.len() - k);
    }

    let (x, y) = (&a[prefix..a.len() - suffix], &b[prefix..b.len() - suffix]);
    // lcs[i][j] is the longest common subsequence of x[i..] and y[j..].
    let mut lcs = vec![vec![0usize; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            lcs[i][j] = if x[i] == y[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < x.len() && j < y.len() {
        if x[i] == y[j] {
            pairs[prefix + i] = Some(prefix + j);
            i += 1;
            j += 1;
        } else if lcs[i + 1][j] >= lcs[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }

    let mut used = vec![false; b.len()];
    pairs.iter().flatten().for_each(|&j| used[j] = true);
    for (i, pair) in pairs.iter_mut().enumerate() {
        if pair.is_none()
            && let Some(j) = (0..b.len()).find(|&j| !used[j] && b[j] == a[i])
        {
            used[j] = true;
            *pair = Some(j);
        }
    }
    pairs
}

/// Whether the paired entries are in a different order.
pub fn reordered(pairs: &[Option<usize>]) -> bool {
    let paired: Vec<_> = pairs.iter().flatten().collect();
    paired.windows(2).any(|w| w[0] >= w[1])
}
