#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Map, String, Symbol};

const VOTERS: Symbol = symbol_short!("VOTERS");
const VOTES: Symbol = symbol_short!("VOTES");

#[contract]
pub struct ElectionContract;

#[contractimpl]
impl ElectionContract {
    pub fn register_voter(env: Env, voter_id: String) {
        let mut voters: Map<String, bool> = env
            .storage()
            .instance()
            .get(&VOTERS)
            .unwrap_or(Map::new(&env));
        voters.set(voter_id, false);
        env.storage().instance().set(&VOTERS, &voters);
    }

    pub fn vote(env: Env, voter_id: String, candidate: String) -> bool {
        let mut voters: Map<String, bool> = env
            .storage()
            .instance()
            .get(&VOTERS)
            .unwrap_or(Map::new(&env));
        let mut votes: Map<String, u32> = env
            .storage()
            .instance()
            .get(&VOTES)
            .unwrap_or(Map::new(&env));

        if let Some(has_voted) = voters.get(voter_id.clone()) {
            if has_voted {
                return false;
            }
        } else {
            return false;
        }

        voters.set(voter_id.clone(), true);
        let current_votes = votes.get(candidate.clone()).unwrap_or(0);
        votes.set(candidate, current_votes + 1);

        env.storage().instance().set(&VOTERS, &voters);
        env.storage().instance().set(&VOTES, &votes);

        true
    }

    pub fn get_results(env: Env) -> Map<String, u32> {
        env.storage()
            .instance()
            .get(&VOTES)
            .unwrap_or(Map::new(&env))
    }
}

// Nếu chưa có test, bạn có thể bỏ mod test;
