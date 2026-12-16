//! Lightweight API conformance checks for the shared trait crate.

use propchain_traits::{AccountId, ApprovalType, ChainId, TokenId};
use scale::{Decode, Encode};

#[test]
fn approval_type_variants_are_distinct() {
    assert_ne!(ApprovalType::Release, ApprovalType::Refund);
    assert_ne!(ApprovalType::Refund, ApprovalType::EmergencyOverride);
    assert_eq!(ApprovalType::Release.clone(), ApprovalType::Release);
}

#[test]
fn approval_type_scale_round_trip() {
    for v in [
        ApprovalType::Release,
        ApprovalType::Refund,
        ApprovalType::EmergencyOverride,
    ] {
        let bytes = v.encode();
        let decoded = ApprovalType::decode(&mut &bytes[..]).expect("decode");
        assert_eq!(decoded, v);
    }
}

#[test]
fn approval_type_rejects_unknown_discriminant() {
    let bytes = [200u8];
    assert!(ApprovalType::decode(&mut &bytes[..]).is_err());
}

#[test]
fn root_aliases_remain_stable() {
    let chain: ChainId = 7u64;
    let token: TokenId = 9u64;
    let account: AccountId = AccountId::from([1u8; 32]);
    assert_eq!(chain + token, 16);
    assert_eq!(account, AccountId::from([1u8; 32]));
}
