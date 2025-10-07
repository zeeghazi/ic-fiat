use crate::storage::{get_user_balance, update_user_balance};
use candid::{CandidType, Deserialize, Nat, Principal};
use ic_cdk::{
    api::{canister_self, debug_print, msg_caller},
    call::Call,
    management_canister::{
        http_request, HttpHeader, HttpMethod, HttpRequestArgs, TransformArgs, TransformContext,
        TransformFunc,
    },
};
use num_traits::cast::ToPrimitive;

// ICP Ledger canister ID
const ICP_LEDGER_CANISTER_ID: &str = "ryjl3-tyaaa-aaaaa-aaaba-cai"; // Same for Local and mainnet development

// Test recipient principal
const TEST_RECIPIENT: &str = "nwyan-lduvb-rau4n-76pik-uxdp5-ob7ky-5ymfx-ez6dq-dfwvd-yrvuf-cqe";

// Helper function: Send ICP to user
async fn send_icp_to_user(recipient: Principal, amount_e8s: u64) -> Result<Nat, String> {
    let to_account = Account {
        owner: recipient,
        subaccount: None,
    };

    let transfer_arg = TransferArg {
        to: to_account,
        fee: None,
        memo: None,
        from_subaccount: None,
        created_at_time: None,
        amount: Nat::from(amount_e8s),
    };

    let ledger_principal = Principal::from_text(ICP_LEDGER_CANISTER_ID)
        .map_err(|e| format!("Invalid ledger principal: {}", e))?;

    let call_result = Call::unbounded_wait(ledger_principal, "icrc1_transfer")
        .with_arg(transfer_arg)
        .await
        .map_err(|err| format!("Failed to transfer ICP: {:?}", err))?;

    let result: Result<Nat, String> = call_result
        .candid()
        .map_err(|e| format!("Failed to decode transfer result: {:?}", e))?;

    match result {
        Ok(block_index) => Ok(block_index),
        Err(error) => Err(format!("Transfer failed: {}", error)),
    }
}

// Helper function: Get ICP rate from CoinGecko
async fn fetch_icp_rate() -> Result<f64, String> {
    let url =
        "https://api.coingecko.com/api/v3/simple/price?ids=internet-computer&vs_currencies=usd";

    let request_headers = vec![HttpHeader {
        name: "User-Agent".to_string(),
        value: "Cenup-ICP-Canister/1.0".to_string(),
    }];

    let request = HttpRequestArgs {
        url: url.to_string(),
        max_response_bytes: Some(5000),
        method: HttpMethod::GET,
        headers: request_headers,
        body: None,
        transform: Some(TransformContext {
            function: TransformFunc::new(canister_self(), "transform_swap".to_string()),
            context: vec![],
        }),
    };

    let response = http_request(&request)
        .await
        .map_err(|error| format!("Failed to fetch ICP rate: {}", error))?;

    let str_body = String::from_utf8(response.body)
        .map_err(|_| "Response is not UTF-8 encoded".to_string())?;

    let json: serde_json::Value =
        serde_json::from_str(&str_body).map_err(|e| format!("Failed to parse JSON: {}", e))?;

    let icp_price = json
        .get("internet-computer")
        .and_then(|ic| ic.get("usd"))
        .and_then(|price| price.as_f64())
        .ok_or("Failed to extract ICP price from response".to_string())?;

    Ok(icp_price)
}

// Helper function: Get canister ICP balance
async fn query_canister_icp_balance() -> Result<u64, String> {
    let canister_principal = canister_self();
    let account = Account {
        owner: canister_principal,
        subaccount: None,
    };

    let ledger_principal = Principal::from_text(ICP_LEDGER_CANISTER_ID)
        .map_err(|e| format!("Invalid ledger principal: {}", e))?;

    let call_result = Call::unbounded_wait(ledger_principal, "icrc1_balance_of")
        .with_arg(account)
        .await
        .map_err(|err| format!("Failed to query ICP balance: {:?}", err))?;

    let balance: Nat = call_result
        .candid()
        .map_err(|e| format!("Failed to decode balance: {:?}", e))?;

    let balance_e8s = balance.0.to_u64().unwrap_or(0);
    Ok(balance_e8s)
}

#[derive(CandidType, Deserialize)]
pub struct Account {
    pub owner: Principal,
    pub subaccount: Option<Vec<u8>>,
}

#[derive(CandidType)]
pub struct TransferArg {
    pub to: Account,
    pub fee: Option<Nat>,
    pub memo: Option<Vec<u8>>,
    pub from_subaccount: Option<Vec<u8>>,
    pub created_at_time: Option<u64>,
    pub amount: Nat,
}

