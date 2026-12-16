#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal insurance pool ledger: members record contributions, the admin approves claims. No value is moved.

#[ink::contract]
mod insurance_pool {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidAmount,
        NotMember,
        InsufficientFunds,
    }

    #[ink(storage)]
    pub struct InsurancePool {
        admin: AccountId,
        reserve: Balance,
        contributions: Mapping<AccountId, Balance>,
    }

    impl InsurancePool {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self { admin: Self::env().caller(), reserve: 0, contributions: Mapping::default() }
        }

        #[ink(message)]
        pub fn contribute(&mut self, amount: Balance) -> Result<(), Error> {
            if amount == 0 { return Err(Error::InvalidAmount); }
            let member = self.env().caller();
            self.reserve = self.reserve.checked_add(amount).ok_or(Error::InvalidAmount)?;
            let total = self.contribution_of(member).saturating_add(amount);
            self.contributions.insert(member, &total);
            Ok(())
        }

        #[ink(message)]
        pub fn approve_claim(&mut self, member: AccountId, amount: Balance) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            if amount == 0 { return Err(Error::InvalidAmount); }
            if self.contribution_of(member) == 0 { return Err(Error::NotMember); }
            self.reserve = self.reserve.checked_sub(amount).ok_or(Error::InsufficientFunds)?;
            Ok(())
        }

        #[ink(message)]
        pub fn reserve(&self) -> Balance { self.reserve }

        #[ink(message)]
        pub fn contribution_of(&self, member: AccountId) -> Balance { self.contributions.get(member).unwrap_or(0) }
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
        fn contribution_funds_an_approved_claim() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = InsurancePool::new();
            set_caller(a.bob);
            c.contribute(100).unwrap();
            set_caller(a.alice);
            c.approve_claim(a.bob, 40).unwrap();
            assert_eq!(c.reserve(), 60);
        }

        #[ink::test]
        fn only_admin_approves_claims() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = InsurancePool::new();
            set_caller(a.bob);
            c.contribute(100).unwrap();
            assert_eq!(c.approve_claim(a.bob, 1), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_claims_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = InsurancePool::new();
            assert_eq!(c.contribute(0), Err(Error::InvalidAmount));
            assert_eq!(c.approve_claim(a.bob, 1), Err(Error::NotMember));
            c.contribute(10).unwrap();
            assert_eq!(c.approve_claim(a.alice, 11), Err(Error::InsufficientFunds));
        }
    }
}
