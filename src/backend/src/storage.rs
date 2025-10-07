use candid::Principal;
use ic_cdk::storage::{stable_restore, stable_save};
use ic_cdk::{caller, init, post_upgrade, pre_upgrade, println, update};
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};
use std::cell::RefCell;

use crate::types::UserBalance;

// const ADMIN_PRINCIPAL: &str = "mgxur-7e22f-jfivc-k7fnr-mcjv3-5o2xz-mmmu5-l5lpq-g5aob-dgs7a-oae";
const ADMIN_PRINCIPAL: Principal = Principal::anonymous();

type Memory = VirtualMemory<DefaultMemoryImpl>;

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static USER_BALANCES: RefCell<StableBTreeMap<Principal, UserBalance, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0)))
        )
    );

    static STRIPE_API_SECRET: RefCell<String> = RefCell::new(String::new());
    static STRIPE_WEBHOOK_SECRET: RefCell<String> = RefCell::new(String::new());
    static PAYPAL_WEBHOOK_SECRET: RefCell<String> = RefCell::new(String::new());
}

#[init]
fn init() {
    println!("Stripe backend canister initialized");
}

#[pre_upgrade]
fn pre_upgrade() {
    let stripe_api_secret = STRIPE_API_SECRET.with(|s| s.borrow().clone());
    let stripe_webhook_secret = STRIPE_WEBHOOK_SECRET.with(|s| s.borrow().clone());
    let paypal_webhook_secret = PAYPAL_WEBHOOK_SECRET.with(|s| s.borrow().clone());
    stable_save((
        stripe_api_secret,
        stripe_webhook_secret,
        paypal_webhook_secret,
    ))
    .expect("Failed to save secrets to stable memory");
    println!("Pre-upgrade: Saved state to stable memory");
}

#[post_upgrade]
fn post_upgrade() {
    let (stripe_api_secret, stripe_webhook_secret, paypal_webhook_secret): (
        String,
        String,
        String,
    ) = stable_restore().unwrap_or_default();

    STRIPE_API_SECRET.with(|s| {
        *s.borrow_mut() = stripe_api_secret;
    });

    STRIPE_WEBHOOK_SECRET.with(|s| {
        *s.borrow_mut() = stripe_webhook_secret;
    });

    PAYPAL_WEBHOOK_SECRET.with(|s| {
        *s.borrow_mut() = paypal_webhook_secret;
    });

    println!("Post-upgrade: Restored state from stable memory");
}

pub fn get_user_balance(user: &Principal) -> UserBalance {
    USER_BALANCES.with(|balances| {
        let balances = balances.borrow();
        balances.get(user).unwrap_or_default()
    })
}

pub fn update_user_balance<F>(user: &Principal, updater: F) -> UserBalance
where
    F: FnOnce(&mut UserBalance),
{
    USER_BALANCES.with(|balances| {
        let mut balances = balances.borrow_mut();
        let mut user_balance = balances.get(user).unwrap_or_default();
        updater(&mut user_balance);
        user_balance.last_updated = ic_cdk::api::time();
        balances.insert(*user, user_balance.clone());
        user_balance
    })
}

pub fn get_stripe_api_secret() -> String {
    STRIPE_API_SECRET.with(|secret| secret.borrow().clone())
}

#[ic_cdk::query]
pub fn get_stripe_api_secret_info() -> String {
    let secret = get_stripe_api_secret();
    if secret.is_empty() {
        "API secret is not configured (empty)".to_string()
    } else {
        format!(
            "API secret is configured (length: {} characters, starts with: {})",
            secret.len(),
            secret.chars().take(8).collect::<String>()
        )
    }
}

#[update]
pub fn update_stripe_api_secret(new_secret: String) -> Result<String, String> {
    if caller() != ADMIN_PRINCIPAL {
        return Err("Unauthorized: Only admin can update Stripe API secret".to_string());
    }

    STRIPE_API_SECRET.with(|secret| {
        *secret.borrow_mut() = new_secret;
    });

    Ok("Stripe API secret updated successfully".to_string())
}

pub fn get_stripe_webhook_secret() -> String {
    STRIPE_WEBHOOK_SECRET.with(|secret| secret.borrow().clone())
}

#[ic_cdk::query]
pub fn get_stripe_webhook_secret_info() -> String {
    let secret = get_stripe_webhook_secret();
    if secret.is_empty() {
        "Stripe webhook secret is not configured (empty)".to_string()
    } else {
        format!(
            "Stripe webhook secret is configured (length: {} characters, starts with: {})",
            secret.len(),
            secret.chars().take(8).collect::<String>()
        )
    }
}

#[update]
pub fn update_stripe_webhook_secret(new_secret: String) -> Result<String, String> {
    if caller() != ADMIN_PRINCIPAL {
        return Err("Unauthorized: Only admin can update Stripe webhook secret".to_string());
    }

    STRIPE_WEBHOOK_SECRET.with(|secret| {
        *secret.borrow_mut() = new_secret;
    });

    Ok("Stripe webhook secret updated successfully".to_string())
}

pub fn get_paypal_webhook_secret() -> String {
    PAYPAL_WEBHOOK_SECRET.with(|secret| secret.borrow().clone())
}

#[ic_cdk::query]
pub fn get_paypal_webhook_secret_info() -> String {
    let secret = get_paypal_webhook_secret();
    if secret.is_empty() {
        "PayPal webhook secret is not configured (empty)".to_string()
    } else {
        format!(
            "PayPal webhook secret is configured (length: {} characters, starts with: {})",
            secret.len(),
            secret.chars().take(8).collect::<String>()
        )
    }
}

#[update]
pub fn update_paypal_webhook_secret(new_secret: String) -> Result<String, String> {
    if caller() != ADMIN_PRINCIPAL {
        return Err("Unauthorized: Only admin can update PayPal webhook secret".to_string());
    }

    PAYPAL_WEBHOOK_SECRET.with(|secret| {
        *secret.borrow_mut() = new_secret;
    });

    Ok("PayPal webhook secret updated successfully".to_string())
}
