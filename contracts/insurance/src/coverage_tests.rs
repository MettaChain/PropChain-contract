//! Additional deterministic coverage for the insurance contract:
//! pool/policy/claim authorization and invalid-input edges.
#![cfg(test)]

use crate::propchain_insurance::{CoverageType, InsuranceError, PropertyInsurance};
use ink::env::{test, DefaultEnvironment};

fn accounts() -> test::DefaultAccounts<DefaultEnvironment> {
    test::default_accounts::<DefaultEnvironment>()
}

fn setup() -> PropertyInsurance {
    let a = accounts();
    test::set_caller::<DefaultEnvironment>(a.alice);
    test::set_block_timestamp::<DefaultEnvironment>(3_000_000);
    PropertyInsurance::new(a.alice)
}

fn new_pool(c: &mut PropertyInsurance) -> u64 {
    c.create_risk_pool(
        "Coverage Pool".into(),
        CoverageType::Fire,
        8000,
        500_000_000_000u128,
    )
    .expect("pool creation must succeed for admin")
}

#[ink::test]
fn constructor_sets_admin_and_empty_counters() {
    let c = setup();
    assert_eq!(c.get_admin(), accounts().alice);
    assert_eq!(c.get_policy_count(), 0);
    assert_eq!(c.get_claim_count(), 0);
    assert!(c.get_policy(1).is_none());
    assert!(c.get_claim(1).is_none());
    assert!(c.get_pool(1).is_none());
}

#[ink::test]
fn admin_creates_pools_with_sequential_ids() {
    let mut c = setup();
    assert_eq!(new_pool(&mut c), 1);
    assert_eq!(new_pool(&mut c), 2);
    assert!(c.get_pool(2).is_some());
}

#[ink::test]
fn non_admin_cannot_create_pool() {
    let mut c = setup();
    test::set_caller::<DefaultEnvironment>(accounts().bob);
    assert_eq!(
        c.create_risk_pool("X".into(), CoverageType::Fire, 8000, 1),
        Err(InsuranceError::Unauthorized)
    );
    assert!(c.get_pool(1).is_none());
}

#[ink::test]
fn create_policy_on_missing_pool_fails() {
    let mut c = setup();
    test::set_caller::<DefaultEnvironment>(accounts().bob);
    assert_eq!(
        c.create_policy(1, CoverageType::Fire, 1_000, 99, 86_400, "ipfs://m".into()),
        Err(InsuranceError::PoolNotFound)
    );
    assert_eq!(c.get_policy_count(), 0);
}

#[ink::test]
fn cancel_unknown_policy_fails() {
    let mut c = setup();
    assert_eq!(c.cancel_policy(42), Err(InsuranceError::PolicyNotFound));
}

#[ink::test]
fn non_assessor_cannot_process_claim() {
    let mut c = setup();
    test::set_caller::<DefaultEnvironment>(accounts().bob);
    assert_eq!(
        c.process_claim(1, true, "url".into(), "".into()),
        Err(InsuranceError::Unauthorized)
    );
}

#[ink::test]
fn admin_processing_unknown_claim_is_an_error() {
    let mut c = setup();
    assert!(c.process_claim(1, true, "url".into(), "".into()).is_err());
}

#[ink::test]
fn risk_assessment_requires_admin_or_authorized_oracle() {
    let a = accounts();
    let mut c = setup();
    test::set_caller::<DefaultEnvironment>(a.bob);
    assert_eq!(
        c.update_risk_assessment(1, 70, 70, 70, 70, 86_400),
        Err(InsuranceError::Unauthorized)
    );

    test::set_caller::<DefaultEnvironment>(a.alice);
    assert_eq!(c.authorize_oracle(a.bob), Ok(()));
    test::set_caller::<DefaultEnvironment>(a.bob);
    assert_eq!(c.update_risk_assessment(1, 70, 70, 70, 70, 86_400), Ok(()));
    let ra = c.get_risk_assessment(1).expect("assessment stored");
    assert_eq!(ra.overall_risk_score, 70);
    assert_eq!(ra.valid_until, ra.assessed_at + 86_400);
}

#[ink::test]
fn authorization_setters_are_admin_only() {
    let a = accounts();
    let mut c = setup();
    test::set_caller::<DefaultEnvironment>(a.bob);
    assert_eq!(c.authorize_oracle(a.bob), Err(InsuranceError::Unauthorized));
    assert_eq!(
        c.authorize_assessor(a.bob),
        Err(InsuranceError::Unauthorized)
    );
    assert_eq!(
        c.set_claim_cooldown(10),
        Err(InsuranceError::Unauthorized)
    );
}

#[ink::test]
fn platform_fee_rate_boundary() {
    let mut c = setup();
    assert_eq!(c.set_platform_fee_rate(1000), Ok(()));
    assert_eq!(
        c.set_platform_fee_rate(1001),
        Err(InsuranceError::InvalidParameters)
    );
    test::set_caller::<DefaultEnvironment>(accounts().bob);
    assert_eq!(
        c.set_platform_fee_rate(10),
        Err(InsuranceError::Unauthorized)
    );
}
