use axum::{
    Router,
    body::{Body, to_bytes},
    extract::{Request, State},
    response::Response,
    routing::get,
};
use reqwest::{
    Client, StatusCode,
    header::{CONNECTION, HOST, TRANSFER_ENCODING},
};
use std::{format, io, net::SocketAddr};
use tokio::net::TcpListener;

pub struct Relayer {
    listen_addr: SocketAddr,
    upstreams: Vec<String>,
}

#[derive(Clone)]
pub struct AppState {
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
            .route("/_relay/metrics", get(Self::metric))
            .route("/_relay/health", get(Self::health))
            .fallback(Self::proxy_handler)
            .with_state(app_state);

        axum::serve(tcp_listener, router).await
    }

    pub async fn proxy_handler(
        State(state): State<AppState>,
        request: Request<Body>,
    ) -> Result<Response, (StatusCode, String)> {
        let upstream = state.upstreams.first().ok_or((
            StatusCode::SERVICE_UNAVAILABLE,
            "No configured upstream".to_string(),
        ))?;
        let (parts, body) = request.into_parts();
        let url = parts
            .uri
            .path_and_query()
            .map(|p| p.as_str())
            .unwrap_or("/");
        let target_url = format!("{}{}", upstream.trim_end_matches('/'), url);
        let body = to_bytes(body, 10 * 1024 * 1024)
            .await
            .map_err(|e| (StatusCode::PAYLOAD_TOO_LARGE, e.to_string()))?;

        let mut headers = parts.headers;
        headers.remove(HOST);

        let upstream_response = state
            .client
            .request(parts.method, target_url)
            .headers(headers)
            .body(body)
            .send()
            .await
            .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

        let status = upstream_response.status();
        let mut response_headers = upstream_response.headers().clone();
        response_headers.remove(CONNECTION);
        response_headers.remove(TRANSFER_ENCODING);

        let response_body = upstream_response
            .bytes()
            .await
            .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

        let mut response = Response::builder().status(status);
        *response.headers_mut().unwrap() = response_headers;

        Ok(response.body(Body::from(response_body)).unwrap())
    }
}
