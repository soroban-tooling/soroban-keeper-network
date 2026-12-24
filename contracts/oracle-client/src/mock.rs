use soroban_sdk::{contract, contractimpl, contracttype, Env};

use crate::{Asset, PriceData};

/// Simulated failure modes for downstream tests.
///
/// A configured failure makes the corresponding oracle entry point panic, so
/// callers can exercise their handling of a failing or malicious oracle.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureMode {
    None,
    PanicOnDecimals,
    PanicOnLastPrice,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Decimals,
    Failure,
    Price(Asset),
}

#[contract]
pub struct MockReflector;

fn failure_mode(env: &Env) -> FailureMode {
    env.storage()
        .instance()
        .get(&DataKey::Failure)
        .unwrap_or(FailureMode::None)
}

#[contractimpl]
impl MockReflector {
    pub fn set_decimals(env: Env, decimals: u32) {
        env.storage().instance().set(&DataKey::Decimals, &decimals);
    }

    /// Stores a price and its observation timestamp for `asset`.
    pub fn set_price(env: Env, asset: Asset, price: i128, timestamp: u64) {
        env.storage()
            .instance()
            .set(&DataKey::Price(asset), &PriceData { price, timestamp });
    }

    pub fn clear_price(env: Env, asset: Asset) {
        env.storage().instance().remove(&DataKey::Price(asset));
    }

    pub fn set_failure(env: Env, mode: FailureMode) {
        env.storage().instance().set(&DataKey::Failure, &mode);
    }

    pub fn decimals(env: Env) -> u32 {
        if failure_mode(&env) == FailureMode::PanicOnDecimals {
            panic!("mock oracle: configured decimals failure");
        }
        env.storage()
            .instance()
            .get(&DataKey::Decimals)
            .unwrap_or(7)
    }

    pub fn lastprice(env: Env, asset: Asset) -> Option<PriceData> {
        if failure_mode(&env) == FailureMode::PanicOnLastPrice {
            panic!("mock oracle: configured lastprice failure");
        }
        env.storage().instance().get(&DataKey::Price(asset))
    }
}
