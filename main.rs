use axum::{
    routing::post,
    Json, Router,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

// CONTRACT 1: Incoming transaction payload structure
#[derive(Debug, Serialize, Deserialize, Clone)]
struct Transaction {
    transaction_id: String,
    account_id: String,
    bank_name: String,
    direction: String,
    amount: f64,
    currency: String,
    status: String,
}

// Response payload that our Rust backend will send back to the system/frontend
#[derive(Debug, Serialize)]
struct LiquidityReport {
    status: String,
    message: String,
    auto_rebalance_triggered: bool,
    funds_moved: f64,
}

#[tokio::main]
async fn main() {
    // Setup router: listen for POST requests at http://localhost:3000/transaction
    let app = Router::new()
        .route("/transaction", post(process_transaction));

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("CORE RUST ENGINE STARTED ON http://localhost:3000");
    println!("Waiting for transaction stream on POST /transaction...");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// MAIN DECISION LOGIC (Core feature)
async fn process_transaction(Json(payload): Json<Transaction>) -> (StatusCode, Json<LiquidityReport>) {
    println!("Received transaction {}: {} {} via {}", 
        payload.transaction_id, payload.amount, payload.currency, payload.bank_name
    );

    let mut rebalance_triggered = false;
    let mut moved_amount = 0.0;
    let mut report_message = "Transaction successful. Liquidity is normal.".to_string();
    let mut status_code = "SAFE".to_string();

    // THREAT INTERCEPTION: Check if Deutsche Bank transaction is stuck in compliance
    if payload.bank_name == "Deutsche Bank" && payload.status == "pending_compliance" {
        println!("WARNING! Deutsche Bank froze a transfer of {} {}!", payload.amount, payload.currency);
        println!(" Algorithm detected cash gap risk. Triggering auto-rebalance...");

        rebalance_triggered = true;
        moved_amount = payload.amount; // Rescuing the system with the exact stuck amount
        status_code = "RESCUED_BY_AI".to_string();
        report_message = format!(
            "CRITICAL ALERT: Frozen funds detected at Deutsche Bank. System auto-routed {} {} from the reserve fund (USD_RESERVE) to prevent overdraft.",
            moved_amount, payload.currency
        );
    }

    let response = LiquidityReport {
        status: status_code,
        message: report_message,
        auto_rebalance_triggered: rebalance_triggered,
        funds_moved: moved_amount,
    };

    (StatusCode::OK, Json(response))
}