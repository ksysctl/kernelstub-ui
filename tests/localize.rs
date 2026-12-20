use i18n_embed::I18nAssets;
use kernelstub_ui::fl;
use kernelstub_ui::localize::{loader, select, select_in};
use std::borrow::Cow;
use std::fs;

/// Catalogs made here instead of shipped: English with two messages, and a language with one.
struct Catalogs;

impl I18nAssets for Catalogs {
    fn get_files(&self, path: &str) -> Vec<Cow<'_, [u8]>> {
        let text = match path {
            "en/kernelstub_ui.ftl" => "a = English a\nb = Hello { $name }\n",
            "xx/kernelstub_ui.ftl" => "a = Xx a\n",
            _ => return Vec::new(),
        };
        vec![Cow::Borrowed(text.as_bytes())]
    }

    fn filenames_iter(&self) -> Box<dyn Iterator<Item = String> + '_> {
        Box::new(
            ["en/kernelstub_ui.ftl", "xx/kernelstub_ui.ftl"]
                .map(String::from)
                .into_iter(),
        )
    }
}

#[test]
fn a_missing_message_falls_back_to_english() {
    let loader = loader(&Catalogs);
    select_in(&loader, &Catalogs, &["xx".parse().unwrap()]);
    assert_eq!(loader.get("a"), "Xx a");
    let name = [("name", "quiet".into())].into();
    assert_eq!(loader.get_args_concrete("b", name), "Hello quiet");
}

#[test]
fn an_unknown_language_stays_english() {
    let loader = loader(&Catalogs);
    select_in(&loader, &Catalogs, &["zz".parse().unwrap()]);
    assert_eq!(loader.get("a"), "English a");
    select(&["zz".parse().unwrap(), "yy-YY".parse().unwrap()]);
    assert_eq!(fl!("button-add"), "Add");
    select(&[]);
    assert_eq!(fl!("button-add"), "Add");
}

#[test]
fn counts_follow_the_plural_rules() {
    assert_eq!(fl!("delete-title", count = 0), "Delete 0 backups?");
    assert_eq!(fl!("delete-title", count = 1), "Delete this backup?");
    assert_eq!(fl!("delete-title", count = 2), "Delete 2 backups?");
}

#[test]
fn arguments_are_not_wrapped_in_invisible_marks() {
    let loader = loader(&Catalogs);
    assert_eq!(
        loader.get_args_concrete("b", [("name", "quiet".into())].into()),
        "Hello quiet"
    );
    assert_eq!(
        fl!("check-duplicate", option = "quiet"),
        "quiet is already in the list."
    );
    assert!(
        !fl!("move-up-name", option = "quiet", position = 1, count = 3)
            .contains(['\u{2068}', '\u{2069}'])
    );
}

// Every id used in the source is checked when compiling, because fl! reads the English catalog.
#[test]
fn every_message_in_the_catalog_is_used() {
    let catalog = fs::read_to_string("i18n/en/kernelstub_ui.ftl").unwrap();
    let mut source = String::new();
    let mut folders = vec!["src".into()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                source.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }
    let ids = catalog
        .lines()
        .filter(|l| !l.starts_with([' ', '#']))
        .filter_map(|l| l.split_once(" =").map(|(id, _)| id));
    let unused: Vec<_> = ids
        .filter(|id| !source.contains(&format!("\"{id}\"")))
        .collect();
    assert!(unused.is_empty(), "unused messages: {unused:?}");
}
