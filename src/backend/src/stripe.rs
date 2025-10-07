//1. IMPORT IC MANAGEMENT CANISTER
//This includes all methods and types needed
use ic_cdk::{
    api::{canister_self, debug_print, msg_caller},
    management_canister::{
        http_request, HttpHeader, HttpMethod, HttpRequestArgs, HttpRequestResult, TransformArgs,
        TransformContext, TransformFunc,
    },
};
// use serde_json::json;

use crate::storage::get_stripe_webhook_secret;
use ic_cdk::management_canister::raw_rand;

// Generate a random 32-character idempotency key
async fn generate_idempotency_key() -> String {
    let random_bytes = raw_rand().await.unwrap();
    hex::encode(&random_bytes[0..16]) // 16 bytes = 32 hex chars
}

//Update method using the HTTPS outcalls feature
#[ic_cdk::update]
async fn create_session(amount_in_cents: u64) -> String {
    debug_print("Creating session debug_print");

    // Generate random idempotency key
    let idempotency_key = generate_idempotency_key().await;
    debug_print(format!("Generated idempotency key: {}", idempotency_key));

    let stripe_secret = get_stripe_webhook_secret();
    // 2.1 Setup the URL
    let url = "https://api.stripe.com/v1/payment_links";

    // 2.2 prepare headers for the system http_request call
    let request_headers = vec![
        // HttpHeader {
        //     name: "User-Agent".to_string(),
        //     value: "demo_HTTP_POST_canister".to_string(),
        // },
        // //For the purposes of this exercise, Idempotency-Key" is hard coded, but in practice
        // //it should be generated via code and unique to each POST request. Common to create helper methods for this
        HttpHeader {
            name: "Idempotency-Key".to_string(),
            value: idempotency_key.clone(),
        },
        HttpHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", stripe_secret),
        },
        HttpHeader {
            name: "Content-Type".to_string(),
            value: "application/x-www-form-urlencoded".to_string(),
        },
    ];

    //HttpRequestArgs has the following types:
    // pub struct HttpRequestArgs{
    //     pub url: String,
    //     pub max_response_bytes: Option<u64>,
    //     pub method: HttpMethod,
    //     pub headers: Vec<HttpHeader>,
    //     pub body: Option<Vec<u8>>,
    //     pub transform: Option<TransformContext>,
    // }
    //see: https://docs.rs/ic-cdk/latest/ic_cdk/management_canister/struct.HttpRequestArgs.html

    //Where "HttpMethod" has structure:
    // pub enum HttpMethod {
    //     GET,
    //     POST,
    //     HEAD,
    // }
    //See: https://docs.rs/ic-cdk/latest/ic_cdk/management_canister/enum.HttpMethod.html

    //Since the body in HTTP request has type Option<Vec<u8>> it needs to look something like this: Some(vec![104, 101, 108, 108, 111]) ("hello" in ASCII)
    //where the vector of u8s are the UTF. In order to send JSON via POST we do the following:
    //1. Declare a JSON string to send
    //2. Convert that JSON string to array of UTF8 (u8)
    //3. Wrap that array in an optional

    // let json_body = json!(
    //     {
    //         "mode": "payment",
    //         "line_items": [{
    //             "price_data": {
    //                 "currency": "usd",
    //                 "product_data": {
    //                     "name": "Account Deposit"
    //                 },
    //                 "unit_amount": 100
    //             },
    //             "quantity": 1
    //         }],
    //         "success_url": "https://yourapp.com/deposit-success",
    //         "cancel_url": "https://yourapp.com/deposit-cancel",
    //         "client_reference_id": get_caller_text()
    //     }
    // );
    // let request_body: Option<Vec<u8>> = Some(serde_json::to_vec(&json_body).unwrap());

    let params = [
        // Line item fields (flattened for form encoding)
        ("line_items[0][price_data][currency]", "usd".to_string()),
        (
            "line_items[0][price_data][product_data][name]",
            "Account Deposit".to_string(),
        ),
        (
            "line_items[0][price_data][unit_amount]",
            amount_in_cents.to_string(),
        ),
        ("line_items[0][quantity]", "1".to_string()),
        ("after_completion[type]", "redirect".to_string()),
        (
            "after_completion[redirect][url]",
            "http://localhost:8080/?success".to_string(),
        ),
        // Metadata for tracking - this will be on the payment link
        ("metadata[user_id]", msg_caller().to_text()),
        // Payment intent metadata - this should flow to the payment intent
        (
            "payment_intent_data[metadata][user_id]",
            msg_caller().to_text(),
        ),
        // Make link single-use only
        ("restrictions[completed_sessions][limit]", "1".to_string()),
    ];

    let body_string = params
        .iter()
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");

    let request_body: Option<Vec<u8>> = Some(body_string.into_bytes());

    // Base request configuration
    let base_request = HttpRequestArgs {
        url: url.to_string(),
        max_response_bytes: Some(10000), // ~10KB to cover response + headers with buffer
        method: HttpMethod::POST,
        headers: request_headers.clone(),
        body: request_body.clone(),
        transform: None, // Will be overridden
    };

    // First request with transform
    let request_with_transform = HttpRequestArgs {
        transform: Some(TransformContext {
            function: TransformFunc::new(canister_self(), "transform".to_string()),
            context: vec![],
        }),
        ..base_request.clone()
    };

    // Second request with different transform
    let request_with_second_transform = HttpRequestArgs {
        transform: Some(TransformContext {
            function: TransformFunc::new(canister_self(), "transform_second".to_string()),
            context: vec![],
        }),
        ..base_request.clone()
    };

    //3. MAKE HTTPS REQUEST AND WAIT FOR RESPONSE

    //Note: in Rust, `http_request()` already sends the cycles needed
    //so no need for explicit Cycles.add() as in Motoko
    match http_request(&request_with_transform).await {
        //4. DECODE AND RETURN THE RESPONSE

        //See: https://docs.rs/ic-cdk/latest/ic_cdk/management_canister/struct.HttpRequestResult.html
        Ok(_response) => {
            //if successful, `HttpRequestResult` has this structure:
            // pub struct HttpRequestResult{
            //     pub status: Nat,
            //     pub headers: Vec<HttpHeader>,
            //     pub body: Vec<u8>,
            // }

            debug_print("First request (with transform) succeeded");

            // Second request with second transform to get actual response
            match http_request(&request_with_second_transform).await {
                Ok(actual_response) => {
                    debug_print("Second request (with transform) succeeded");
                    //We need to decode that Vec<u8> that is the body into readable text.
                    //To do this, we:
                    //  1. Call `String::from_utf8()` on response.body
                    let str_body = String::from_utf8(actual_response.body)
                        .expect("Response is not UTF-8 encoded.");
                    debug_print(format!("Full response: {:?}", str_body));

                    // Extract URL from Stripe payment link response
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&str_body) {
                        if let Some(url) = json.get("url").and_then(|u| u.as_str()) {
                            debug_print(format!("Extracted URL: {}", url));
                            url.to_string()
                        } else {
                            debug_print("No URL found in response");
                            "Error: No URL found in payment link response".to_string()
                        }
                    } else {
                        debug_print("Failed to parse JSON response");
                        "Error: Failed to parse payment link response".to_string()
                    }

                    // //The API response will looks like this:
                    // // Hello Grogu

                    // //Return the body as a string and end the method
                    // let result: String = format!(
                    //     "{}. See more info of the request sent at: {}/inspect",
                    //     str_body, url
                    // );
                    // result
                }
                Err(error) => {
                    debug_print(format!("Second request failed: {}", error));
                    error.to_string()
                }
            }
        }
        Err(error) => {
            debug_print(format!("First Request failed: {}", error));
            //Return the error as a string and end the method
            error.to_string()
        }
    }
}

#[ic_cdk::query]
fn transform(_raw: TransformArgs) -> HttpRequestResult {
    // Normalize ALL responses to identical format for consensus
    // Return empty body as requested
    HttpRequestResult {
        status: 200u8.into(),
        body: vec![], // Empty body
        headers: vec![],
        ..Default::default()
    }
}

// Second transform function - returns actual status and body
#[ic_cdk::query]
fn transform_second(raw: TransformArgs) -> HttpRequestResult {
    HttpRequestResult {
        status: raw.response.status, // Keep actual status
        body: raw.response.body,     // Return actual body
        headers: vec![],             // Empty headers
        ..Default::default()
    }
}
