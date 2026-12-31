use project_submission::config::Config;
use project_submission::middleware::http::shutdown_signal;
use project_submission::migrations::{Migrator, MigratorTrait};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use project_submission::utils::db::connect_db;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let config = Config::from_env();
    let db = connect_db(&config.database_url).await;
    Migrator::up(&db, None)
        .await
        .expect("failed to run database migrations");
    let addr = format!("{}:{}", config.host, config.port);
    let state = AppState::new(db, config);

    let app = create_router(state);
    let listener = TcpListener::bind(&addr).await.unwrap();

    println!("Server listening on http://{}", addr);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}
