use axum::{Router, routing::get};
use reqwest::Client;
use std::{io, net::SocketAddr};
use tokio::net::TcpListener;

pub struct Relayer {
    listen_addr: SocketAddr,
    upstreams: Vec<String>,
}

#[derive(Clone)]
struct AppState {
    upstreams: Vec<String>,
    client: Client,
}
impl Relayer {
    pub fn new(listen_addr: SocketAddr) -> Self {
        Self {
            listen_addr,
            upstreams: Vec::new(),
        }
    }

    pub fn add_upstream(&mut self, upstream: String) {
        self.upstreams.push(upstream);
    }

    pub fn add_upstreams(&mut self, upstreams: Vec<String>) {
        self.upstreams.extend(upstreams);
    }

    pub async fn health() -> String {
        "health".to_string()
    }
    pub async fn metric() -> String {
        "metric".to_string()
    }

    pub async fn run(&self) -> io::Result<()> {
        let tcp_listener = TcpListener::bind(self.listen_addr).await?;
        let client = Client::new();
        let app_state = AppState {
            client,
            upstreams: self.upstreams.clone(),
        };
        let router: Router = Router::new()
            .with_state(app_state)
            .route("/_relay/metrics", get(Self::metric))
            .route("/_relay/health", get(Self::health));

        axum::serve(tcp_listener, router).await
    }
}
