use std::collections::{BTreeMap, HashMap};
use crate::models::{DailyBalance, RebalanceRecommendation, RiskAlert, RiskReport, SettledForecast};

pub fn calculate_risk(forecasts: Vec<SettledForecast>, mut account_balances: HashMap<String, f64>) -> RiskReport {
    let mut daily_flows: BTreeMap<String, HashMap<String, f64>> = BTreeMap::new();

    for f in &forecasts {
        let net = f.total_inflow - f.total_outflow;
        let date_entry = daily_flows.entry(f.settled_date.clone()).or_insert_with(HashMap::new);
        *date_entry.entry(f.account_id.clone()).or_insert(0.0) += net;
    }

    let mut balances = Vec::new();
    let mut alerts = Vec::new();
    let mut recommendations = Vec::new();

    for (date, flows) in daily_flows {
        for (account_id, net_flow) in &flows {
            let balance = account_balances.entry(account_id.clone()).or_insert(0.0);
            *balance += net_flow;
        }

        for (account_id, &balance) in &account_balances {
            balances.push(DailyBalance {
                date: date.clone(),
                account_id: account_id.clone(),
                balance,
            });

            if balance < 0.0 {
                let deficit = balance.abs();
                alerts.push(RiskAlert {
                    date: date.clone(),
                    account_id: account_id.clone(),
                    deficit,
                    message: "CASH_GAP_DETECTED: Account balance dropped below zero!".to_string(),
                });

                let mut donor_found = false;
                for (donor_id, &donor_balance) in &account_balances {
                    if donor_id != account_id && donor_balance > deficit {
                        recommendations.push(RebalanceRecommendation {
                            from_account: donor_id.clone(),
                            to_account: account_id.clone(),
                            amount: deficit,
                            date: date.clone(),
                            reason: format!("Auto-cover deficit on {}", account_id),
                        });
                        donor_found = true;
                        break;
                    }
                }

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