use serde::{Deserialize, Serialize};

// Обертка для ответа от Python-сервера
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonResponse {
    pub status: String,
    pub data: Vec<RawForecast>,
}

// Данные, которые приходят от Python-модели друга
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RawForecast {
    pub date: String,
    pub account_id: String,
    pub currency: String,
    pub is_bank_closed: i32,
    pub predicted_inflow: f64,
    pub predicted_outflow: f64,
}

// Данные после Матрицы Клиринга
#[derive(Debug, Serialize)]
pub struct SettledForecast {
    pub original_date: String,
    pub settled_date: String,
    pub account_id: String,
    pub currency: String,
    pub total_inflow: f64,
    pub total_outflow: f64,
}

// Контракт для перевода (Этап 5)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub transaction_id: String,
    pub account_id: String,
    pub bank_name: String,
    pub amount: f64,
    pub currency: String,
    pub status: String,
}

// Отчет после перевода денег
#[derive(Debug, Serialize)]
pub struct LiquidityReport {
    pub status: String,
    pub message: String,
    pub auto_rebalance_triggered: bool,
    pub funds_moved: f64,
}

// Баланс на каждый день
#[derive(Debug, Serialize)]
pub struct DailyBalance {
    pub date: String,
    pub account_id: String,
    pub balance: f64,
}

// Алерт о кассовом разрыве (Этап 3)
#[derive(Debug, Serialize)]
pub struct RiskAlert {
    pub date: String,
    pub account_id: String,
    pub deficit: f64,
    pub message: String,
}

// Рекомендация Оптимизатора откуда и куда перевести (Этап 4)
#[derive(Debug, Serialize)]
pub struct RebalanceRecommendation {
    pub from_account: String,
    pub to_account: String,
    pub amount: f64,
    pub date: String,
    pub reason: String,
}

// Итоговый JSON, который уходит на фронтенд
#[derive(Debug, Serialize)]
pub struct RiskReport {
    pub settled_forecasts: Vec<SettledForecast>,
    pub balances: Vec<DailyBalance>,
    pub alerts: Vec<RiskAlert>,
    pub recommendations: Vec<RebalanceRecommendation>,
}