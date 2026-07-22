#![cfg(test)]

use crate::{LandTitleRegistry, LandTitleRegistryClient, RegistryError};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

/// Deploys the contract, mocks auth, and initializes it with a fresh admin.
fn setup<'a>() -> (Env, LandTitleRegistryClient<'a>, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, LandTitleRegistry);
    let client = LandTitleRegistryClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);

    (env, client, admin)
}

/// Test 1 (Happy path): register a title, then transfer it end-to-end,
/// confirming ownership and sale history update correctly.
#[test]
fn test_register_title_happy_path() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let buyer = Address::generate(&env);

    let plot_id = String::from_str(&env, "JTG-0451");
    let geo_hash = String::from_str(&env, "qqggxyz1");

    let title_id = client.register_title(&owner, &plot_id, &geo_hash);
    assert_eq!(client.get_owner(&title_id), owner);

    client.transfer_title(&title_id, &buyer, &2_000_0000000i128);
    assert_eq!(client.get_owner(&title_id), buyer);

    let history = client.get_sale_history(&title_id);
    assert_eq!(history.len(), 1);
    assert_eq!(history.get(0).unwrap().to, buyer);
}

/// Test 2 (Edge case): a transfer must fail while an active mortgage lien
/// is placed on the title.
#[test]
fn test_transfer_fails_with_active_mortgage() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let lender = Address::generate(&env);
    let buyer = Address::generate(&env);

    let plot_id = String::from_str(&env, "CJB-1187");
    let geo_hash = String::from_str(&env, "qqhabcd2");
    let title_id = client.register_title(&owner, &plot_id, &geo_hash);

    client.create_mortgage(&title_id, &lender, &500_0000000i128);

    let result = client.try_transfer_title(&title_id, &buyer, &1_000_0000000i128);
    assert_eq!(result, Err(Ok(RegistryError::MortgageActive)));
}

/// Test 3 (State verification): after creating and releasing a mortgage,
/// contract storage must reflect the correct lien state, and the title
/// must become transferable again afterward.
#[test]
fn test_state_after_mortgage_lifecycle() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let lender = Address::generate(&env);
    let buyer = Address::generate(&env);

    let plot_id = String::from_str(&env, "BDG-2290");
    let geo_hash = String::from_str(&env, "qqhefgh3");
    let title_id = client.register_title(&owner, &plot_id, &geo_hash);

    client.create_mortgage(&title_id, &lender, &750_0000000i128);
    let mortgage_before = client.get_mortgage(&title_id).unwrap();
    assert!(mortgage_before.active);

    client.release_mortgage(&title_id);
    let mortgage_after = client.get_mortgage(&title_id).unwrap();
    assert!(!mortgage_after.active);

    client.transfer_title(&title_id, &buyer, &3_000_0000000i128);
    assert_eq!(client.get_owner(&title_id), buyer);
}

/// Test 4 (Edge case): the registry cannot be initialized a second time.
#[test]
fn test_double_initialize_fails() {
    let (_env, client, admin) = setup();
    let result = client.try_initialize(&admin);
    assert_eq!(result, Err(Ok(RegistryError::AlreadyInitialized)));
}

/// Test 5 (State verification): sale history must accumulate every transfer
/// in order, not just the most recent one.
#[test]
fn test_sale_history_accumulates_multiple_transfers() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    let buyer_a = Address::generate(&env);
    let buyer_b = Address::generate(&env);

    let plot_id = String::from_str(&env, "SBY-0033");
    let geo_hash = String::from_str(&env, "qqhijkl4");
    let title_id = client.register_title(&owner, &plot_id, &geo_hash);

    client.transfer_title(&title_id, &buyer_a, &1_500_0000000i128);
    client.transfer_title(&title_id, &buyer_b, &1_800_0000000i128);

    let history = client.get_sale_history(&title_id);
    assert_eq!(history.len(), 2);
    assert_eq!(history.get(1).unwrap().from, buyer_a);
    assert_eq!(history.get(1).unwrap().to, buyer_b);
}