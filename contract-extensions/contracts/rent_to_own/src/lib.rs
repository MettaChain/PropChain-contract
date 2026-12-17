#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal rent-to-own ledger: recorded tenant payments accumulate towards a price. No value is moved.

#[ink::contract]
mod rent_to_own {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidTerms,
        AlreadyOwned,
    }

    #[ink(storage)]
    pub struct RentToOwn {
        seller: AccountId,
        tenant: AccountId,
        price: Balance,
        paid: Balance,
    }

    impl RentToOwn {
        #[ink(constructor)]
        pub fn new(tenant: AccountId, price: Balance) -> Self {
            Self { seller: Self::env().caller(), tenant, price, paid: 0 }
        }

        /// The seller confirms a payment received from the tenant.
        #[ink(message)]
        pub fn record_payment(&mut self, amount: Balance) -> Result<(), Error> {
            if self.env().caller() != self.seller { return Err(Error::Unauthorized); }
            if self.is_owned() { return Err(Error::AlreadyOwned); }
            if amount == 0 || amount > self.price - self.paid { return Err(Error::InvalidTerms); }
            self.paid += amount;
            Ok(())
        }

        #[ink(message)]
        pub fn remaining(&self) -> Balance { self.price - self.paid }

        #[ink(message)]
        pub fn is_owned(&self) -> bool { self.price > 0 && self.paid == self.price }

        #[ink(message)]
        pub fn owner(&self) -> AccountId { if self.is_owned() { self.tenant } else { self.seller } }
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
        fn ownership_transfers_once_paid() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentToOwn::new(a.bob, 100);
            c.record_payment(60).unwrap();
            assert_eq!(c.owner(), a.alice);
            c.record_payment(40).unwrap();
            assert_eq!(c.owner(), a.bob);
        }

        #[ink::test]
        fn only_seller_records_payments() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentToOwn::new(a.bob, 100);
            set_caller(a.bob);
            assert_eq!(c.record_payment(100), Err(Error::Unauthorized));
            assert_eq!(c.remaining(), 100);
        }

        #[ink::test]
        fn invalid_payments_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentToOwn::new(a.bob, 100);
            assert_eq!(c.record_payment(0), Err(Error::InvalidTerms));
            assert_eq!(c.record_payment(101), Err(Error::InvalidTerms));
            c.record_payment(100).unwrap();
            assert_eq!(c.record_payment(1), Err(Error::AlreadyOwned));
        }
    }

    #[cfg(test)]
    mod baseline_tests {
        use super::*;
        use ink::env::{test, DefaultEnvironment};

        fn accounts() -> test::DefaultAccounts<DefaultEnvironment> {
            test::default_accounts::<DefaultEnvironment>()
        }

        fn caller(who: AccountId) {
            test::set_caller::<DefaultEnvironment>(who);
        }

        #[ink::test]
        fn a_partial_payment_reduces_the_balance_without_transferring() {
            let a = accounts();
            caller(a.alice);
            let mut c = RentToOwn::new(a.bob, 100);
            assert_eq!(c.record_payment(30), Ok(()));
            assert_eq!(c.remaining(), 70);
            assert!(!c.is_owned());
            assert_eq!(c.owner(), a.alice);
        }

        #[ink::test]
        fn overpaying_the_remainder_is_rejected() {
            let a = accounts();
            caller(a.alice);
            let mut c = RentToOwn::new(a.bob, 100);
            c.record_payment(90).unwrap();
            assert_eq!(c.record_payment(11), Err(Error::InvalidTerms));
            assert_eq!(c.remaining(), 10);
        }

        #[ink::test]
        fn a_zero_price_agreement_can_never_be_paid_or_owned() {
            let a = accounts();
            caller(a.alice);
            let mut c = RentToOwn::new(a.bob, 0);
            assert!(!c.is_owned());
            assert_eq!(c.record_payment(1), Err(Error::InvalidTerms));
        }
    }
}
