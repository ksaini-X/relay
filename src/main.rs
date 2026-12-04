use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let tcp = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    let router: Router = Router::new().route("/", get(check));
    axum::serve(tcp, router).await.unwrap();
}

async fn check() -> String {
    "Kartik".to_string()
}
