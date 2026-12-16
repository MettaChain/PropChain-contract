#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal reputation system: each account may rate another once, from 1 to 5.

#[ink::contract]
mod reputation_system {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidScore,
        SelfRating,
        AlreadyRated,
    }

    #[ink(storage)]
    pub struct ReputationSystem {
        rated: Mapping<(AccountId, AccountId), bool>,
        totals: Mapping<AccountId, (u64, u64)>,
    }

    impl ReputationSystem {
        #[ink(constructor)]
        pub fn new() -> Self { Self { rated: Mapping::default(), totals: Mapping::default() } }

        #[ink(message)]
        pub fn rate(&mut self, subject: AccountId, score: u8) -> Result<(), Error> {
            let rater = self.env().caller();
            if rater == subject { return Err(Error::SelfRating); }
            if !(1..=5).contains(&score) { return Err(Error::InvalidScore); }
            if self.rated.get((rater, subject)).unwrap_or(false) { return Err(Error::AlreadyRated); }
            self.rated.insert((rater, subject), &true);
            let (sum, count) = self.reputation(subject);
            self.totals.insert(subject, &(sum.saturating_add(u64::from(score)), count.saturating_add(1)));
            Ok(())
        }

        /// Returns (sum of scores, number of ratings).
        #[ink(message)]
        pub fn reputation(&self, subject: AccountId) -> (u64, u64) { self.totals.get(subject).unwrap_or((0, 0)) }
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

        #[ink::test]
        fn ratings_accumulate() {
            let a = accounts();
            let mut c = ReputationSystem::new();
            set_caller(a.alice);
            c.rate(a.charlie, 5).unwrap();
            set_caller(a.bob);
            c.rate(a.charlie, 3).unwrap();
            assert_eq!(c.reputation(a.charlie), (8, 2));
        }

        #[ink::test]
        fn self_and_repeat_ratings_are_rejected() {
            let a = accounts();
            let mut c = ReputationSystem::new();
            set_caller(a.alice);
            assert_eq!(c.rate(a.alice, 5), Err(Error::SelfRating));
            c.rate(a.bob, 4).unwrap();
            assert_eq!(c.rate(a.bob, 1), Err(Error::AlreadyRated));
        }

        #[ink::test]
        fn out_of_range_scores_are_rejected() {
            let a = accounts();
            let mut c = ReputationSystem::new();
            set_caller(a.alice);
            assert_eq!(c.rate(a.bob, 0), Err(Error::InvalidScore));
            assert_eq!(c.rate(a.bob, 6), Err(Error::InvalidScore));
            assert_eq!(c.reputation(a.bob), (0, 0));
        }
    }
}
