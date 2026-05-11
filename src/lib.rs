#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Symbol};

#[contracttype]
pub struct Stream {
    pub sender: Address,
    pub recipient: Address,
    pub token: Address,
    pub rate_per_sec: i128, // tokens per ledger-second
    pub start_time: u64,
    pub end_time: u64,
    pub withdrawn: i128,
}

#[contracttype]
pub enum Key {
    Stream(u64),
    NextId,
}

#[contract]
pub struct StreamContract;

#[contractimpl]
impl StreamContract {
    /// Create a new stream. Caller must have approved `rate * duration` tokens.
    pub fn create(
        env: Env,
        sender: Address,
        recipient: Address,
        token: Address,
        rate_per_sec: i128,
        duration_secs: u64,
    ) -> u64 {
        sender.require_auth();
        let start = env.ledger().timestamp();
        let end = start + duration_secs;
        let total = rate_per_sec * duration_secs as i128;

        token::Client::new(&env, &token).transfer_from(
            &env.current_contract_address(),
            &sender,
            &env.current_contract_address(),
            &total,
        );

        let id: u64 = env.storage().instance().get(&Key::NextId).unwrap_or(0);
        env.storage().instance().set(&Key::NextId, &(id + 1));
        env.storage().persistent().set(
            &Key::Stream(id),
            &Stream { sender, recipient, token, rate_per_sec, start_time: start, end_time: end, withdrawn: 0 },
        );
        env.events().publish((Symbol::new(&env, "created"), id), total);
        id
    }

    /// Withdraw accrued tokens up to now.
    pub fn withdraw(env: Env, id: u64) -> i128 {
        let mut s: Stream = env.storage().persistent().get(&Key::Stream(id)).unwrap();
        s.recipient.require_auth();

        let now = env.ledger().timestamp().min(s.end_time);
        let accrued = s.rate_per_sec * (now - s.start_time) as i128;
        let claimable = accrued - s.withdrawn;
        assert!(claimable > 0, "nothing to withdraw");

        s.withdrawn += claimable;
        env.storage().persistent().set(&Key::Stream(id), &s);
        token::Client::new(&env, &s.token).transfer(
            &env.current_contract_address(),
            &s.recipient,
            &claimable,
        );
        env.events().publish((Symbol::new(&env, "withdrawn"), id), claimable);
        claimable
    }

    pub fn get_stream(env: Env, id: u64) -> Stream {
        env.storage().persistent().get(&Key::Stream(id)).unwrap()
    }
}
