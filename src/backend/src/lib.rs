use ic_cdk::{
    export_candid,
    management_canister::{HttpRequestResult, TransformArgs},
};
mod http;
mod paypal;
mod queries;
mod storage;
mod stripe;
mod swap;
mod types;
mod webhook;

use types::{HttpRequest, HttpResponse, UserBalance};

// Export Candid interface
export_candid!();
