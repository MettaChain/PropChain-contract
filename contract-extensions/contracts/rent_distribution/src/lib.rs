#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal rent split ledger between two co-owners, in basis points. No value is moved.

#[ink::contract]
mod rent_distribution {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidSplit,
        InvalidAmount,
    }

    #[ink(storage)]
    pub struct RentDistribution {
        manager: AccountId,
        first: AccountId,
        second: AccountId,
        first_bps: u32,
        balances: Mapping<AccountId, Balance>,
    }

    impl RentDistribution {
        #[ink(constructor)]
        pub fn new(first: AccountId, second: AccountId) -> Self {
            Self { manager: Self::env().caller(), first, second, first_bps: 5_000, balances: Mapping::default() }
        }

        #[ink(message)]
        pub fn set_split(&mut self, first_bps: u32) -> Result<(), Error> {
            if self.env().caller() != self.manager { return Err(Error::Unauthorized); }
            if first_bps > 10_000 { return Err(Error::InvalidSplit); }
            self.first_bps = first_bps;
            Ok(())
        }

        #[ink(message)]
        pub fn record_rent(&mut self, amount: Balance) -> Result<(), Error> {
            if self.env().caller() != self.manager { return Err(Error::Unauthorized); }
            if amount == 0 { return Err(Error::InvalidAmount); }
            let first_cut = amount.checked_mul(u128::from(self.first_bps)).ok_or(Error::InvalidAmount)? / 10_000;
            let first_total = self.balance_of(self.first).saturating_add(first_cut);
            self.balances.insert(self.first, &first_total);
            let second_total = self.balance_of(self.second).saturating_add(amount - first_cut);
            self.balances.insert(self.second, &second_total);
            Ok(())
        }

        #[ink(message)]
        pub fn balance_of(&self, who: AccountId) -> Balance { self.balances.get(who).unwrap_or(0) }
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
        fn rent_is_split_without_losing_remainders() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentDistribution::new(a.bob, a.charlie);
            c.set_split(3_000).unwrap();
            c.record_rent(101).unwrap();
            assert_eq!(c.balance_of(a.bob), 30);
            assert_eq!(c.balance_of(a.charlie), 71);
        }

        #[ink::test]
        fn only_manager_can_change_or_record() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentDistribution::new(a.bob, a.charlie);
            set_caller(a.bob);
            assert_eq!(c.set_split(10_000), Err(Error::Unauthorized));
            assert_eq!(c.record_rent(1), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_input_is_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentDistribution::new(a.bob, a.charlie);
            assert_eq!(c.set_split(10_001), Err(Error::InvalidSplit));
            assert_eq!(c.record_rent(0), Err(Error::InvalidAmount));
        }
    }
}
