use axum::{extract::Multipart, Json, http::StatusCode};
use std::collections::HashMap;
use crate::models::{PythonResponse, RiskReport};
use crate::services::clearing::apply_clearing_matrix;
use crate::services::risk::calculate_risk;

pub async fn process_forecast(mut multipart: Multipart) -> Result<Json<RiskReport>, (StatusCode, String)> {
    println!("\n--- NEW REQUEST STARTED ---");
    println!("Frontend uploaded a CSV file. Extracting...");

    let mut file_bytes = Vec::new();
    let mut file_name = String::new();

    // 1. Читаем все поля, которые пришли от Thunder Client
    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let name = field.name().unwrap_or("unnamed_field").to_string();
        println!(">> Found form field: '{}'", name); // ДЕБАГ: Смотрим, как называется поле

        if name == "file" {
            file_name = field.file_name().unwrap_or("data.csv").to_string();
            file_bytes = field.bytes().await.unwrap().to_vec();
            println!(">> Successfully read file '{}' ({} bytes)", file_name, file_bytes.len());
        }
    }

    if file_bytes.is_empty() {
        println!("ERROR: Rust did not receive any file bytes!");
        return Err((StatusCode::BAD_REQUEST, "No file uploaded. Check Thunder Client setup.".to_string()));
    }

    println!("File extracted. Sending to Python ML Microservice (localhost:8000)...");

    let client = reqwest::Client::new();
    let part = reqwest::multipart::Part::bytes(file_bytes)
        .file_name(file_name)
        .mime_str("text/csv")
        .unwrap();
    let form = reqwest::multipart::Form::new().part("file", part);

    // 2. Отправляем на Питон (изменил на localhost)
    let python_res = client.post("http://localhost:8000/predict")
        .multipart(form)
        .send()
        .await
        .map_err(|e| {
            println!("ERROR: Failed to connect to Python: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to connect to Python: {}", e))
        })?;

    println!(">> Python responded with HTTP status: {}", python_res.status());

    // 3. Проверяем, не выплюнул ли Питон ошибку (например 422 Unprocessable Entity)
    if !python_res.status().is_success() {
        let err_text = python_res.text().await.unwrap_or("Unknown error".to_string());
        println!("ERROR: Python returned error: {}", err_text);
        return Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Python error: {}", err_text)));
    }

    let py_data: PythonResponse = python_res.json()
        .await
        .map_err(|e| {
            println!("ERROR: Failed to parse Python JSON: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to parse Python JSON: {}", e))
        })?;

    println!("Received ML forecast successfully. Running Rust Pipeline (Clearing & Risk)...");

    let settled_data = apply_clearing_matrix(py_data.data);

    let mut initial_balances = HashMap::new();
    initial_balances.insert("bnp_paribas".to_string(), 200_000.0);
    initial_balances.insert("jpmorgan_chase".to_string(), 1_000_000.0);
    
    let final_report = calculate_risk(settled_data, initial_balances);

    println!("Pipeline finished! Sending Risk Report to Frontend.");
    println!("--- REQUEST COMPLETED ---\n");
    Ok(Json(final_report))
}