//! Texts in the language of the desktop. English is used for any language or message that is missing.

mod loader;

pub use loader::{LANGUAGE_LOADER, Localizations, desktop, loader, select, select_in};

/// The text of a message, with `name = value` arguments if it has placeholders.
/// The message id is checked against the English catalog when compiling.
#[macro_export]
macro_rules! fl {
    ($message_id:literal) => {
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id)
    };
    ($message_id:literal, $($args:tt)*) => {
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id, $($args)*)
    };
}
