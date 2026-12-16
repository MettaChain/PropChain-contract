//! Additional market-lifecycle edge-case tests for the LMSR prediction market (#1598).
//! Only the public contract API is used.

use crate::lmsr_prediction_market::*;
use ink::primitives::Hash;

const FUNDING: u128 = 1_000_000;

type Accounts = ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment>;

fn accounts() -> Accounts {
    ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
}

fn set_caller(c: ink::primitives::AccountId) {
    ink::env::test::set_caller::<ink::env::DefaultEnvironment>(c);
}

fn set_value(v: u128) {
    ink::env::test::set_value_transferred::<ink::env::DefaultEnvironment>(v);
}

fn set_block(b: u32) {
    ink::env::test::set_block_number::<ink::env::DefaultEnvironment>(b);
}

fn question() -> Hash {
    Hash::from([1; 32])
}

/// Alice (the admin) creates a binary market resolving at block 100.
fn open_market() -> (LmsrPredictionMarket, Accounts, u64) {
    let a = accounts();
    set_caller(a.alice);
    set_block(1);
    let mut m = LmsrPredictionMarket::new();
    set_value(FUNDING);
    let id = m.create_market(question(), 2, 100).unwrap();
    (m, a, id)
}

#[ink::test]
fn market_creation_rejects_zero_funding_and_bad_parameters() {
    let a = accounts();
    set_caller(a.alice);
    set_block(1);
    let mut m = LmsrPredictionMarket::new();
    set_value(0);
    assert_eq!(m.create_market(question(), 2, 100), Err(Error::ZeroAmount));
    set_value(FUNDING);
    assert_eq!(m.create_market(question(), 1, 100), Err(Error::InvalidParameters));
    assert_eq!(m.create_market(question(), 5, 100), Err(Error::InvalidParameters));
    assert_eq!(m.create_market(question(), 2, 1), Err(Error::InvalidParameters));
}

#[ink::test]
fn a_new_market_starts_open_with_equal_prices() {
    let (m, _, id) = open_market();
    let market = m.get_market(id).unwrap();
    assert_eq!(market.status, MarketStatus::Open);
    assert_eq!(market.winning_outcome, None);
    assert_eq!(market.shares, vec![0, 0]);
    let p = m.get_prices(id).unwrap();
    assert!(p[0].abs_diff(p[1]) <= 5);
}

#[ink::test]
fn buying_rejects_invalid_outcome_zero_value_and_oversized_budget() {
    let (mut m, a, id) = open_market();
    set_caller(a.bob);
    set_value(1_000);
    assert_eq!(m.buy_shares(id, 2, 0), Err(Error::InvalidOutcome));
    assert_eq!(m.buy_shares(99, 0, 0), Err(Error::MarketNotFound));
    set_value(0);
    assert_eq!(m.buy_shares(id, 0, 0), Err(Error::ZeroAmount));
    // b is about 1_442_695, so 25 * b is about 36_067_000.
    set_value(100_000_000);
    assert_eq!(m.buy_shares(id, 0, 0), Err(Error::BudgetTooLarge));
}

#[ink::test]
fn buying_moves_the_price_and_blocks_later_liquidity_additions() {
    let (mut m, a, id) = open_market();
    set_caller(a.bob);
    set_value(100_000);
    let got = m.buy_shares(id, 0, 0).unwrap();
    assert!(got > 0);
    assert_eq!(m.get_holding(id, a.bob, 0), got);
    let p = m.get_prices(id).unwrap();
    assert!(p[0] > p[1]);
    set_value(1_000);
    assert_eq!(m.add_liquidity(id), Err(Error::TradingStarted));
}

#[ink::test]
fn selling_more_than_held_is_rejected() {
    let (mut m, a, id) = open_market();
    set_caller(a.bob);
    assert_eq!(m.sell_shares(id, 0, 0, 0), Err(Error::ZeroAmount));
    assert_eq!(m.sell_shares(id, 0, 1, 0), Err(Error::InsufficientShares));
}

#[ink::test]
fn only_the_admin_resolves_and_not_before_the_resolution_block() {
    let (mut m, a, id) = open_market();
    set_caller(a.bob);
    set_block(100);
    assert_eq!(m.resolve_market(id, 0), Err(Error::Unauthorized));
    set_caller(a.alice);
    set_block(99);
    assert_eq!(m.resolve_market(id, 0), Err(Error::ResolutionTooEarly));
    set_block(100);
    assert_eq!(m.resolve_market(id, 2), Err(Error::InvalidOutcome));
    assert_eq!(m.resolve_market(77, 0), Err(Error::MarketNotFound));
}

#[ink::test]
fn resolution_closes_trading_and_redemption_needs_winning_shares() {
    let (mut m, a, id) = open_market();
    set_caller(a.bob);
    assert_eq!(m.redeem_winnings(id), Err(Error::MarketNotResolved));
    set_caller(a.alice);
    set_block(100);
    m.resolve_market(id, 0).unwrap();
    let market = m.get_market(id).unwrap();
    assert_eq!((market.status, market.winning_outcome), (MarketStatus::Resolved, Some(0)));
    assert_eq!(m.resolve_market(id, 1), Err(Error::MarketNotOpen));
    set_caller(a.bob);
    set_value(1_000);
    assert_eq!(m.buy_shares(id, 0, 0), Err(Error::MarketNotOpen));
    assert_eq!(m.redeem_winnings(id), Err(Error::NothingToRedeem));
}
