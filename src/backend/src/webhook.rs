use crate::http::{
    create_error_response, create_success_response, handle_get_info, handle_method_not_allowed,
    handle_preflight, handle_upgrade_to_update, parse_json_body,
};
use crate::paypal::{handle_paypal_payment_completed, verify_paypal_webhook_signature};
use crate::storage::update_user_balance;
use crate::types::{HttpRequest, HttpResponse};
use candid::Principal;
use ic_cdk::{api::debug_print, query, update};
use serde_json::Value;

// =============================================================================
// HTTP GATEWAY HANDLERS
// =============================================================================

#[query]
fn http_request(request: HttpRequest) -> HttpResponse {
    debug_print(format!(
        "Request received: {} {}",
        request.method, request.url
    ));

    match request.method.as_str() {
        "OPTIONS" => handle_preflight(),
        "GET" => handle_get_request(&request),
        "POST" => handle_upgrade_to_update(),
        _ => handle_method_not_allowed(&request.method, "GET, POST, OPTIONS"),
    }
}

#[update]
fn http_request_update(request: HttpRequest) -> HttpResponse {
    debug_print(format!("POST request received: {}", request.url));
    debug_print(format!("Headers: {:?}", request.headers));

    match request.method.as_str() {
        "POST" => handle_post_request(&request),
        _ => handle_method_not_allowed(&request.method, "POST"),
    }
}

// =============================================================================
// PRIVATE HELPER FUNCTIONS
// =============================================================================

fn handle_get_request(request: &HttpRequest) -> HttpResponse {
    // Parse URL path for routing
    let url_parts: Vec<&str> = request.url.split('?').collect();
    let path = url_parts[0];

    match path {
        "/" => handle_get_info(),
        "/health" => create_success_response("Service is healthy", None),
        _ => create_error_response(404, "Endpoint not found", Some("NOT_FOUND")),
    }
}

fn handle_post_request(request: &HttpRequest) -> HttpResponse {
    // Parse URL path for webhook routing
    let url_parts: Vec<&str> = request.url.split('?').collect();
    let path = url_parts[0];

    match path {
        "/stripe-webhook" => handle_stripe_webhook(request),
        "/paypal-webhook" => handle_paypal_webhook(request),
        "/" => {
            // Default behavior for generic POST requests
            match parse_json_body(request) {
                Ok(json_value) => create_success_response(
                    "JSON data received and logged to console successfully",
                    Some(serde_json::json!({
                        "received_data": json_value,
                    })),
                ),
                Err(error_msg) => create_error_response(400, &error_msg, Some("INVALID_JSON")),
            }
        }
        _ => create_error_response(404, "Webhook endpoint not found", Some("NOT_FOUND")),
    }
}

fn handle_paypal_webhook(request: &HttpRequest) -> HttpResponse {
    println!("PayPal webhook received");
    println!("Request Headers: {:#?}", request.headers);

    // First, verify the webhook signature using the raw body
    if let Err(verification_error) = verify_paypal_webhook_signature(request, &request.body) {
        println!(
            "PayPal webhook signature verification failed: {}",
            verification_error
        );
        return create_error_response(
            401,
            "PayPal webhook signature verification failed",
            Some("UNAUTHORIZED"),
        );
    }

    // Only proceed if signature verification passes
    match parse_json_body(request) {
        Ok(webhook_data) => {
            println!("PayPal webhook data: {:#}", webhook_data);

            // Get the event type
            let event_type = webhook_data["event_type"].as_str().unwrap_or("");
            println!("PayPal event type: {}", event_type);

            match event_type {
                "PAYMENT.CAPTURE.COMPLETED" => {
                    match handle_paypal_payment_completed(&webhook_data) {
                        Ok(()) => create_success_response(
                            "PayPal payment processed successfully",
                            Some(serde_json::json!({
                                "event_type": event_type,
                                "status": "processed"
                            })),
                        ),
                        Err(error) => {
                            println!("Failed to process PayPal payment: {}", error);
                            create_error_response(
                                400,
                                &format!("Failed to process payment: {}", error),
                                Some("PAYMENT_PROCESSING_ERROR"),
                            )
                        }
                    }
                }
                _ => {
                    println!("Unhandled PayPal webhook event type: {}", event_type);
                    create_success_response("PayPal webhook received but not processed", None)
                }
            }
        }
        Err(error_msg) => {
            println!("Failed to parse PayPal webhook JSON: {}", error_msg);
            create_error_response(400, &error_msg, Some("INVALID_WEBHOOK_JSON"))
        }
    }
}

