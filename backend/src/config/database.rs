use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

use super::siamscape;

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let path = siamscape::database_path(env.get("SIAMSCAPE_ACCOUNTS_DB"));

    // The world server writes to the same file from its own threads, so wait for its locks...
    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new(format!(
                "sqlite://{}?mode=rwc&journal_mode=wal&busy_timeout=2500&foreign_keys=true",
                path.display()
            )),
        )
        .apply_env(env);

    database
}
