use std::path::PathBuf;

use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Siamscape {
    /// The SQLite file shared by accounts and the world.
    #[env("SIAMSCAPE_ACCOUNTS_DB")]
    pub database: Option<String>,

    /// Offer the shared "Play test account" shortcut.
    #[env("SIAMSCAPE_TEST_ACCOUNT", default = false)]
    pub test_account: bool,

    /// The world's TCP address.
    #[env("SIAMSCAPE_BIND", default = "127.0.0.1:7777")]
    pub bind: String,

    /// Let the preview gateway request a world restart over stdin.
    #[env("SIAMSCAPE_PREVIEW_CONTROL", default = false)]
    pub preview_control: bool,
}

impl Siamscape {
    pub fn database_path(&self) -> PathBuf {
        database_path(self.database.clone())
    }
}

pub fn database_path(configured: Option<String>) -> PathBuf {
    configured
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/world.sqlite")))
}
