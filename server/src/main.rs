mod routes;

mod config;

use axum::{
    Router,
    extract::State,
    http::{HeaderValue, Method, header},
};
use std::{net::SocketAddr, sync::Arc};
use tokio::{net::TcpListener, sync::Mutex};
use tower_http::cors::CorsLayer;

use config::Config;
use routes::parent::routes;

#[derive(Debug, Clone)]
struct AppState {
    db: String,
}

impl AppState {
    fn new() -> Self {
        Self {
            db: "example_db".to_string(),
        }
    }
}

type AppStateType = Arc<Mutex<AppState>>;
type ArgState = State<AppStateType>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();

    let config = Config::new();
    let state = Arc::new(Mutex::new(AppState::new()));

    let app = Router::new()
        .nest("/api", routes())
        .with_state(state)
        .layer(cors_layer());

    let addr = SocketAddr::from(([127, 0, 0, 1], config.server_port));
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("Server listening on {}", addr);

    // Run the server
    axum::serve(listener, app).await?;
    Ok(())
}

fn cors_layer() -> CorsLayer {
    let origins = vec![
        "http://kubernetes.docker.internal.:8080"
            .parse::<HeaderValue>()
            .unwrap(),
        "http://127.0.0.1:8080".parse::<HeaderValue>().unwrap(),
        "http://localhost.:8080".parse::<HeaderValue>().unwrap(),
        "http://[::1]:8080".parse::<HeaderValue>().unwrap(),
    ];
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(true)
}
