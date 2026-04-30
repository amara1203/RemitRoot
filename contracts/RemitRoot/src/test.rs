#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::{Address as _, Ledger, LedgerInfo},
        Address, Env,
    };
    use crate::{RemitRootContract, RemitRootContractClient};

    fn setup() -> (Env, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        let token_admin = Address::generate(&env);
        let token = env.register_stellar_asset_contract(token_admin.clone());
        let token_client = soroban_sdk::token::StellarAssetClient::new(&env, &token);
        token_client.mint(&sender, &2000);
        (env, sender, recipient, token)
    }

    fn advance_ledger(env: &Env, by: u64) {
        let current = env.ledger().sequence();
        env.ledger().set(LedgerInfo {
            sequence_number: current + by,
            timestamp: 0,
            protocol_version: 20,
            network_id: Default::default(),
            base_reserve: 5_000_000,
            min_temp_entry_ttl: 16,
            min_persistent_entry_ttl: 4096,
            max_entry_ttl: 6312000,
        });
    }

    // Test 1 — Happy path: create plan, advance ledger, claim allowance
    #[test]
    fn test_create_and_claim() {
        let (env, sender, recipient, token) = setup();
        let id = env.register_contract(None, RemitRootContract);
        let contract = RemitRootContractClient::new(&env, &id);

        // OFW deposits 1000 USDC, 200 USDC claimable every 100 ledgers
        contract.create_or_top_up(&sender, &recipient, &token, &1000, &200, &100);

        // Advance past period
        advance_ledger(&env, 101);
        contract.claim(&sender);

        let token_client = soroban_sdk::token::Client::new(&env, &token);
        assert_eq!(token_client.balance(&recipient), 200);
    }

    // Test 2 — Edge case: cannot claim before period ends
    #[test]
    #[should_panic(expected = "Claim period not reached yet")]
    fn test_claim_too_early() {
        let (env, sender, recipient, token) = setup();
        let id = env.register_contract(None, RemitRootContract);
        let contract = RemitRootContractClient::new(&env, &id);

        contract.create_or_top_up(&sender, &recipient, &token, &1000, &200, &100);
        // Try to claim immediately (no ledger advance)
        contract.claim(&sender);
    }

    // Test 3 — State verification: balance decreases after claim
    #[test]
    fn test_balance_decreases_after_claim() {
        let (env, sender, recipient, token) = setup();
        let id = env.register_contract(None, RemitRootContract);
        let contract = RemitRootContractClient::new(&env, &id);

        contract.create_or_top_up(&sender, &recipient, &token, &500, &100, &50);
        advance_ledger(&env, 51);
        contract.claim(&sender);

        let plan = contract.get_plan(&sender);
        assert_eq!(plan.balance, 400);
    }

    // Test 4 — Top-up adds to existing balance
    #[test]
    fn test_top_up_increases_balance() {
        let (env, sender, recipient, token) = setup();
        // Mint extra for second top-up
        let token_client_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token);
        token_client_admin.mint(&sender, &500);

        let id = env.register_contract(None, RemitRootContract);
        let contract = RemitRootContractClient::new(&env, &id);

        contract.create_or_top_up(&sender, &recipient, &token, &500, &100, &50);
        contract.create_or_top_up(&sender, &recipient, &token, &300, &100, &50);

        let plan = contract.get_plan(&sender);
        assert_eq!(plan.balance, 800);
    }

    // Test 5 — OFW can withdraw remaining balance
    #[test]
    fn test_withdraw_returns_balance() {
        let (env, sender, recipient, token) = setup();
        let id = env.register_contract(None, RemitRootContract);
        let contract = RemitRootContractClient::new(&env, &id);

        contract.create_or_top_up(&sender, &recipient, &token, &400, &100, &50);
        contract.withdraw(&sender);

        let plan = contract.get_plan(&sender);
        assert_eq!(plan.balance, 0);

        let token_client = soroban_sdk::token::Client::new(&env, &token);
        // Sender started with 2000, deposited 400, withdrew 400 → back to 2000
        assert_eq!(token_client.balance(&sender), 2000);
    }
}