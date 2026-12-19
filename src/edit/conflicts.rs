use super::warnings::name;

/// Options where only the last value given counts.
pub(super) const LAST_WINS: [&str; 6] = [
    "loglevel",
    "mem_sleep_default",
    "mitigations",
    "nvidia_drm.modeset",
    "resume",
    "systemd.show_status",
];

/// Options that work against each other, so one of them seems to do nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub problem: String,
    /// Missing when it is not clear which option is meant to stay.
    pub fix: Option<Fix>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub label: String,
    /// The complete list of options once fixed.
    pub options: Vec<String>,
}

/// Finds conflicts in `options`, which must be in order.
pub fn conflicts(options: &[String]) -> Vec<Conflict> {
    let mut found = Vec::new();
    let last = |key: &str| options.iter().rposition(|o| name(o) == key);
    let without = |unwanted: &dyn Fn(usize, &String) -> bool| -> Vec<String> {
        let kept = options.iter().enumerate();
        kept.filter(|(i, o)| !unwanted(*i, o))
            .map(|(_, o)| o.clone())
            .collect()
    };
    let mut add = |problem: String, fix: Option<(String, Vec<String>)>| {
        let fix = fix.map(|(label, options)| Fix { label, options });
        found.push(Conflict { problem, fix });
    };

    for key in LAST_WINS {
        if options.iter().filter(|o| name(o) == key).count() > 1
            && let Some(kept) = last(key)
        {
            let fixed = without(&|i, o| name(o) == key && i != kept);
            let kept = &options[kept];
            add(
                format!("{key} is set more than once. Only the last one, {kept}, is used."),
                Some((format!("Keep only {kept}"), fixed)),
            );
        }
    }

    if let Some(quiet) = options.iter().rposition(|o| o == "quiet") {
        if let Some(status) = last("systemd.show_status").map(|i| &options[i])
            && is_on(status)
        {
            add(
                format!("{status} keeps service messages on screen, even with quiet."),
                Some((
                    format!("Remove {status}"),
                    without(&|_, o| name(o) == "systemd.show_status" && is_on(o)),
                )),
            );
        }
        // quiet itself sets the level to 4.
        if let Some(level) = last("loglevel")
            && level < quiet
            && options[level] != "loglevel=4"
        {
            let option = &options[level];
            let mut fixed = options.to_vec();
            let moved = fixed.remove(level);
            fixed.insert(quiet, moved);
            add(
                format!("{option} has no effect, because quiet comes after it and replaces it."),
                Some((format!("Move {option} after quiet"), fixed)),
            );
        }
        if options.iter().any(|o| o == "debug") {
            add(
                "debug shows more startup messages, while quiet hides them.".into(),
                Some(("Remove debug".into(), without(&|_, o| o == "debug"))),
            );
        }
    }

    if options.iter().any(|o| o == "nomodeset")
        && let Some(nvidia) = last("nvidia_drm.modeset").map(|i| &options[i])
        && is_on(nvidia)
    {
        add(
            format!("nomodeset asks for basic graphics only, which works against {nvidia}."),
            None,
        );
    }
    found
}

/// Whether a yes-or-no option is turned on. Having no value also means yes.
fn is_on(option: &str) -> bool {
    option.split_once('=').is_none_or(|(_, value)| {
        ["1", "y", "yes", "t", "true", "on"].contains(&value.to_ascii_lowercase().as_str())
    })
}
