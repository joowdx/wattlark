use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new(
                "sqlite://data/wattlark.db?mode=rwc&journal_mode=wal&synchronous=normal",
            ),
        )
        .apply_env(env);

    database
}
