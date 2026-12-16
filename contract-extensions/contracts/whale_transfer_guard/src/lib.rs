#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal transfer-limit checker that a token contract could consult.

#[ink::contract]
mod whale_transfer_guard {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidLimit,
        LimitExceeded,
    }

    #[ink(storage)]
    pub struct WhaleTransferGuard {
        admin: AccountId,
        limit: Balance,
        exempt: Mapping<AccountId, bool>,
    }

    impl WhaleTransferGuard {
        #[ink(constructor)]
        pub fn new(limit: Balance) -> Self {
            Self { admin: Self::env().caller(), limit, exempt: Mapping::default() }
        }

        #[ink(message)]
        pub fn set_limit(&mut self, limit: Balance) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            if limit == 0 { return Err(Error::InvalidLimit); }
            self.limit = limit;
            Ok(())
        }

        #[ink(message)]
        pub fn set_exempt(&mut self, who: AccountId, exempt: bool) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            self.exempt.insert(who, &exempt);
            Ok(())
        }

        #[ink(message)]
        pub fn check_transfer(&self, from: AccountId, amount: Balance) -> Result<(), Error> {
            if amount > self.limit && !self.exempt.get(from).unwrap_or(false) { return Err(Error::LimitExceeded); }
            Ok(())
        }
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
        fn transfers_within_limit_or_exempt_pass() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = WhaleTransferGuard::new(100);
            assert_eq!(c.check_transfer(a.bob, 100), Ok(()));
            c.set_exempt(a.bob, true).unwrap();
            assert_eq!(c.check_transfer(a.bob, 1_000), Ok(()));
        }

        #[ink::test]
        fn large_transfers_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let c = WhaleTransferGuard::new(100);
            assert_eq!(c.check_transfer(a.bob, 101), Err(Error::LimitExceeded));
        }

        #[ink::test]
        fn only_admin_configures_and_zero_limit_is_invalid() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = WhaleTransferGuard::new(100);
            assert_eq!(c.set_limit(0), Err(Error::InvalidLimit));
            set_caller(a.bob);
            assert_eq!(c.set_limit(1), Err(Error::Unauthorized));
            assert_eq!(c.set_exempt(a.bob, true), Err(Error::Unauthorized));
        }
    }
}
