#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal document registry keyed by content hash; the registrant can revoke.

#[ink::contract]
mod document_registry {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Record {
        pub registrant: AccountId,
        pub revoked: bool,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        AlreadyRegistered,
        NotFound,
        InvalidHash,
    }

    #[ink(storage)]
    pub struct DocumentRegistry {
        records: Mapping<[u8; 32], Record>,
    }

    impl DocumentRegistry {
        #[ink(constructor)]
        pub fn new() -> Self { Self { records: Mapping::default() } }

        #[ink(message)]
        pub fn register(&mut self, hash: [u8; 32]) -> Result<(), Error> {
            if hash == [0; 32] { return Err(Error::InvalidHash); }
            if self.records.get(hash).is_some() { return Err(Error::AlreadyRegistered); }
            let registrant = self.env().caller();
            self.records.insert(hash, &Record { registrant, revoked: false });
            Ok(())
        }

        #[ink(message)]
        pub fn revoke(&mut self, hash: [u8; 32]) -> Result<(), Error> {
            let mut record = self.records.get(hash).ok_or(Error::NotFound)?;
            if self.env().caller() != record.registrant { return Err(Error::Unauthorized); }
            record.revoked = true;
            self.records.insert(hash, &record);
            Ok(())
        }

        #[ink(message)]
        pub fn is_valid(&self, hash: [u8; 32]) -> bool { self.records.get(hash).map_or(false, |r| !r.revoked) }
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
        fn register_and_revoke() {
            set_caller(accounts().alice);
            let mut c = DocumentRegistry::new();
            c.register([1; 32]).unwrap();
            assert!(c.is_valid([1; 32]));
            c.revoke([1; 32]).unwrap();
            assert!(!c.is_valid([1; 32]));
        }

        #[ink::test]
        fn only_registrant_can_revoke() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = DocumentRegistry::new();
            c.register([1; 32]).unwrap();
            set_caller(a.bob);
            assert_eq!(c.revoke([1; 32]), Err(Error::Unauthorized));
            assert!(c.is_valid([1; 32]));
        }

        #[ink::test]
        fn invalid_duplicate_and_unknown_hashes_are_rejected() {
            set_caller(accounts().alice);
            let mut c = DocumentRegistry::new();
            assert_eq!(c.register([0; 32]), Err(Error::InvalidHash));
            c.register([1; 32]).unwrap();
            assert_eq!(c.register([1; 32]), Err(Error::AlreadyRegistered));
            assert_eq!(c.revoke([2; 32]), Err(Error::NotFound));
        }
    }
}
