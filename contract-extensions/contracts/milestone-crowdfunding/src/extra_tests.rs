//! Additional edge-case tests for the milestone crowdfunding contract (#1595).

use crate::milestone_crowdfunding::*;
use ink::env::test;
use ink::primitives::{AccountId, Hash};

fn h(b: u8) -> Hash {
    Hash::from([b; 32])
}

fn as_user(who: AccountId) {
    test::set_caller::<ink::env::DefaultEnvironment>(who);
}

fn block(n: u32) {
    test::set_block_number::<ink::env::DefaultEnvironment>(n);
}

fn spec(bps: u32) -> MilestoneSpec {
    MilestoneSpec { description_hash: h(1), release_bps: bps }
}

/// Alice owns campaign 1: goal 1_000, two 50% milestones, deadline 500,
/// 100-block submission window, 60% quorum.
fn setup() -> (MilestoneCrowdfunding, test::DefaultAccounts<ink::env::DefaultEnvironment>, u64) {
    let a = test::default_accounts::<ink::env::DefaultEnvironment>();
    for who in [a.alice, a.bob, a.charlie] {
        test::set_account_balance::<ink::env::DefaultEnvironment>(who, 1_000_000);
    }
    as_user(a.alice);
    block(100);
    let mut c = MilestoneCrowdfunding::new();
    let id = c
        .create_campaign_with_milestones(vec![spec(5_000), spec(5_000)], 1_000, 500, 100, 6_000)
        .unwrap();
    (c, a, id)
}

fn back(c: &mut MilestoneCrowdfunding, who: AccountId, id: u64, amount: u128) {
    as_user(who);
    test::transfer_in::<ink::env::DefaultEnvironment>(amount);
    c.invest(id).unwrap();
}

#[ink::test]
fn more_than_the_maximum_number_of_milestones_is_rejected() {
    let (mut c, _, _) = setup();
    // 11 milestones of 10_000 / 11 bps cannot sum to 10_000 exactly, so use
    // 10 x 1_000 (allowed) and then 11 entries (rejected by the count check).
    let ten: Vec<MilestoneSpec> = (0..10).map(|_| spec(1_000)).collect();
    assert!(c.create_campaign_with_milestones(ten, 1_000, 500, 10, 5_000).is_ok());
    let mut eleven: Vec<MilestoneSpec> = (0..10).map(|_| spec(900)).collect();
    eleven.push(spec(1_000));
    assert_eq!(
        c.create_campaign_with_milestones(eleven, 1_000, 500, 10, 5_000),
        Err(Error::InvalidParameters)
    );
}

#[ink::test]
fn unknown_campaigns_are_reported_as_missing() {
    let (mut c, _, _) = setup();
    assert!(c.get_campaign(42).is_none());
    assert!(!c.is_refundable(42));
    assert_eq!(c.claim_refund(42), Err(Error::CampaignNotFound));
}

#[ink::test]
fn submitting_before_funding_completes_is_an_invalid_status() {
    let (mut c, a, id) = setup();
    as_user(a.alice);
    assert_eq!(c.submit_milestone(id, 0, h(9)), Err(Error::InvalidStatus));
}

#[ink::test]
fn refunds_are_not_available_while_the_campaign_is_still_funding() {
    let (mut c, a, id) = setup();
    back(&mut c, a.bob, id, 300);
    assert!(!c.is_refundable(id));
    as_user(a.bob);
    assert_eq!(c.claim_refund(id), Err(Error::NotRefundable));
}

#[ink::test]
fn a_milestone_cannot_be_submitted_twice() {
    let (mut c, a, id) = setup();
    back(&mut c, a.bob, id, 1_000);
    as_user(a.alice);
    c.submit_milestone(id, 0, h(9)).unwrap();
    assert_eq!(c.submit_milestone(id, 0, h(8)), Err(Error::InvalidStatus));
}

#[ink::test]
fn a_non_backer_cannot_vote_on_a_submitted_milestone() {
    let (mut c, a, id) = setup();
    back(&mut c, a.bob, id, 1_000);
    as_user(a.alice);
    c.submit_milestone(id, 0, h(9)).unwrap();
    as_user(a.charlie);
    assert_eq!(c.approve_milestone(id, 0), Err(Error::NotABacker));
    assert_eq!(c.reject_milestone(id, 0, h(7)), Err(Error::NotABacker));
}
