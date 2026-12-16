#![allow(unexpected_cfgs)]
#![allow(clippy::clone_on_copy)]

//! Core registry coverage: registration, escrow lookups and pause guard.

use ink::env::{test, DefaultEnvironment};
use ink::primitives::AccountId;
use propchain_contracts::propchain_contracts::{Error, PropertyRegistry};
use propchain_traits::PropertyMetadata;

fn metadata() -> PropertyMetadata {
    PropertyMetadata {
        location: "Coverage Street".into(),
        size: 100,
        legal_description: "Coverage test asset".into(),
        valuation: 1_000,
        documents_url: "ipfs://coverage".into(),
    }
}

#[ink::test]
fn register_property_assigns_sequential_ids_and_owner() {
    let accounts = test::default_accounts::<DefaultEnvironment>();
    let mut contract = PropertyRegistry::new();
    let id = contract.register_property(metadata()).expect("register");
    assert_eq!(id, 1);
    let info = contract.get_property(id).expect("stored");
    assert_eq!(info.owner, accounts.alice);
}

#[ink::test]
fn unknown_property_is_none() {
    let contract = PropertyRegistry::new();
    assert!(contract.get_property(999).is_none());
}

#[ink::test]
fn transfer_to_zero_address_is_rejected() {
    let mut contract = PropertyRegistry::new();
    let id = contract.register_property(metadata()).expect("register");
    assert!(contract
        .transfer_property(id, AccountId::from([0u8; 32]))
        .is_err());
}

#[ink::test]
fn transfer_unknown_property_fails() {
    let mut contract = PropertyRegistry::new();
    let to = AccountId::from([2u8; 32]);
    assert!(contract.transfer_property(12345, to).is_err());
}

#[ink::test]
fn release_unknown_escrow_is_not_found() {
    let mut contract = PropertyRegistry::new();
    assert_eq!(contract.release_escrow(42), Err(Error::EscrowNotFound));
    assert!(contract.get_escrow(42).is_none());
}

#[ink::test]
fn create_escrow_with_zero_amount_is_rejected() {
    let mut contract = PropertyRegistry::new();
    let id = contract.register_property(metadata()).expect("register");
    let buyer = AccountId::from([2u8; 32]);
    assert_eq!(
        contract.create_escrow(id, buyer, 0),
        Err(Error::ValueOutOfBounds)
    );
}

#[ink::test]
fn registration_is_blocked_while_paused() {
    let mut contract = PropertyRegistry::new();
    contract.pause_contract("maintenance".into(), None).expect("pause");
    assert!(contract.get_pause_state().paused);
    assert!(contract.register_property(metadata()).is_err());
}
