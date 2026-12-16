#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal identity registry: each account manages the hash of its own identity document.

#[ink::contract]
mod decentralized_identity {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        AlreadyRegistered,
        NotRegistered,
        InvalidDocument,
    }

    #[ink(storage)]
    pub struct DecentralizedIdentity {
        documents: Mapping<AccountId, [u8; 32]>,
    }

    impl DecentralizedIdentity {
        #[ink(constructor)]
        pub fn new() -> Self { Self { documents: Mapping::default() } }

        #[ink(message)]
        pub fn register(&mut self, document: [u8; 32]) -> Result<(), Error> {
            let caller = self.env().caller();
            if document == [0; 32] { return Err(Error::InvalidDocument); }
            if self.documents.get(caller).is_some() { return Err(Error::AlreadyRegistered); }
            self.documents.insert(caller, &document);
            Ok(())
        }

        #[ink(message)]
        pub fn update(&mut self, document: [u8; 32]) -> Result<(), Error> {
            let caller = self.env().caller();
            if document == [0; 32] { return Err(Error::InvalidDocument); }
            if self.documents.get(caller).is_none() { return Err(Error::NotRegistered); }
            self.documents.insert(caller, &document);
            Ok(())
        }

        #[ink(message)]
        pub fn revoke(&mut self) -> Result<(), Error> {
            let caller = self.env().caller();
            if self.documents.get(caller).is_none() { return Err(Error::NotRegistered); }
            self.documents.remove(caller);
            Ok(())
        }

        #[ink(message)]
        pub fn document_of(&self, who: AccountId) -> Option<[u8; 32]> { self.documents.get(who) }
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
        fn register_update_revoke() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = DecentralizedIdentity::new();
            c.register([1; 32]).unwrap();
            c.update([2; 32]).unwrap();
            assert_eq!(c.document_of(a.alice), Some([2; 32]));
            c.revoke().unwrap();
            assert_eq!(c.document_of(a.alice), None);
        }

        #[ink::test]
        fn other_accounts_cannot_touch_an_identity() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = DecentralizedIdentity::new();
            c.register([1; 32]).unwrap();
            set_caller(a.bob);
            assert_eq!(c.update([2; 32]), Err(Error::NotRegistered));
            assert_eq!(c.revoke(), Err(Error::NotRegistered));
            assert_eq!(c.document_of(a.alice), Some([1; 32]));
        }

        #[ink::test]
        fn invalid_and_duplicate_registration_are_rejected() {
            set_caller(accounts().alice);
            let mut c = DecentralizedIdentity::new();
            assert_eq!(c.register([0; 32]), Err(Error::InvalidDocument));
            c.register([1; 32]).unwrap();
            assert_eq!(c.register([3; 32]), Err(Error::AlreadyRegistered));
        }
    }

    #[cfg(test)]
    mod prismn_coverage_tests {
        use super::*;

        fn accounts() -> ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment> {
            ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
        }
        fn set_caller(caller: AccountId) {
            ink::env::test::set_caller::<ink::env::DefaultEnvironment>(caller);
        }

        #[ink::test]
        fn update_rejects_zero_document() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = DecentralizedIdentity::new();
            c.register([1; 32]).unwrap();
            assert_eq!(c.update([0; 32]), Err(Error::InvalidDocument));
            assert_eq!(c.document_of(a.alice), Some([1; 32]));
        }

        #[ink::test]
        fn revoke_twice_fails_and_allows_reregistration() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = DecentralizedIdentity::new();
            c.register([1; 32]).unwrap();
            c.revoke().unwrap();
            assert_eq!(c.revoke(), Err(Error::NotRegistered));
            c.register([5; 32]).unwrap();
            assert_eq!(c.document_of(a.alice), Some([5; 32]));
        }

        #[ink::test]
        fn identities_are_independent_per_account() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = DecentralizedIdentity::new();
            c.register([1; 32]).unwrap();
            set_caller(a.bob);
            c.register([2; 32]).unwrap();
            assert_eq!(c.document_of(a.alice), Some([1; 32]));
            assert_eq!(c.document_of(a.bob), Some([2; 32]));
            assert_eq!(c.document_of(a.charlie), None);
        }
    }
}
