use std::string::String;

use bluetooth_manager_webui::{bt, handlers};

use axum::routing::get;
use axum::Router;

const HOST_KEY: &str = "HOST";
const DEFAULT_HOST: &str = "0.0.0.0";
const PORT_KEY: &str = "PORT";
const DEFAULT_PORT: &str = "8080";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let bind_address = {
        let host = std::env::var(HOST_KEY).unwrap_or(String::from(DEFAULT_HOST));
        let port = std::env::var(PORT_KEY).unwrap_or(String::from(DEFAULT_PORT));

        [host, port].join(":")
    };

    let manager = bt::Manager::new().await?;

    let router = Router::new()
        .route("/health", get(handlers::health))
        .route("/scan", get(handlers::scan))
        .route("/scan/poll", get(handlers::scan_poll))
        .with_state(manager)
        ;

    let listener = tokio::net::TcpListener::bind(&bind_address).await?;
    println!("Created a listener at {bind_address}");


    axum::serve(listener, router).await
}
