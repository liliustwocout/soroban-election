#![cfg(test)]

use super::*;
use soroban_sdk::{vec, Env, Map, String};

#[test]
fn test_register_voter() {
    let env = Env::default();
    let contract_id = env.register(ElectionContract, ());
    let client = ElectionContractClient::new(&env, &contract_id);

    let voter_id = String::from_str(&env, "voter1");
    client.register_voter(&voter_id);

    // Test voting after registration
    let candidate = String::from_str(&env, "candidate1");
    let result = client.vote(&voter_id, &candidate);
    assert_eq!(result, true);
}

#[test]
fn test_vote() {
    let env = Env::default();
    let contract_id = env.register(ElectionContract, ());
    let client = ElectionContractClient::new(&env, &contract_id);

    let voter_id = String::from_str(&env, "voter1");
    let candidate1 = String::from_str(&env, "candidate1");
    let candidate2 = String::from_str(&env, "candidate2");

    // Register voter
    client.register_voter(&voter_id);

    // Vote for candidate1
    assert_eq!(client.vote(&voter_id, &candidate1), true);

    // Try to vote again (should fail)
    assert_eq!(client.vote(&voter_id, &candidate2), false);
}

#[test]
fn test_get_results() {
    let env = Env::default();
    let contract_id = env.register(ElectionContract, ());
    let client = ElectionContractClient::new(&env, &contract_id);

    let voter1 = String::from_str(&env, "voter1");
    let voter2 = String::from_str(&env, "voter2");
    let candidate = String::from_str(&env, "candidate1");

    // Register voters
    client.register_voter(&voter1);
    client.register_voter(&voter2);

    // Both vote for the same candidate
    client.vote(&voter1, &candidate);
    client.vote(&voter2, &candidate);

    // Check results
    let results = client.get_results();
    assert_eq!(results.get(candidate).unwrap(), 2);
}

#[test]
fn test_vote_unregistered_voter() {
    let env = Env::default();
    let contract_id = env.register(ElectionContract, ());
    let client = ElectionContractClient::new(&env, &contract_id);

    let voter_id = String::from_str(&env, "unregistered");
    let candidate = String::from_str(&env, "candidate1");

    // Try to vote without registration (should fail)
    assert_eq!(client.vote(&voter_id, &candidate), false);
}
