#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal commit-reveal auction. Records the winner only; no value is moved.

#[ink::contract]
mod sealed_bid_auction {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        BiddingClosed,
        NotRevealPhase,
        AlreadyCommitted,
        NoCommitment,
        Mismatch,
    }

    #[ink(storage)]
    pub struct SealedBidAuction {
        commit_end: BlockNumber,
        reveal_end: BlockNumber,
        commitments: Mapping<AccountId, [u8; 32]>,
        highest: Option<(AccountId, Balance)>,
    }

    impl SealedBidAuction {
        #[ink(constructor)]
        pub fn new(commit_end: BlockNumber, reveal_end: BlockNumber) -> Self {
            assert!(commit_end < reveal_end);
            Self { commit_end, reveal_end, commitments: Mapping::default(), highest: None }
        }

        #[ink(message)]
        pub fn commitment_for(&self, bidder: AccountId, amount: Balance, salt: u64) -> [u8; 32] {
            self.env().hash_encoded::<ink::env::hash::Blake2x256, _>(&(bidder, amount, salt))
        }

        #[ink(message)]
        pub fn commit(&mut self, commitment: [u8; 32]) -> Result<(), Error> {
            if self.env().block_number() > self.commit_end { return Err(Error::BiddingClosed); }
            let bidder = self.env().caller();
            if self.commitments.get(bidder).is_some() { return Err(Error::AlreadyCommitted); }
            self.commitments.insert(bidder, &commitment);
            Ok(())
        }

        #[ink(message)]
        pub fn reveal(&mut self, amount: Balance, salt: u64) -> Result<(), Error> {
            let now = self.env().block_number();
            if now <= self.commit_end || now > self.reveal_end { return Err(Error::NotRevealPhase); }
            let bidder = self.env().caller();
            let commitment = self.commitments.get(bidder).ok_or(Error::NoCommitment)?;
            if commitment != self.commitment_for(bidder, amount, salt) { return Err(Error::Mismatch); }
            self.commitments.remove(bidder);
            if self.highest.map_or(true, |(_, best)| amount > best) {
                self.highest = Some((bidder, amount));
            }
            Ok(())
        }

        #[ink(message)]
        pub fn highest_bid(&self) -> Option<(AccountId, Balance)> { self.highest }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn accounts() -> ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment> {
            ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
        }

        fn set_caller(caller: AccountId) {
            ink::env::test::set_caller::<ink::env::DefaultEnvironment>(caller);
        }

        fn set_block(block: BlockNumber) {
            ink::env::test::set_block_number::<ink::env::DefaultEnvironment>(block);
        }

        #[ink::test]
        fn highest_revealed_bid_wins() {
            let a = accounts();
            set_block(1);
            let mut c = SealedBidAuction::new(5, 10);
            set_caller(a.alice);
            c.commit(c.commitment_for(a.alice, 70, 1)).unwrap();
            set_caller(a.bob);
            c.commit(c.commitment_for(a.bob, 90, 2)).unwrap();
            set_block(6);
            c.reveal(90, 2).unwrap();
            set_caller(a.alice);
            c.reveal(70, 1).unwrap();
            assert_eq!(c.highest_bid(), Some((a.bob, 90)));
        }

        #[ink::test]
        fn phases_are_enforced() {
            let a = accounts();
            set_block(1);
            set_caller(a.alice);
            let mut c = SealedBidAuction::new(5, 10);
            c.commit(c.commitment_for(a.alice, 70, 1)).unwrap();
            assert_eq!(c.reveal(70, 1), Err(Error::NotRevealPhase));
            assert_eq!(c.commit([0; 32]), Err(Error::AlreadyCommitted));
            set_block(11);
            assert_eq!(c.reveal(70, 1), Err(Error::NotRevealPhase));
            set_caller(a.bob);
            assert_eq!(c.commit([0; 32]), Err(Error::BiddingClosed));
        }

        #[ink::test]
        fn wrong_or_missing_reveals_are_rejected() {
            let a = accounts();
            set_block(1);
            set_caller(a.alice);
            let mut c = SealedBidAuction::new(5, 10);
            c.commit(c.commitment_for(a.alice, 70, 1)).unwrap();
            set_block(6);
            assert_eq!(c.reveal(71, 1), Err(Error::Mismatch));
            set_caller(a.bob);
            assert_eq!(c.reveal(70, 1), Err(Error::NoCommitment));
            assert_eq!(c.highest_bid(), None);
        }
    }
}