// Test function: Query canister's ICP balance from the ledger
#[ic_cdk::update]
pub async fn test_get_canister_icp_balance() -> Result<u64, String> {
    debug_print("Querying canister ICP balance from ledger");

    let balance_e8s = query_canister_icp_balance().await?;

    debug_print(format!(
        "Canister ICP balance: {} e8s ({} ICP)",
        balance_e8s,
        balance_e8s as f64 / 100_000_000.0
    ));

    Ok(balance_e8s)
}

// Test function: Send 0.2 ICP to test recipient
#[ic_cdk::update]
pub async fn test_send_icp() -> Result<String, String> {
    debug_print("Sending 0.2 ICP to test recipient");

    let recipient = Principal::from_text(TEST_RECIPIENT)
        .map_err(|e| format!("Invalid recipient principal: {}", e))?;

    let amount_e8s = 20_000_000u64; // 0.2 ICP in e8s

    let block_index = send_icp_to_user(recipient, amount_e8s).await?;

    debug_print(format!("Transfer successful, block index: {}", block_index));
    Ok(format!(
        "Successfully sent 0.2 ICP, block index: {}",
        block_index
    ))
}

// Comprehensive swap method: USD balance to ICP
#[ic_cdk::update]
pub async fn swap_usd_to_icp() -> Result<String, String> {
    let user_principal = msg_caller();

    // Step 0: Reject anonymous callers
    if user_principal == Principal::anonymous() {
        return Err("Authentication required. Anonymous users cannot perform swaps".to_string());
    }

    debug_print(format!(
        "Processing swap for user: {}",
        user_principal.to_text()
    ));

    // Step 1: Check user's USD balance (minimum 5 USD)
    let user_balance = get_user_balance(&user_principal);
    let usd_balance_dollars = user_balance.balance as f64 / 100.0; // Convert cents to dollars

    // if usd_balance_dollars < 5.0 {
    //     return Err(format!(
    //         "Insufficient balance. You have ${:.2} but need at least $5.00 to swap",
    //         usd_balance_dollars
    //     ));
    // }

    debug_print(format!(
        "User has ${:.2} USD available for swap",
        usd_balance_dollars
    ));

    // Step 2: Get current ICP exchange rate
    let icp_price_usd = fetch_icp_rate()
        .await
        .map_err(|e| format!("Failed to get ICP rate: {}", e))?;

    debug_print(format!("Current ICP rate: ${:.2} USD", icp_price_usd));

    // Step 3: Calculate ICP amount user will receive
    let icp_amount = usd_balance_dollars / icp_price_usd;
    let icp_amount_e8s = (icp_amount * 100_000_000.0) as u64;

    debug_print(format!(
        "User will receive: {:.8} ICP ({} e8s)",
        icp_amount, icp_amount_e8s
    ));

    // Step 4: Check canister's ICP balance
    let canister_icp_balance = query_canister_icp_balance()
        .await
        .map_err(|e| format!("Failed to get canister balance: {}", e))?;

    let canister_icp_amount = canister_icp_balance as f64 / 100_000_000.0;
    debug_print(format!(
        "Canister has {:.8} ICP available",
        canister_icp_amount
    ));

    if canister_icp_balance < icp_amount_e8s {
        return Err(format!(
            "Insufficient canister reserves. Need {:.8} ICP but only have {:.8} ICP available",
            icp_amount, canister_icp_amount
        ));
    }

    // Step 5: Execute the swap
    // Deduct user's USD balance
    update_user_balance(&user_principal, |balance| {
        balance.balance = 0; // Use entire balance for swap
    });

    // Send ICP to user
    match send_icp_to_user(user_principal, icp_amount_e8s).await {
        Ok(block_index) => {
            debug_print(format!("Swap successful, block index: {}", block_index));
            Ok(format!(
                "Swap successful! Converted ${:.2} USD to {:.8} ICP. Transaction block: {}",
                usd_balance_dollars, icp_amount, block_index
            ))
        }
        Err(error) => {
            // Rollback: restore user's USD balance if transfer failed
            update_user_balance(&user_principal, |balance| {
                balance.balance = user_balance.balance;
            });

            debug_print(format!("Swap failed: {}", error));
            Err(format!("Swap failed: {}", error))
        }
    }
}

//Test function: Get ICP to USD conversion rate
#[ic_cdk::update]
pub async fn test_get_icp_rate() -> Result<f64, String> {
    debug_print("Fetching ICP rate from CoinGecko");

    let icp_price = fetch_icp_rate().await?;

    debug_print(format!("ICP price: ${}", icp_price));
    Ok(icp_price)
}

#[ic_cdk::query]
pub fn transform_swap(raw: TransformArgs) -> ic_cdk::management_canister::HttpRequestResult {
    // Transform function for CoinGecko API calls - return actual response
    ic_cdk::management_canister::HttpRequestResult {
        status: raw.response.status,
        body: raw.response.body, // Return actual body instead of empty
        headers: vec![],
        ..Default::default()
    }
}
