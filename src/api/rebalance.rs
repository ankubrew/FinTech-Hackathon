use axum::Json;
use crate::models::{LiquidityReport, Transaction};
use std::time::Duration;
use tokio::time::sleep;

pub async fn execute_transfer(Json(payload): Json<Transaction>) -> Json<LiquidityReport> {
    println!("FRONTEND TRIGGERED REBALANCE!");
    println!("Initiating API call to {} for account {}...", payload.bank_name, payload.account_id);
    
    // Имитируем сетевую задержку (будто обращаемся к банковскому шлюзу SWIFT/SEPA)
    sleep(Duration::from_millis(1500)).await;

    // В реальном финтехе здесь был бы вызов к API реального банка
    let success_message = format!(
        "SUCCESS: Automatically moved {} {} via {} to cover the projected cash gap.",
        payload.amount, payload.currency, payload.bank_name
    );

    println!("{}", success_message);

    let report = LiquidityReport {
        status: "SETTLED".to_string(),
        message: success_message,
        auto_rebalance_triggered: true,
        funds_moved: payload.amount,
    };

    Json(report)
}