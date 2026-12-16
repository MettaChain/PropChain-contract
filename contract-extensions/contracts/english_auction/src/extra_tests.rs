//! Additional bid/settlement edge-case tests for the English auction (#1597).

use crate::english_auction::*;

type Accounts = ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment>;

fn accounts() -> Accounts {
    ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
}

fn set_block(b: u32) {
    ink::env::test::set_block_number::<ink::env::DefaultEnvironment>(b);
}

fn set_caller(c: ink::primitives::AccountId) {
    ink::env::test::set_caller::<ink::env::DefaultEnvironment>(c);
}

fn set_value(v: u128) {
    ink::env::test::set_value_transferred::<ink::env::DefaultEnvironment>(v);
}

#[ink::test]
fn a_bid_below_the_minimum_is_rejected() {
    let a = accounts();
    set_block(1);
    let mut auction = EnglishAuction::new(a.alice, 100, 10, 50);
    set_caller(a.bob);
    set_value(99);
    assert_eq!(auction.bid(), Err(Error::BidTooLow));
    assert_eq!(auction.get_highest_bid(), (None, 0));
}

#[ink::test]
fn a_bid_of_exactly_the_increment_outbids_and_updates_history() {
    let a = accounts();
    set_block(1);
    let mut auction = EnglishAuction::new(a.alice, 100, 10, 50);
    set_caller(a.bob);
    set_value(100);
    auction.bid().unwrap();
    set_caller(a.charlie);
    set_value(110);
    auction.bid().unwrap();
    assert_eq!(auction.get_highest_bid(), (Some(a.charlie), 110));
    assert_eq!(auction.get_bid(a.bob), Some(100));
    assert_eq!(auction.get_bid(a.charlie), Some(110));
}

#[ink::test]
fn bidding_after_the_end_block_is_rejected() {
    let a = accounts();
    set_block(1);
    let mut auction = EnglishAuction::new(a.alice, 100, 10, 50);
    assert_eq!(auction.end_block(), 51);
    set_block(52);
    set_caller(a.bob);
    set_value(100);
    assert_eq!(auction.bid(), Err(Error::AuctionEnded));
    assert!(!auction.is_active());
}

#[ink::test]
fn settlement_before_the_end_block_is_rejected() {
    let a = accounts();
    set_block(1);
    let mut auction = EnglishAuction::new(a.alice, 100, 10, 50);
    set_caller(a.bob);
    set_value(100);
    auction.bid().unwrap();
    assert_eq!(auction.end_auction(), Err(Error::AuctionNotEnded));
    assert!(auction.is_active());
}

#[ink::test]
fn an_auction_cannot_be_settled_twice() {
    let a = accounts();
    set_block(1);
    let mut auction = EnglishAuction::new(a.alice, 100, 10, 50);
    set_caller(a.bob);
    set_value(100);
    auction.bid().unwrap();
    set_block(60);
    auction.end_auction().unwrap();
    assert_eq!(auction.end_auction(), Err(Error::AlreadyEnded));
}

#[ink::test]
fn only_the_seller_can_cancel_and_a_cancelled_auction_rejects_bids() {
    let a = accounts();
    set_block(1);
    let mut auction = EnglishAuction::new(a.alice, 100, 10, 50);
    set_caller(a.bob);
    assert_eq!(auction.cancel_auction(), Err(Error::Unauthorized));
    set_caller(a.alice);
    auction.cancel_auction().unwrap();
    assert_eq!(auction.cancel_auction(), Err(Error::AlreadyCancelled));
    set_caller(a.bob);
    set_value(100);
    assert_eq!(auction.bid(), Err(Error::AlreadyCancelled));
    assert!(!auction.is_active());
}
