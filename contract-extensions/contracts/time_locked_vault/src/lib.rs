#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal time-locked vault ledger: a deposit can be released to its owner only after the unlock block. No value is moved.

#[ink::contract]
mod time_locked_vault {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Lock {
        pub owner: AccountId,
        pub amount: Balance,
        pub unlock_at: BlockNumber,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidDeposit,
        NotFound,
        Unauthorized,
        StillLocked,
    }

    #[ink(storage)]
    pub struct TimeLockedVault {
        next_id: u64,
        locks: Mapping<u64, Lock>,
    }

    impl TimeLockedVault {
        #[ink(constructor)]
        pub fn new() -> Self { Self { next_id: 0, locks: Mapping::default() } }

        #[ink(message)]
        pub fn lock(&mut self, amount: Balance, unlock_at: BlockNumber) -> Result<u64, Error> {
            if amount == 0 || unlock_at <= self.env().block_number() { return Err(Error::InvalidDeposit); }
            let id = self.next_id;
            self.next_id = id.saturating_add(1);
            let owner = self.env().caller();
            self.locks.insert(id, &Lock { owner, amount, unlock_at });
            Ok(id)
        }

        #[ink(message)]
        pub fn release(&mut self, id: u64) -> Result<Balance, Error> {
            let lock = self.locks.get(id).ok_or(Error::NotFound)?;
            if self.env().caller() != lock.owner { return Err(Error::Unauthorized); }
            if self.env().block_number() < lock.unlock_at { return Err(Error::StillLocked); }
            self.locks.remove(id);
            Ok(lock.amount)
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
        fn owner_releases_after_unlock() {
            set_caller(accounts().alice);
            set_block(0);
            let mut c = TimeLockedVault::new();
            let id = c.lock(50, 10).unwrap();
            set_block(10);
            assert_eq!(c.release(id), Ok(50));
            assert_eq!(c.release(id), Err(Error::NotFound));
        }

        #[ink::test]
        fn early_and_foreign_releases_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            set_block(0);
            let mut c = TimeLockedVault::new();
            let id = c.lock(50, 10).unwrap();
            assert_eq!(c.release(id), Err(Error::StillLocked));
            set_block(10);
            set_caller(a.bob);
            assert_eq!(c.release(id), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_locks_are_rejected() {
            set_caller(accounts().alice);
            set_block(5);
            let mut c = TimeLockedVault::new();
            assert_eq!(c.lock(0, 10), Err(Error::InvalidDeposit));
            assert_eq!(c.lock(1, 5), Err(Error::InvalidDeposit));
        }
    }
}
