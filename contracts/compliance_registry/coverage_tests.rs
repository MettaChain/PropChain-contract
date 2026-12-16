//! Additional deterministic coverage for the compliance registry:
//! authorization failures, invalid input and not-compliant checks.

use crate::compliance_registry::{
    BiometricMethod, ComplianceRegistry, ConsentStatus, DocumentType, Error, Jurisdiction,
    RiskLevel,
};
use ink::primitives::AccountId;

type Env = ink::env::DefaultEnvironment;

fn set_caller(caller: AccountId) {
    ink::env::test::set_caller::<Env>(caller);
}

fn user() -> AccountId {
    AccountId::from([0x22; 32])
}

fn outsider() -> AccountId {
    AccountId::from([0x33; 32])
}

fn verify(c: &mut ComplianceRegistry, account: AccountId, risk_score: u8) -> Result<(), Error> {
    c.submit_verification(
        account,
        Jurisdiction::US,
        [0u8; 32],
        RiskLevel::Low,
        DocumentType::Passport,
        BiometricMethod::FaceRecognition,
        risk_score,
    )
}

#[ink::test]
fn unknown_account_is_not_compliant_and_has_no_data() {
    let c = ComplianceRegistry::new();
    assert!(!c.is_compliant(user()));
    assert!(c.get_compliance_data(user()).is_none());
    assert_eq!(c.require_compliance(user()), Err(Error::NotVerified));
}

#[ink::test]
fn verified_but_without_aml_sanctions_consent_is_not_compliant() {
    let mut c = ComplianceRegistry::new();
    assert_eq!(verify(&mut c, user(), 15), Ok(()));
    assert!(c.get_compliance_data(user()).is_some());
    // AML, sanctions and GDPR consent have not been recorded yet.
    assert!(!c.is_compliant(user()));
    assert_eq!(c.require_compliance(user()), Err(Error::NotVerified));
}

#[ink::test]
fn non_verifier_cannot_submit_verification() {
    let mut c = ComplianceRegistry::new();
    set_caller(outsider());
    assert_eq!(verify(&mut c, user(), 15), Err(Error::NotAuthorized));
    assert!(c.get_compliance_data(user()).is_none());
}

#[ink::test]
fn risk_score_above_100_is_rejected() {
    let mut c = ComplianceRegistry::new();
    assert_eq!(verify(&mut c, user(), 101), Err(Error::InvalidRiskScore));
    assert!(c.get_compliance_data(user()).is_none());
}

#[ink::test]
fn only_owner_can_add_verifier() {
    let mut c = ComplianceRegistry::new();
    set_caller(outsider());
    assert_eq!(c.add_verifier(outsider()), Err(Error::NotAuthorized));

    // Owner (default caller at construction) can add a verifier who can then verify.
    let owner = AccountId::from([0x01; 32]);
    set_caller(owner);
    assert_eq!(c.add_verifier(outsider()), Ok(()));
    set_caller(outsider());
    assert_eq!(verify(&mut c, user(), 15), Ok(()));
}

#[ink::test]
fn consent_update_requires_self_or_verifier() {
    let mut c = ComplianceRegistry::new();
    assert_eq!(verify(&mut c, user(), 15), Ok(()));

    set_caller(outsider());
    assert_eq!(
        c.update_consent(user(), ConsentStatus::Given),
        Err(Error::NotAuthorized)
    );

    // The account holder may update their own consent.
    set_caller(user());
    assert_eq!(c.update_consent(user(), ConsentStatus::Given), Ok(()));
}

#[ink::test]
fn consent_update_for_unverified_account_fails() {
    let mut c = ComplianceRegistry::new();
    assert_eq!(
        c.update_consent(user(), ConsentStatus::Given),
        Err(Error::NotVerified)
    );
}

#[ink::test]
fn set_tax_module_is_owner_only() {
    let mut c = ComplianceRegistry::new();
    set_caller(outsider());
    assert_eq!(
        c.set_tax_module(outsider(), true),
        Err(Error::NotAuthorized)
    );
}

#[ink::test]
fn token_jurisdiction_config_is_owner_only_and_unknown_token_not_found() {
    let mut c = ComplianceRegistry::new();
    set_caller(outsider());
    assert_eq!(
        c.set_token_jurisdiction(1, Jurisdiction::US),
        Err(Error::NotAuthorized)
    );
    assert_eq!(
        c.is_operation_allowed(1, crate::compliance_registry::AllowedOperation::Transfer),
        Err(Error::TokenNotFound)
    );
}
