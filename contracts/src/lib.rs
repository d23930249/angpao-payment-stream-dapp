#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol, symbol_short};

#[contract]
pub struct AngpaoPaymentStreamDappContract;

#[contractimpl]
impl AngpaoPaymentStreamDappContract {
    pub fn lock(_env: Env) -> Symbol { symbol_short!("locked") }
    pub fn release(_env: Env) -> Symbol { symbol_short!("released") }
    pub fn refund(_env: Env) -> Symbol { symbol_short!("refunded") }
}
