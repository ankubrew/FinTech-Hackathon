use serde::{Deserialize, Serialize};

// Raw forecast data received from the ML engine
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RawForecast {
    pub date: String,
    pub account_id: String,
    pub currency: String,
    pub total_inflow: f64,
    pub total_outflow: f64,
}

// Settled forecast data after processing through the Clearing Matrix
#[derive(Debug, Serialize)]
pub struct SettledForecast {
    pub original_date: String,
    pub settled_date: String,
    pub account_id: String,
    pub currency: String,
    pub total_inflow: f64,
    pub total_outflow: f64,
}

// Transaction contract for the final money transfer (Stage 5)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub transaction_id: String,
    pub account_id: String,
    pub bank_name: String,
    pub amount: f64,
    pub currency: String,
    pub status: String,
}

// Liquidity report sent back to the frontend after executing a transfer
#[derive(Debug, Serialize)]
pub struct LiquidityReport {
    pub status: String,
    pub message: String,
    pub auto_rebalance_triggered: bool,
    pub funds_moved: f64,
}