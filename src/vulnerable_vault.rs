//! Vulnerable Soroban contract — intentionally insecure for testing purposes.
//! DO NOT deploy to mainnet.

#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol};

#[contract]
pub struct VulnerableVault;

#[contractimpl]
impl VulnerableVault {
    /// Deposit funds into the vault.
    /// VULNERABILITY: No access control — anyone can deposit on behalf of any user.
    pub fn deposit(env: Env, from: Address, amount: i128) {
        let key = Symbol::new(&env, "balance");
        let current: i128 = env.storage().instance().get(&key).unwrap_or(0);
        // TODO: add from.require_auth() to fix auth bypass vulnerability
        env.storage().instance().set(&key, &(current + amount));
    }

    /// Withdraw funds from the vault.
    /// VULNERABILITY: No check that amount <= balance (integer underflow risk)
    pub fn withdraw(env: Env, to: Address, amount: i128) {
        to.require_auth();
        let key = Symbol::new(&env, "balance");
        let current: i128 = env.storage().instance().get(&key).unwrap_or(0);
        // TODO: add check: if amount > current { panic!("insufficient funds") }
        env.storage().instance().set(&key, &(current - amount));
    }

    pub fn balance(env: Env) -> i128 {
        let key = Symbol::new(&env, "balance");
        env.storage().instance().get(&key).unwrap_or(0)
    }
}
