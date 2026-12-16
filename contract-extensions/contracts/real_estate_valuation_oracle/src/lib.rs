#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal valuation oracle: the admin approves appraisers, who publish the latest property valuation.

#[ink::contract]
mod real_estate_valuation_oracle {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Valuation {
        pub value: Balance,
        pub appraiser: AccountId,
        pub block: BlockNumber,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidValue,
    }

    #[ink(storage)]
    pub struct RealEstateValuationOracle {
        admin: AccountId,
        appraisers: Mapping<AccountId, bool>,
        valuations: Mapping<u64, Valuation>,
    }

    impl RealEstateValuationOracle {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self { admin: Self::env().caller(), appraisers: Mapping::default(), valuations: Mapping::default() }
        }

        #[ink(message)]
        pub fn set_appraiser(&mut self, who: AccountId, approved: bool) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            self.appraisers.insert(who, &approved);
            Ok(())
        }

        #[ink(message)]
        pub fn submit_valuation(&mut self, property_id: u64, value: Balance) -> Result<(), Error> {
            let appraiser = self.env().caller();
            if !self.appraisers.get(appraiser).unwrap_or(false) { return Err(Error::Unauthorized); }
            if value == 0 { return Err(Error::InvalidValue); }
            let block = self.env().block_number();
            self.valuations.insert(property_id, &Valuation { value, appraiser, block });
            Ok(())
        }

        #[ink(message)]
        pub fn valuation(&self, property_id: u64) -> Option<Valuation> { self.valuations.get(property_id) }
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
        fn approved_appraiser_publishes() {
            let a = accounts();
            set_caller(a.alice);
            set_block(7);
            let mut c = RealEstateValuationOracle::new();
            c.set_appraiser(a.bob, true).unwrap();
            set_caller(a.bob);
            assert_eq!(c.submit_valuation(1, 500), Ok(()));
            assert_eq!(c.valuation(1), Some(Valuation { value: 500, appraiser: a.bob, block: 7 }));
        }

        #[ink::test]
        fn unapproved_accounts_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RealEstateValuationOracle::new();
            set_caller(a.bob);
            assert_eq!(c.set_appraiser(a.bob, true), Err(Error::Unauthorized));
            assert_eq!(c.submit_valuation(1, 500), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn zero_value_and_revoked_appraiser_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RealEstateValuationOracle::new();
            c.set_appraiser(a.alice, true).unwrap();
            assert_eq!(c.submit_valuation(1, 0), Err(Error::InvalidValue));
            c.set_appraiser(a.alice, false).unwrap();
            assert_eq!(c.submit_valuation(1, 5), Err(Error::Unauthorized));
            assert_eq!(c.valuation(1), None);
        }
    }
}
