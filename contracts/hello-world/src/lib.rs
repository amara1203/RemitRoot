// RemitRoot — Scheduled USDC remittance contract for OFWs
// OFW deposits USDC; family can claim a fixed allowance each period.
// Prevents full drain, automates recurring transfers without bank middlemen.

#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, token,
};

// Storage key types
#[contracttype]
pub enum DataKey {
    Plan(Address),  // keyed per OFW sender
}

// Remittance plan stored per OFW
#[contracttype]
#[derive(Clone)]
pub struct RemitPlan {
    pub sender: Address,
    pub recipient: Address,
    pub token: Address,
    pub allowance_per_period: i128,  // amount claimable per period
    pub period_ledgers: u64,         // ledgers between claims (~7 days ≈ 100,800 ledgers)
    pub last_claim_ledger: u64,      // when recipient last claimed
    pub balance: i128,               // total deposited and not yet claimed
}

#[contract]
pub struct RemitRootContract;

#[contractimpl]
impl RemitRootContract {
    /// OFW creates or tops up a remittance plan for their family back home.
    /// Transfers `deposit_amount` USDC from sender into contract.
    pub fn create_or_top_up(
        env: Env,
        sender: Address,
        recipient: Address,
        token: Address,
        deposit_amount: i128,
        allowance_per_period: i128,
        period_ledgers: u64,
    ) {
        sender.require_auth();
        assert!(deposit_amount > 0, "Deposit must be positive");
        assert!(allowance_per_period > 0, "Allowance must be positive");
        assert!(period_ledgers > 0, "Period must be positive");

        // Pull USDC from OFW wallet into contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&sender, &env.current_contract_address(), &deposit_amount);

        let key = DataKey::Plan(sender.clone());
        let current_ledger = env.ledger().sequence();

        // If a plan exists, top up the balance; otherwise create fresh
        let plan = if let Some(mut existing) = env.storage().persistent().get::<DataKey, RemitPlan>(&key) {
            existing.balance += deposit_amount;
            existing.allowance_per_period = allowance_per_period;
            existing.period_ledgers = period_ledgers;
            existing
        } else {
            RemitPlan {
                sender: sender.clone(),
                recipient,
                token,
                allowance_per_period,
                period_ledgers,
                last_claim_ledger: current_ledger,
                balance: deposit_amount,
            }
        };

        env.storage().persistent().set(&key, &plan);
    }

    /// Recipient (family member) claims their periodic allowance.
    /// Enforces that only one claim per period is allowed.
    pub fn claim(env: Env, sender: Address) {
        let key = DataKey::Plan(sender.clone());

        let mut plan: RemitPlan = env
            .storage()
            .persistent()
            .get(&key)
            .expect("No remittance plan found");

        // Only the designated recipient can claim
        plan.recipient.require_auth();

        let current_ledger = env.ledger().sequence();
        let ledgers_since_claim = current_ledger - plan.last_claim_ledger;

        assert!(
            ledgers_since_claim >= plan.period_ledgers,
            "Claim period not reached yet"
        );
        assert!(plan.balance >= plan.allowance_per_period, "Insufficient balance");

        // Transfer allowance to recipient
        let token_client = token::Client::new(&env, &plan.token);
        token_client.transfer(
            &env.current_contract_address(),
            &plan.recipient,
            &plan.allowance_per_period,
        );

        // Update state
        plan.balance -= plan.allowance_per_period;
        plan.last_claim_ledger = current_ledger;
        env.storage().persistent().set(&key, &plan);
    }

    /// OFW can withdraw unused balance back to their wallet (e.g. emergency)
    pub fn withdraw(env: Env, sender: Address) {
        sender.require_auth();

        let key = DataKey::Plan(sender.clone());
        let plan: RemitPlan = env
            .storage()
            .persistent()
            .get(&key)
            .expect("No plan found");

        assert!(plan.sender == sender, "Unauthorized");
        assert!(plan.balance > 0, "No balance to withdraw");

        let token_client = token::Client::new(&env, &plan.token);
        token_client.transfer(
            &env.current_contract_address(),
            &sender,
            &plan.balance,
        );

        // Zero out balance in storage
        let zeroed = RemitPlan { balance: 0, ..plan };
        env.storage().persistent().set(&key, &zeroed);
    }

    /// Read plan details
    pub fn get_plan(env: Env, sender: Address) -> RemitPlan {
        env.storage()
            .persistent()
            .get(&DataKey::Plan(sender))
            .expect("No plan found")
    }
}