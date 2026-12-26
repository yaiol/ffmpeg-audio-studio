//! The window's view of the settings: the type and its rules are the engine's (the command line shares
//! them); this adds only which product's folder to read.

pub use engine::settings::{NONE_ID, RunChoice, Settings, Template, max_parallel};

pub fn load() -> Settings {
    engine::settings::load(crate::APP_NAME)
}

pub fn save(settings: &Settings) {
    engine::settings::save(crate::APP_NAME, settings);
}

pub use engine::settings::from_text;

/// The app's own folder in the user's app data.
pub fn app_dir() -> Option<std::path::PathBuf> {
    engine::settings::location(crate::APP_NAME)?.parent().map(std::path::Path::to_path_buf)
}
