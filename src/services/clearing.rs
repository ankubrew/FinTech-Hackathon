use chrono::{Datelike, Duration, NaiveDate, Weekday};
use crate::models::{RawForecast, SettledForecast};

// Applies the clearing matrix to calculate the actual settlement dates
pub fn apply_clearing_matrix(raw_data: Vec<RawForecast>) -> Vec<SettledForecast> {
    let mut settled_data = Vec::new();

    for record in raw_data {
        let original_date = NaiveDate::parse_from_str(&record.date, "%Y-%m-%d")
            .expect("Failed to parse date format");

        // Determine delay days based on currency and payment system rules
        let delay_days = match record.currency.as_str() {
            "EUR" => 1, // SEPA transfers typically take 1 business day
            "USD" => 3, // SWIFT transfers take up to 3 business days
            _ => 2,     // Default fallback delay
        };

        let settled_date = add_business_days(original_date, delay_days);

        settled_data.push(SettledForecast {
            original_date: record.date,
            settled_date: settled_date.format("%Y-%m-%d").to_string(),
            account_id: record.account_id,
            currency: record.currency,
            // БЕРЕМ НОВЫЕ ПОЛЯ ОТ ML-МОДЕЛИ:
            total_inflow: record.predicted_inflow,
            total_outflow: record.predicted_outflow,
        });
    }
    settled_data
}

// Helper function to calculate delivery dates by skipping weekends
fn add_business_days(start_date: NaiveDate, days_to_add: u32) -> NaiveDate {
    let mut current_date = start_date;
    let mut days_added = 0;

    while days_added < days_to_add {
        current_date += Duration::days(1);
        // Only count valid business days (skip Saturday and Sunday)
        if current_date.weekday() != Weekday::Sat && current_date.weekday() != Weekday::Sun {
            days_added += 1;
        }
    }
    current_date
}