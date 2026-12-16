#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal subscription ledger: subscribers record one payment per period. No value is moved.

#[ink::contract]
mod subscription_billing {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidPrice,
        Unauthorized,
        AlreadySubscribed,
        NotSubscribed,
        WrongAmount,
    }

    #[ink(storage)]
    pub struct SubscriptionBilling {
        merchant: AccountId,
        price: Balance,
        period: BlockNumber,
        paid_until: Mapping<AccountId, BlockNumber>,
    }

    impl SubscriptionBilling {
        #[ink(constructor)]
        pub fn new(price: Balance, period: BlockNumber) -> Self {
            Self { merchant: Self::env().caller(), price, period, paid_until: Mapping::default() }
        }

        #[ink(message)]
        pub fn set_price(&mut self, price: Balance) -> Result<(), Error> {
            if self.env().caller() != self.merchant { return Err(Error::Unauthorized); }
            if price == 0 { return Err(Error::InvalidPrice); }
            self.price = price;
            Ok(())
        }

        #[ink(message)]
        pub fn subscribe(&mut self, amount: Balance) -> Result<(), Error> {
            let caller = self.env().caller();
            if self.paid_until.get(caller).is_some() { return Err(Error::AlreadySubscribed); }
            if amount != self.price { return Err(Error::WrongAmount); }
            let until = self.env().block_number().saturating_add(self.period);
            self.paid_until.insert(caller, &until);
            Ok(())
        }

        #[ink(message)]
        pub fn renew(&mut self, amount: Balance) -> Result<(), Error> {
            let caller = self.env().caller();
            let current = self.paid_until.get(caller).ok_or(Error::NotSubscribed)?;
            if amount != self.price { return Err(Error::WrongAmount); }
            let until = current.max(self.env().block_number()).saturating_add(self.period);
            self.paid_until.insert(caller, &until);
            Ok(())
        }

        #[ink(message)]
        pub fn cancel(&mut self) -> Result<(), Error> {
            let caller = self.env().caller();
            if self.paid_until.get(caller).is_none() { return Err(Error::NotSubscribed); }
            self.paid_until.remove(caller);
            Ok(())
        }

        #[ink(message)]
        pub fn is_active(&self, who: AccountId) -> bool {
            self.paid_until.get(who).map_or(false, |until| self.env().block_number() < until)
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

        fn set_block(block: BlockNumber) {
            ink::env::test::set_block_number::<ink::env::DefaultEnvironment>(block);
        }

        #[ink::test]
        fn subscribe_and_renew_extend_access() {
            let a = accounts();
            set_caller(a.alice);
            set_block(0);
            let mut c = SubscriptionBilling::new(10, 100);
            set_caller(a.bob);
            c.subscribe(10).unwrap();
            c.renew(10).unwrap();
            set_block(150);
            assert!(c.is_active(a.bob));
            set_block(200);
            assert!(!c.is_active(a.bob));
        }

        #[ink::test]
        fn only_merchant_sets_price() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = SubscriptionBilling::new(10, 100);
            set_caller(a.bob);
            assert_eq!(c.set_price(1), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_subscriptions_are_rejected() {
            set_caller(accounts().alice);
            let mut c = SubscriptionBilling::new(10, 100);
            assert_eq!(c.renew(10), Err(Error::NotSubscribed));
            assert_eq!(c.subscribe(9), Err(Error::WrongAmount));
            c.subscribe(10).unwrap();
            assert_eq!(c.subscribe(10), Err(Error::AlreadySubscribed));
        }
    }
}
