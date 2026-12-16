#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal margin ledger: traders record collateral and open one leveraged position of up to 5x. No value is moved.

#[ink::contract]
mod margin_trading {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidAmount,
        TooMuchLeverage,
        PositionExists,
        NoPosition,
        InsufficientCollateral,
    }

    const MAX_LEVERAGE: u128 = 5;

    #[ink(storage)]
    pub struct MarginTrading {
        collateral: Mapping<AccountId, Balance>,
        positions: Mapping<AccountId, Balance>,
    }

    impl MarginTrading {
        #[ink(constructor)]
        pub fn new() -> Self { Self { collateral: Mapping::default(), positions: Mapping::default() } }

        #[ink(message)]
        pub fn deposit(&mut self, amount: Balance) -> Result<(), Error> {
            if amount == 0 { return Err(Error::InvalidAmount); }
            let caller = self.env().caller();
            let total = self.collateral_of(caller).checked_add(amount).ok_or(Error::InvalidAmount)?;
            self.collateral.insert(caller, &total);
            Ok(())
        }

        #[ink(message)]
        pub fn open_position(&mut self, size: Balance) -> Result<(), Error> {
            let caller = self.env().caller();
            if size == 0 { return Err(Error::InvalidAmount); }
            if self.positions.get(caller).is_some() { return Err(Error::PositionExists); }
            if size > self.collateral_of(caller).saturating_mul(MAX_LEVERAGE) { return Err(Error::TooMuchLeverage); }
            self.positions.insert(caller, &size);
            Ok(())
        }

        #[ink(message)]
        pub fn close_position(&mut self) -> Result<(), Error> {
            let caller = self.env().caller();
            if self.positions.get(caller).is_none() { return Err(Error::NoPosition); }
            self.positions.remove(caller);
            Ok(())
        }

        #[ink(message)]
        pub fn withdraw(&mut self, amount: Balance) -> Result<(), Error> {
            let caller = self.env().caller();
            if self.positions.get(caller).is_some() { return Err(Error::PositionExists); }
            let left = self.collateral_of(caller).checked_sub(amount).ok_or(Error::InsufficientCollateral)?;
            self.collateral.insert(caller, &left);
            Ok(())
        }

        #[ink(message)]
        pub fn collateral_of(&self, who: AccountId) -> Balance { self.collateral.get(who).unwrap_or(0) }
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
        fn open_close_and_withdraw() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = MarginTrading::new();
            c.deposit(100).unwrap();
            c.open_position(500).unwrap();
            c.close_position().unwrap();
            assert_eq!(c.withdraw(100), Ok(()));
            assert_eq!(c.collateral_of(a.alice), 0);
        }

        #[ink::test]
        fn leverage_and_open_position_guards() {
            set_caller(accounts().alice);
            let mut c = MarginTrading::new();
            c.deposit(100).unwrap();
            assert_eq!(c.open_position(501), Err(Error::TooMuchLeverage));
            c.open_position(100).unwrap();
            assert_eq!(c.open_position(1), Err(Error::PositionExists));
            assert_eq!(c.withdraw(1), Err(Error::PositionExists));
        }

        #[ink::test]
        fn invalid_requests_are_rejected() {
            set_caller(accounts().alice);
            let mut c = MarginTrading::new();
            assert_eq!(c.deposit(0), Err(Error::InvalidAmount));
            assert_eq!(c.close_position(), Err(Error::NoPosition));
            assert_eq!(c.withdraw(1), Err(Error::InsufficientCollateral));
        }
    }
}