fn handle_stripe_webhook(request: &HttpRequest) -> HttpResponse {
    debug_print("Stripe webhook received".to_string());

    match parse_json_body(request) {
        Ok(webhook_data) => {
            debug_print(format!("Webhook data: {:#}", webhook_data));

            // Get the event type
            let event_type = webhook_data["type"].as_str().unwrap_or("");
            debug_print(format!("Stripe event type: {}", event_type));

            match event_type {
                "checkout.session.completed" => handle_checkout_session_completed(&webhook_data),
                "payment_intent.succeeded" => handle_payment_intent_succeeded(&webhook_data),
                _ => {
                    debug_print(format!("Unhandled webhook event type: {}", event_type));
                    create_success_response("Webhook received but not processed", None)
                }
            }
        }
        Err(error_msg) => {
            debug_print(format!("Failed to parse webhook JSON: {}", error_msg));
            create_error_response(400, &error_msg, Some("INVALID_WEBHOOK_JSON"))
        }
    }
}

fn handle_checkout_session_completed(webhook_data: &Value) -> HttpResponse {
    debug_print("Processing checkout.session.completed event".to_string());

    let data = &webhook_data["data"]["object"];
    let amount_total = data["amount_total"].as_u64().unwrap_or(0);
    let client_reference_id = data["client_reference_id"].as_str().unwrap_or("");
    let payment_status = data["payment_status"].as_str().unwrap_or("");

    debug_print(format!(
        "Amount: {} cents, User: {}, Status: {}",
        amount_total, client_reference_id, payment_status
    ));

    if payment_status == "paid" && !client_reference_id.is_empty() {
        match Principal::from_text(client_reference_id) {
            Ok(user_principal) => {
                debug_print(format!(
                    "Updating balance for user: {}",
                    user_principal.to_text()
                ));

                let updated_balance = update_user_balance(&user_principal, |balance| {
                    balance.balance += amount_total;
                    balance.total_deposits += amount_total;
                    balance.deposit_count += 1;
                });

                debug_print(format!(
                    "Balance updated: ${:.2}",
                    updated_balance.balance as f64 / 100.0
                ));

                create_success_response(
                    "Checkout session processed successfully",
                    Some(serde_json::json!({
                        "user": user_principal.to_text(),
                        "amount_deposited": amount_total,
                        "new_balance": updated_balance.balance,
                    })),
                )
            }
            Err(e) => {
                debug_print(format!("Invalid Principal in client_reference_id: {}", e));
                create_error_response(
                    400,
                    "Invalid user reference",
                    Some("INVALID_USER_REFERENCE"),
                )
            }
        }
    } else {
        debug_print("Checkout session not paid or missing user reference".to_string());
        create_success_response("Checkout session received but not processed", None)
    }
}

fn handle_payment_intent_succeeded(webhook_data: &Value) -> HttpResponse {
    debug_print("Processing payment_intent.succeeded event".to_string());

    let data = &webhook_data["data"]["object"];
    let amount = data["amount"].as_u64().unwrap_or(0);
    let payment_intent_id = data["id"].as_str().unwrap_or("");
    let metadata = &data["metadata"];
    let user_id = metadata["user_id"].as_str().unwrap_or("");

    debug_print(format!(
        "Amount: {} cents, Payment Intent: {}, User: {}",
        amount, payment_intent_id, user_id
    ));

    if !user_id.is_empty() {
        match Principal::from_text(user_id) {
            Ok(user_principal) => {
                debug_print(format!(
                    "Updating balance for user: {}",
                    user_principal.to_text()
                ));

                let updated_balance = update_user_balance(&user_principal, |balance| {
                    balance.balance += amount;
                    balance.total_deposits += amount;
                    balance.deposit_count += 1;
                });

                debug_print(format!(
                    "Balance updated: ${:.2}",
                    updated_balance.balance as f64 / 100.0
                ));

                create_success_response(
                    "Payment intent processed successfully",
                    Some(serde_json::json!({
                        "user": user_principal.to_text(),
                        "payment_intent_id": payment_intent_id,
                        "amount_deposited": amount,
                        "new_balance": updated_balance.balance,
                    })),
                )
            }
            Err(e) => {
                debug_print(format!("Invalid Principal in user_id: {}", e));
                create_error_response(
                    400,
                    "Invalid user reference",
                    Some("INVALID_USER_REFERENCE"),
                )
            }
        }
    } else {
        debug_print("Payment intent succeeded but no user_id in metadata".to_string());
        create_success_response("Payment intent received but not processed", None)
    }
}
