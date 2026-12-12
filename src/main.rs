use project_submission::routes::create_router;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = create_router();
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    
    axum::serve(listener, app).await.unwrap();
}


