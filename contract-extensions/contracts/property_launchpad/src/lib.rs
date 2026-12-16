#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal launchpad ledger: the owner opens a raise, anyone records commitments up to the cap. No value is moved.

#[ink::contract]
mod property_launchpad {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Raise {
        pub cap: Balance,
        pub raised: Balance,
        pub open: bool,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidAmount,
        NotFound,
        Closed,
        CapExceeded,
    }

    #[ink(storage)]
    pub struct PropertyLaunchpad {
        owner: AccountId,
        next_id: u32,
        raises: Mapping<u32, Raise>,
        commitments: Mapping<(u32, AccountId), Balance>,
    }

    impl PropertyLaunchpad {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self { owner: Self::env().caller(), next_id: 0, raises: Mapping::default(), commitments: Mapping::default() }
        }

        #[ink(message)]
        pub fn open_raise(&mut self, cap: Balance) -> Result<u32, Error> {
            if self.env().caller() != self.owner { return Err(Error::Unauthorized); }
            if cap == 0 { return Err(Error::InvalidAmount); }
            let id = self.next_id;
            self.next_id = id.saturating_add(1);
            self.raises.insert(id, &Raise { cap, raised: 0, open: true });
            Ok(id)
        }

        #[ink(message)]
        pub fn commit(&mut self, id: u32, amount: Balance) -> Result<(), Error> {
            let mut raise = self.raises.get(id).ok_or(Error::NotFound)?;
            if !raise.open { return Err(Error::Closed); }
            if amount == 0 { return Err(Error::InvalidAmount); }
            let raised = raise.raised.checked_add(amount).ok_or(Error::CapExceeded)?;
            if raised > raise.cap { return Err(Error::CapExceeded); }
            raise.raised = raised;
            self.raises.insert(id, &raise);
            let caller = self.env().caller();
            let total = self.commitment_of(id, caller).saturating_add(amount);
            self.commitments.insert((id, caller), &total);
            Ok(())
        }

        #[ink(message)]
        pub fn close_raise(&mut self, id: u32) -> Result<(), Error> {
            if self.env().caller() != self.owner { return Err(Error::Unauthorized); }
            let mut raise = self.raises.get(id).ok_or(Error::NotFound)?;
            raise.open = false;
            self.raises.insert(id, &raise);
            Ok(())
        }

        #[ink(message)]
        pub fn get_raise(&self, id: u32) -> Option<Raise> { self.raises.get(id) }

        #[ink(message)]
        pub fn commitment_of(&self, id: u32, who: AccountId) -> Balance {
            self.commitments.get((id, who)).unwrap_or(0)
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
        fn commitments_are_recorded() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = PropertyLaunchpad::new();
            let id = c.open_raise(100).unwrap();
            set_caller(a.bob);
            assert_eq!(c.commit(id, 40), Ok(()));
            assert_eq!(c.commit(id, 60), Ok(()));
            assert_eq!(c.commitment_of(id, a.bob), 100);
        }

        #[ink::test]
        fn only_owner_manages_raises() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = PropertyLaunchpad::new();
            let id = c.open_raise(100).unwrap();
            set_caller(a.bob);
            assert_eq!(c.open_raise(1), Err(Error::Unauthorized));
            assert_eq!(c.close_raise(id), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_commitments_are_rejected() {
            set_caller(accounts().alice);
            let mut c = PropertyLaunchpad::new();
            assert_eq!(c.open_raise(0), Err(Error::InvalidAmount));
            let id = c.open_raise(100).unwrap();
            assert_eq!(c.commit(9, 1), Err(Error::NotFound));
            assert_eq!(c.commit(id, 0), Err(Error::InvalidAmount));
            assert_eq!(c.commit(id, 101), Err(Error::CapExceeded));
            c.close_raise(id).unwrap();
            assert_eq!(c.commit(id, 1), Err(Error::Closed));
        }
    }
}
