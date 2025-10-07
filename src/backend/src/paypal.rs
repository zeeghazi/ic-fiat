use crate::storage::{get_paypal_webhook_secret, update_user_balance};
use crate::types::HttpRequest;
use candid::Principal;
use hmac::{Hmac, Mac};
use ic_cdk::println;
use serde_json::Value;
use sha2::Sha256;

// PayPal webhook signature verification
pub fn verify_paypal_webhook_signature(
    request: &HttpRequest,
    payload: &[u8],
) -> Result<(), String> {
    // Extract PayPal webhook headers
    let webhook_id = extract_header(request, "paypal-transmission-id")
        .ok_or_else(|| "Missing PayPal-Transmission-Id header".to_string())?;

    let cert_id = extract_header(request, "paypal-cert-id")
        .ok_or_else(|| "Missing PayPal-Cert-Id header".to_string())?;

    let signature = extract_header(request, "paypal-transmission-sig")
        .ok_or_else(|| "Missing PayPal-Transmission-Sig header".to_string())?;

    let timestamp = extract_header(request, "paypal-transmission-time")
        .ok_or_else(|| "Missing PayPal-Transmission-Time header".to_string())?;

    println!("PayPal webhook verification:");
    println!("  Transmission ID: {}", webhook_id);
    println!("  Cert ID: {}", cert_id);
    println!("  Timestamp: {}", timestamp);
    println!("  Signature: {}", signature);

    // Get webhook secret
    let webhook_secret = get_paypal_webhook_secret();

    // Create the message to verify
    let crc32 = crc32_checksum(payload);
    let message = format!("{}|{}|{}|{}", webhook_id, timestamp, cert_id, crc32);

    println!("Verification message: {}", message);

    // Compute HMAC-SHA256 signature
    let computed_signature = compute_paypal_signature(&message, &webhook_secret)?;

    println!("Computed signature: {}", computed_signature);

    // Compare signatures
    if computed_signature == signature {
        println!("PayPal webhook signature verified successfully");
        Ok(())
    } else {
        println!("PayPal webhook signature verification failed");
        println!("Expected: {}", signature);
        println!("Computed: {}", computed_signature);
        Err("PayPal webhook signature verification failed".to_string())
    }
}

// Handle PayPal payment completion
pub fn handle_paypal_payment_completed(webhook_data: &Value) -> Result<(), String> {
    println!("Processing PayPal payment completed event");

    // PayPal webhook structure for PAYMENT.CAPTURE.COMPLETED
    let resource = &webhook_data["resource"];
    let amount_value = resource["amount"]["value"].as_str().unwrap_or("0");
    let currency = resource["amount"]["currency_code"]
        .as_str()
        .unwrap_or("USD");
    let capture_id = resource["id"].as_str().unwrap_or("");
    let custom_id = resource["custom_id"].as_str().unwrap_or("");

    println!("PayPal payment details:");
    println!("  Amount: {} {}", amount_value, currency);
    println!("  Capture ID: {}", capture_id);
    println!("  Custom ID (User): {}", custom_id);

    // Convert amount to cents
    let amount_cents = (amount_value.parse::<f64>().unwrap_or(0.0) * 100.0) as u64;

    if !custom_id.is_empty() {
        match Principal::from_text(custom_id) {
            Ok(user_principal) => {
                println!("Updating balance for user: {}", user_principal.to_text());

                let updated_balance = update_user_balance(&user_principal, |balance| {
                    balance.balance += amount_cents;
                    balance.total_deposits += amount_cents;
                    balance.deposit_count += 1;
                });

                println!(
                    "Balance updated: ${:.2}",
                    updated_balance.balance as f64 / 100.0
                );

                Ok(())
            }
            Err(e) => {
                println!("Invalid Principal in custom_id: {}", e);
                Err(format!("Invalid user reference: {}", e))
            }
        }
    } else {
        println!("PayPal payment completed but no custom_id (user_id) provided");
        Err("No user ID provided in PayPal payment".to_string())
    }
}

// Helper functions
fn extract_header(request: &HttpRequest, header_name: &str) -> Option<String> {
    for (name, value) in &request.headers {
        if name.to_lowercase() == header_name.to_lowercase() {
            return Some(value.clone());
        }
    }
    None
}

fn compute_paypal_signature(message: &str, secret: &str) -> Result<String, String> {
    type HmacSha256 = Hmac<Sha256>;

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| format!("Invalid HMAC key: {}", e))?;

    mac.update(message.as_bytes());
    let result = mac.finalize();
    let signature = base64::encode(result.into_bytes());

    Ok(signature)
}

// Simple CRC32 implementation for PayPal webhook verification
fn crc32_checksum(data: &[u8]) -> u32 {
    const CRC32_TABLE: [u32; 256] = generate_crc32_table();

    let mut crc = 0xFFFFFFFFu32;
    for &byte in data {
        let table_index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[table_index];
    }
    crc ^ 0xFFFFFFFF
}

const fn generate_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;

    while i < 256 {
        let mut crc = i as u32;
        let mut j = 0;

        while j < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
            j += 1;
        }

        table[i] = crc;
        i += 1;
    }

    table
}
