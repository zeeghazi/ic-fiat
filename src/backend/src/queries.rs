use candid::Principal;
use ic_cdk::api::msg_caller;
use ic_cdk::{query, update};

use crate::storage::{get_user_balance, update_user_balance};
use crate::types::UserBalance;

#[query]
fn get_balance() -> Result<UserBalance, String> {
    let caller = msg_caller();
    if caller == Principal::anonymous() {
        return Err("Authentication required".to_string());
    }
    Ok(get_user_balance(&caller))
}

#[query]
fn health() -> String {
    "OK".to_string()
}

#[update]
fn set_user_balance(principal_text: String, balance_cents: u64) -> Result<String, String> {
    let target_principal = Principal::from_text(&principal_text)
        .map_err(|e| format!("Invalid principal: {}", e))?;

    update_user_balance(&target_principal, |balance| {
        balance.balance = balance_cents;
    });

    Ok(format!(
        "Successfully set balance for {} to ${:.2}",
        principal_text,
        balance_cents as f64 / 100.0
    ))
}
