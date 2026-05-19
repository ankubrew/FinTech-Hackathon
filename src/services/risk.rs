use std::collections::{BTreeMap, HashMap};
use crate::models::{DailyBalance, RebalanceRecommendation, RiskAlert, RiskReport, SettledForecast};

// Simulates isolated account balances over time, detects gaps, and optimizes liquidity
pub fn calculate_risk(forecasts: Vec<SettledForecast>, mut account_balances: HashMap<String, f64>) -> RiskReport {
    // Group flows by Date, then by Account ID
    let mut daily_flows: BTreeMap<String, HashMap<String, f64>> = BTreeMap::new();

    for f in &forecasts {
        let net = f.total_inflow - f.total_outflow;
        let date_entry = daily_flows.entry(f.settled_date.clone()).or_insert_with(HashMap::new);
        *date_entry.entry(f.account_id.clone()).or_insert(0.0) += net;
    }

    let mut balances = Vec::new();
    let mut alerts = Vec::new();
    let mut recommendations = Vec::new();

    // Iterate through the timeline day by day
    for (date, flows) in daily_flows {
        
        // 1. Apply net flows to the specific accounts for this day
        for (account_id, net_flow) in &flows {
            let balance = account_balances.entry(account_id.clone()).or_insert(0.0);
            *balance += net_flow;
        }

        // 2. Snapshot balances and run the Risk Engine
        for (account_id, &balance) in &account_balances {
            balances.push(DailyBalance {
                date: date.clone(),
                account_id: account_id.clone(),
                balance,
            });

            // 3. Trigger alert if an isolated account drops below zero
            if balance < 0.0 {
                let deficit = balance.abs();
                alerts.push(RiskAlert {
                    date: date.clone(),
                    account_id: account_id.clone(),
                    deficit,
                    message: "CASH_GAP_DETECTED: Account balance dropped below zero!".to_string(),
                });

                // STAGE 4: OPTIMIZER (Search for a donor account with surplus liquidity)
                let mut donor_found = false;
                for (donor_id, &donor_balance) in &account_balances {
                    // If another account has enough money to cover the deficit
                    if donor_id != account_id && donor_balance > deficit {
                        recommendations.push(RebalanceRecommendation {
                            from_account: donor_id.clone(),
                            to_account: account_id.clone(),
                            amount: deficit,
                            date: date.clone(),
                            reason: format!("Auto-cover deficit on {}", account_id),
                        });
                        donor_found = true;
                        break; // Stop searching once we found a donor
                    }
                }

                // If no account has enough money to save the failing account
                if !donor_found {
                    alerts.push(RiskAlert {
                        date: date.clone(),
                        account_id: account_id.clone(),
                        deficit,
                        message: "CRITICAL: No internal liquidity available to cover this gap!".to_string(),
                    });
                }
            }
        }
    }

    RiskReport {
        settled_forecasts: forecasts,
        balances,
        alerts,
        recommendations,
    }
}