#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal liquidity mining ledger: the admin records providers' liquidity and reward grants. No value is moved.

#[ink::contract]
mod liquidity_mining {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidAmount,
        NotProvider,
        BudgetExceeded,
        NothingToClaim,
    }

    #[ink(storage)]
    pub struct LiquidityMining {
        admin: AccountId,
        budget: Balance,
        liquidity: Mapping<AccountId, Balance>,
        rewards: Mapping<AccountId, Balance>,
    }

    impl LiquidityMining {
        #[ink(constructor)]
        pub fn new(budget: Balance) -> Self {
            Self { admin: Self::env().caller(), budget, liquidity: Mapping::default(), rewards: Mapping::default() }
        }

        #[ink(message)]
        pub fn record_liquidity(&mut self, provider: AccountId, amount: Balance) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            self.liquidity.insert(provider, &amount);
            Ok(())
        }

        #[ink(message)]
        pub fn grant_reward(&mut self, provider: AccountId, amount: Balance) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            if amount == 0 { return Err(Error::InvalidAmount); }
            if self.liquidity.get(provider).unwrap_or(0) == 0 { return Err(Error::NotProvider); }
            self.budget = self.budget.checked_sub(amount).ok_or(Error::BudgetExceeded)?;
            let total = self.reward_of(provider).saturating_add(amount);
            self.rewards.insert(provider, &total);
            Ok(())
        }

        #[ink(message)]
        pub fn claim(&mut self) -> Result<Balance, Error> {
            let caller = self.env().caller();
            let amount = self.reward_of(caller);
            if amount == 0 { return Err(Error::NothingToClaim); }
            self.rewards.remove(caller);
            Ok(amount)
        }

        #[ink(message)]
        pub fn reward_of(&self, who: AccountId) -> Balance { self.rewards.get(who).unwrap_or(0) }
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
        fn provider_claims_a_grant_once() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = LiquidityMining::new(100);
            c.record_liquidity(a.bob, 10).unwrap();
            c.grant_reward(a.bob, 40).unwrap();
            set_caller(a.bob);
            assert_eq!(c.claim(), Ok(40));
            assert_eq!(c.claim(), Err(Error::NothingToClaim));
        }

        #[ink::test]
        fn only_admin_records_and_grants() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = LiquidityMining::new(100);
            set_caller(a.bob);
            assert_eq!(c.record_liquidity(a.bob, 1), Err(Error::Unauthorized));
            assert_eq!(c.grant_reward(a.bob, 1), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_grants_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = LiquidityMining::new(100);
            assert_eq!(c.grant_reward(a.bob, 0), Err(Error::InvalidAmount));
            assert_eq!(c.grant_reward(a.bob, 1), Err(Error::NotProvider));
            c.record_liquidity(a.bob, 1).unwrap();
            assert_eq!(c.grant_reward(a.bob, 101), Err(Error::BudgetExceeded));
        }
    }
}
