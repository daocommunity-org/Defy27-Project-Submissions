//! SeaORM PostgreSQL connection pool initialization.

use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

/// Connects to PostgreSQL using SeaORM and prints a startup confirmation message.
pub async fn connect_db(database_url: &str) -> DatabaseConnection {
    let mut opt = ConnectOptions::new(database_url);

    opt.max_connections(10)
        .min_connections(2)
        .connect_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300));

    let db = Database::connect(opt)
        .await
        .expect("failed to connect to database");

    println!("Database connected successfully");
    db
}
