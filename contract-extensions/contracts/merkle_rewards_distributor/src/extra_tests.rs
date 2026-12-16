//! Additional claim/proof tests for the Merkle rewards distributor (#1596).
//!
//! The contract's hashing helpers are private, so the leaf encoding
//! (`"MRD" ++ SCALE(account) ++ SCALE(amount)`, Blake2x256) is replicated here.

use crate::merkle_rewards_distributor::*;
use ink::env::hash::{Blake2x256, HashOutput};
use ink::primitives::{AccountId, Hash};

fn accounts() -> ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment> {
    ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
}

fn set_caller(c: AccountId) {
    ink::env::test::set_caller::<ink::env::DefaultEnvironment>(c);
}

fn leaf(account: AccountId, amount: u128) -> Hash {
    let mut encoded: Vec<u8> = Vec::new();
    encoded.extend_from_slice(b"MRD");
    encoded.extend_from_slice(&scale::Encode::encode(&account));
    encoded.extend_from_slice(&scale::Encode::encode(&amount));
    let mut out = <Blake2x256 as HashOutput>::Type::default();
    ink::env::hash_bytes::<Blake2x256>(&encoded, &mut out);
    Hash::from(out)
}

#[ink::test]
fn a_valid_single_leaf_claim_succeeds_and_is_recorded() {
    let a = accounts();
    set_caller(a.alice);
    let mut dist = MerkleRewardsDistributor::new(leaf(a.bob, 100), a.django);
    set_caller(a.bob);
    assert!(!dist.has_claimed(a.bob));
    assert_eq!(dist.claim(100, vec![]), Ok(()));
    assert!(dist.has_claimed(a.bob));
}

#[ink::test]
fn a_second_claim_by_the_same_account_is_rejected() {
    let a = accounts();
    set_caller(a.alice);
    let mut dist = MerkleRewardsDistributor::new(leaf(a.bob, 100), a.django);
    set_caller(a.bob);
    dist.claim(100, vec![]).unwrap();
    assert_eq!(dist.claim(100, vec![]), Err(Error::AlreadyClaimed));
}

#[ink::test]
fn a_proof_for_another_account_or_amount_is_rejected_without_marking_claimed() {
    let a = accounts();
    set_caller(a.alice);
    let mut dist = MerkleRewardsDistributor::new(leaf(a.bob, 100), a.django);
    set_caller(a.charlie);
    assert_eq!(dist.claim(100, vec![]), Err(Error::InvalidProof));
    assert!(!dist.has_claimed(a.charlie));
    set_caller(a.bob);
    assert_eq!(dist.claim(101, vec![]), Err(Error::InvalidProof));
    assert!(!dist.has_claimed(a.bob));
}

#[ink::test]
fn rotating_the_root_invalidates_old_proofs() {
    let a = accounts();
    set_caller(a.alice);
    let mut dist = MerkleRewardsDistributor::new(leaf(a.bob, 100), a.django);
    dist.set_merkle_root(leaf(a.charlie, 5)).unwrap();
    set_caller(a.bob);
    assert_eq!(dist.claim(100, vec![]), Err(Error::InvalidProof));
}

#[ink::test]
fn constructor_values_are_exposed_by_getters() {
    let a = accounts();
    set_caller(a.alice);
    let root = leaf(a.bob, 1);
    let dist = MerkleRewardsDistributor::new(root, a.django);
    assert_eq!(dist.merkle_root(), root);
    assert_eq!(dist.reward_token(), a.django);
    assert_eq!(dist.epoch(), 0);
}
