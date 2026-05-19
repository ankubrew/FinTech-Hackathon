use axum::Json;
use std::collections::HashMap;
use crate::models::{RawForecast, RiskReport};
use crate::services::clearing::apply_clearing_matrix;
use crate::services::risk::calculate_risk;

// Endpoint ACCEPTS a JSON payload, processes clearing, and runs risk & optimization
pub async fn process_forecast(Json(raw_data): Json<Vec<RawForecast>>) -> Json<RiskReport> {
    println!("Received raw forecast payload. Processing pipeline...");
    
    // Stage 2: Apply clearing matrix (shift dates)
    let settled_data = apply_clearing_matrix(raw_data);

    // Stage 3 & 4: Setup isolated starting balances for the accounts
    let mut initial_balances = HashMap::new();
    initial_balances.insert("bnp_paribas".to_string(), 200_000.0);
    initial_balances.insert("jpmorgan_chase".to_string(), 1_000_000.0);
    
    // Run the risk engine with isolated accounts
    let final_report = calculate_risk(settled_data, initial_balances);

    Json(final_report)
}