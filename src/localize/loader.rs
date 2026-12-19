use i18n_embed::fluent::FluentLanguageLoader;
use i18n_embed::unic_langid::LanguageIdentifier;
use i18n_embed::{DesktopLanguageRequester, I18nAssets, LanguageLoader};
use rust_embed::RustEmbed;
use std::sync::LazyLock;

/// The catalogs in `i18n/`, which are part of the program.
#[derive(RustEmbed)]
#[folder = "i18n/"]
pub struct Localizations;

/// English until `select` or `desktop` is called.
pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> =
    LazyLock::new(|| loader(&Localizations));

fn english() -> LanguageIdentifier {
    "en".parse().expect("en is a language")
}

/// A loader with English from `assets` as the fallback.
pub fn loader(assets: &dyn I18nAssets) -> FluentLanguageLoader {
    let loader = FluentLanguageLoader::new("kernelstub_ui", english());
    // The English catalog is checked when compiling, so this only fails for broken test assets.
    let _ = loader.load_languages(assets, &[english()]);
    // Otherwise invisible marks would surround option names and paths.
    loader.set_use_isolating(false);
    loader
}

/// Uses the first of `languages` that has a catalog. Never fails: English stays as it was.
pub fn select(languages: &[LanguageIdentifier]) {
    select_in(&LANGUAGE_LOADER, &Localizations, languages);
}

/// Like `select`, for any loader and catalogs.
pub fn select_in(
    loader: &FluentLanguageLoader,
    assets: &dyn I18nAssets,
    languages: &[LanguageIdentifier],
) {
    // Picks the closest available languages, with English last.
    if i18n_embed::select(loader, assets, languages).is_err() {
        let _ = loader.load_languages(assets, &[english()]);
    }
    loader.set_use_isolating(false);
}

/// Uses the language of the desktop. Call it once, when starting.
pub fn desktop() {
    select(&DesktopLanguageRequester::requested_languages());
}
