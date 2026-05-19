mod models;
mod api;
mod services;

// Changed to `post` here
use axum::{routing::post, Router}; 
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new()
        // Changed route to POST and updated the function name
        .route("/api/forecast/clearing", post(api::forecast::process_forecast));

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("CORE RUST ENGINE STARTED ON http://localhost:3000");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}