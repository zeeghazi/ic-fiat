#!/bin/bash

# LOCAL DEPLOYMENT
cargo build --release --target wasm32-unknown-unknown --package backend
candid-extractor target/wasm32-unknown-unknown/release/backend.wasm > src/backend/backend.did
dfx deploy backend
dfx generate backend

# MAINNET DEPLOYMENT
# Check identity and account details
dfx identity get-principal --ic
dfx ledger balance --ic
dfx cycles balance --ic

# Convert ICP to cycles if needed
dfx cycles convert --amount=0.2 --ic

# Deploy to mainnet
dfx deploy backend --ic
# Alternative: Deploy with specific cycles amount
dfx deploy backend --ic --with-cycles=400000000000

# Check canister status
# view cycles balance
dfx canister status backend --ic

# Top up cycles if needed
dfx cycles top-up backend --ic 400_000_000_000



https://vevet-2yaaa-aaaau-abyqa-cai.icp0.io/
http://vevet-2yaaa-aaaau-abyqa-cai.localhost:4943/
https://vevet-2yaaa-aaaau-abyqa-cai.raw.icp0.io/
http://vevet-2yaaa-aaaau-abyqa-cai.raw.localhost:4943/



# gets called once upon initialization
#[init]

# gets called before upgrading the canister
# old function which is already deployed is supposed to run first,
# current ie latest that you just deployed will run next time
#[pre_upgrade]

# gets called after upgrade is complete
# whatever if you updated post_upgrade function will run, ie latest
#[post_upgrade]


# Get your backend canister's principal ID:
# uxrrr-q7777-77774-qaaaq-cai
dfx canister id backend

# get ICP balance of backend canister
dfx canister call ryjl3-tyaaa-aaaaa-aaaba-cai icrc1_balance_of '(record { owner = principal "BACKEND_PRINCIPAL_ID"; subaccount = null })'

# Transfer ICP to backend canister
dfx canister call ryjl3-tyaaa-aaaaa-aaaba-cai icrc1_transfer '(record {
    to = record {
		owner = principal "BACKEND_PRINCIPAL_ID";
		subaccount = null
    };
    amount = 1000000000
})'

# Same cmd inline
dfx canister call ryjl3-tyaaa-aaaaa-aaaba-cai icrc1_transfer '(record { to = record { owner = principal "BACKEND_PRINCIPAL_ID"; subaccount = null }; amount = 1000000000})'

# Amount explanation:
#   - 1000000000 = 10 ICP (in e8s)
#   - 100000000 = 1 ICP
#   - 10000000 = 0.1 ICP

