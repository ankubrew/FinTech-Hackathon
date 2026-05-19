mod models;
mod api;
mod services;

use axum::{routing::{get, post}, Router};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    // Router configuration with attached API endpoints
    let app = Router::new()
        .route("/api/forecast/clearing", get(api::forecast::get_cleared_forecast));
        // Uncomment this route after migrating Stage 5 transaction logic
        // .route("/api/transaction", post(api::rebalance::process_transaction)); 

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("CORE RUST ENGINE STARTED ON http://localhost:3000");

    // Bind server to the specified port and start listening for requests
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}