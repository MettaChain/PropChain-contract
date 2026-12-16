#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal rental agreement: a landlord proposes, the named tenant accepts, either party ends it.

#[ink::contract]
mod rental_agreement {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Agreement {
        pub landlord: AccountId,
        pub tenant: AccountId,
        pub rent: Balance,
        pub accepted: bool,
        pub ended: bool,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidTerms,
        NotFound,
        WrongState,
    }

    #[ink(storage)]
    pub struct RentalAgreement {
        next_id: u64,
        agreements: Mapping<u64, Agreement>,
    }

    impl RentalAgreement {
        #[ink(constructor)]
        pub fn new() -> Self { Self { next_id: 0, agreements: Mapping::default() } }

        #[ink(message)]
        pub fn propose(&mut self, tenant: AccountId, rent: Balance) -> Result<u64, Error> {
            let landlord = self.env().caller();
            if rent == 0 || tenant == landlord { return Err(Error::InvalidTerms); }
            let id = self.next_id;
            self.next_id = id.saturating_add(1);
            self.agreements.insert(id, &Agreement { landlord, tenant, rent, accepted: false, ended: false });
            Ok(id)
        }

        #[ink(message)]
        pub fn accept(&mut self, id: u64) -> Result<(), Error> {
            let mut agreement = self.agreements.get(id).ok_or(Error::NotFound)?;
            if self.env().caller() != agreement.tenant { return Err(Error::Unauthorized); }
            if agreement.accepted || agreement.ended { return Err(Error::WrongState); }
            agreement.accepted = true;
            self.agreements.insert(id, &agreement);
            Ok(())
        }

        #[ink(message)]
        pub fn end(&mut self, id: u64) -> Result<(), Error> {
            let mut agreement = self.agreements.get(id).ok_or(Error::NotFound)?;
            let caller = self.env().caller();
            if caller != agreement.landlord && caller != agreement.tenant { return Err(Error::Unauthorized); }
            if agreement.ended { return Err(Error::WrongState); }
            agreement.ended = true;
            self.agreements.insert(id, &agreement);
            Ok(())
        }

        #[ink(message)]
        pub fn get_agreement(&self, id: u64) -> Option<Agreement> { self.agreements.get(id) }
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
        fn tenant_accepts_and_landlord_ends() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentalAgreement::new();
            let id = c.propose(a.bob, 10).unwrap();
            set_caller(a.bob);
            assert_eq!(c.accept(id), Ok(()));
            set_caller(a.alice);
            assert_eq!(c.end(id), Ok(()));
            assert!(c.get_agreement(id).unwrap().ended);
        }

        #[ink::test]
        fn strangers_cannot_accept_or_end() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentalAgreement::new();
            let id = c.propose(a.bob, 10).unwrap();
            set_caller(a.charlie);
            assert_eq!(c.accept(id), Err(Error::Unauthorized));
            assert_eq!(c.end(id), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_terms_and_states_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = RentalAgreement::new();
            assert_eq!(c.propose(a.bob, 0), Err(Error::InvalidTerms));
            assert_eq!(c.propose(a.alice, 10), Err(Error::InvalidTerms));
            assert_eq!(c.accept(9), Err(Error::NotFound));
            let id = c.propose(a.bob, 10).unwrap();
            c.end(id).unwrap();
            assert_eq!(c.end(id), Err(Error::WrongState));
            set_caller(a.bob);
            assert_eq!(c.accept(id), Err(Error::WrongState));
        }
    }
}
