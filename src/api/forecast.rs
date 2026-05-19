use axum::Json;
use crate::models::{RawForecast, SettledForecast};
use crate::services::clearing::apply_clearing_matrix;

// Endpoint called by the frontend to get processed clearing data
pub async fn get_cleared_forecast() -> Json<Vec<SettledForecast>> {
    println!("Fetching raw data from the ML engine...");
    let raw_data = mock_ml_model_api();
    
    // Process raw data through the clearing matrix business logic
    let settled_data = apply_clearing_matrix(raw_data);

    Json(settled_data)
}

// Mock function simulating the ML API until the real endpoint is ready
fn mock_ml_model_api() -> Vec<RawForecast> {
    vec![
        RawForecast {
            date: "2026-05-22".to_string(), // Friday
            account_id: "bnp_paribas".to_string(),
            currency: "EUR".to_string(),
            total_inflow: 500_000.0,
            total_outflow: 0.0,
        },
    ]
}