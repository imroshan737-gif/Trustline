use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, symbol_short};

#[contracttype]
#[derive(Clone)]
pub enum OracleKey {
    Updater,
    Feed(String),
}

#[contracttype]
#[derive(Clone)]
pub struct Reading {
    pub value: i128,
    pub at: u64,
}

#[contract]
pub struct Oracle;

#[contractimpl]
impl Oracle {
    pub fn initialize(env: Env, updater: Address) {
        updater.require_auth();
        env.storage().instance().set(&OracleKey::Updater, &updater);
    }

    pub fn updater(env: Env) -> Address {
        env.storage().instance().get(&OracleKey::Updater).unwrap()
    }

    pub fn report(env: Env, feed: String, value: i128, at: u64) {
        let updater: Address = env.storage().instance().get(&OracleKey::Updater).unwrap();
        updater.require_auth();
        let r = Reading { value, at };
        env.storage().persistent().set(&OracleKey::Feed(feed.clone()), &r);
        env.events().publish((symbol_short!("oracle"), symbol_short!("report")), (feed, value, at));
    }

    pub fn latest(env: Env, feed: String) -> Reading {
        env.storage().persistent().get(&OracleKey::Feed(feed)).unwrap()
    }
}
