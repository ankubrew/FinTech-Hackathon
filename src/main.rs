mod models;
mod api;
mod services;

use axum::{routing::post, Router};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new()
        // Эндпоинт для Этапов 1-4 (принимает CSV, дергает Питон, считает клиринг и риск)
        .route("/api/forecast/clearing", post(api::forecast::process_forecast))
        // Эндпоинт для Этапа 5 (исполнение перевода с дашборда)
        .route("/api/transaction", post(api::rebalance::execute_transfer)); 

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("CORE RUST ENGINE STARTED ON http://localhost:3000");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}