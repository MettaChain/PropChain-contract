#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal staking ledger: each staked unit earns one reward unit per 100 blocks. No value is moved.

#[ink::contract]
mod staking_rewards {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Position {
        pub amount: Balance,
        pub since: BlockNumber,
        pub owed: Balance,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidAmount,
        InsufficientStake,
        NothingToClaim,
    }

    #[ink(storage)]
    pub struct StakingRewards {
        positions: Mapping<AccountId, Position>,
    }

    impl StakingRewards {
        #[ink(constructor)]
        pub fn new() -> Self { Self { positions: Mapping::default() } }

        fn settled(&self, who: AccountId) -> Position {
            let now = self.env().block_number();
            let mut p = self.positions.get(who).unwrap_or(Position { amount: 0, since: now, owed: 0 });
            let blocks = Balance::from(now.saturating_sub(p.since));
            p.owed = p.owed.saturating_add(p.amount.saturating_mul(blocks) / 100);
            p.since = now;
            p
        }

        #[ink(message)]
        pub fn stake(&mut self, amount: Balance) -> Result<(), Error> {
            if amount == 0 { return Err(Error::InvalidAmount); }
            let caller = self.env().caller();
            let mut p = self.settled(caller);
            p.amount = p.amount.checked_add(amount).ok_or(Error::InvalidAmount)?;
            self.positions.insert(caller, &p);
            Ok(())
        }

        #[ink(message)]
        pub fn unstake(&mut self, amount: Balance) -> Result<(), Error> {
            let caller = self.env().caller();
            let mut p = self.settled(caller);
            p.amount = p.amount.checked_sub(amount).ok_or(Error::InsufficientStake)?;
            self.positions.insert(caller, &p);
            Ok(())
        }

        #[ink(message)]
        pub fn claim(&mut self) -> Result<Balance, Error> {
            let caller = self.env().caller();
            let mut p = self.settled(caller);
            let reward = p.owed;
            if reward == 0 { return Err(Error::NothingToClaim); }
            p.owed = 0;
            self.positions.insert(caller, &p);
            Ok(reward)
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
        fn rewards_accrue_over_blocks() {
            set_caller(accounts().alice);
            set_block(0);
            let mut c = StakingRewards::new();
            c.stake(200).unwrap();
            set_block(100);
            assert_eq!(c.claim(), Ok(200));
            assert_eq!(c.claim(), Err(Error::NothingToClaim));
        }

        #[ink::test]
        fn cannot_unstake_someone_elses_position() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = StakingRewards::new();
            c.stake(10).unwrap();
            set_caller(a.bob);
            assert_eq!(c.unstake(1), Err(Error::InsufficientStake));
        }

        #[ink::test]
        fn invalid_amounts_are_rejected() {
            set_caller(accounts().alice);
            let mut c = StakingRewards::new();
            assert_eq!(c.stake(0), Err(Error::InvalidAmount));
            c.stake(5).unwrap();
            assert_eq!(c.unstake(6), Err(Error::InsufficientStake));
        }
    }
}
