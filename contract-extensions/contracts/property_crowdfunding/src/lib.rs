#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal all-or-nothing campaign ledger with a goal and a deadline. No value is moved.

#[ink::contract]
mod property_crowdfunding {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidAmount,
        Ended,
        NotEnded,
        GoalReached,
        NothingToRefund,
    }

    #[ink(storage)]
    pub struct PropertyCrowdfunding {
        goal: Balance,
        deadline: BlockNumber,
        raised: Balance,
        pledges: Mapping<AccountId, Balance>,
    }

    impl PropertyCrowdfunding {
        #[ink(constructor)]
        pub fn new(goal: Balance, deadline: BlockNumber) -> Self {
            Self { goal, deadline, raised: 0, pledges: Mapping::default() }
        }

        #[ink(message)]
        pub fn pledge(&mut self, amount: Balance) -> Result<(), Error> {
            if self.env().block_number() > self.deadline { return Err(Error::Ended); }
            if amount == 0 { return Err(Error::InvalidAmount); }
            let caller = self.env().caller();
            self.raised = self.raised.checked_add(amount).ok_or(Error::InvalidAmount)?;
            let total = self.pledge_of(caller).saturating_add(amount);
            self.pledges.insert(caller, &total);
            Ok(())
        }

        #[ink(message)]
        pub fn refund(&mut self) -> Result<Balance, Error> {
            if self.env().block_number() <= self.deadline { return Err(Error::NotEnded); }
            if self.raised >= self.goal { return Err(Error::GoalReached); }
            let caller = self.env().caller();
            let amount = self.pledge_of(caller);
            if amount == 0 { return Err(Error::NothingToRefund); }
            self.pledges.remove(caller);
            Ok(amount)
        }

        #[ink(message)]
        pub fn pledge_of(&self, who: AccountId) -> Balance { self.pledges.get(who).unwrap_or(0) }

        #[ink(message)]
        pub fn is_successful(&self) -> bool { self.raised >= self.goal }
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
        fn reaching_the_goal_succeeds() {
            set_caller(accounts().alice);
            set_block(1);
            let mut c = PropertyCrowdfunding::new(100, 10);
            c.pledge(100).unwrap();
            assert!(c.is_successful());
            set_block(11);
            assert_eq!(c.refund(), Err(Error::GoalReached));
        }

        #[ink::test]
        fn failed_campaign_refunds_once() {
            set_caller(accounts().alice);
            set_block(1);
            let mut c = PropertyCrowdfunding::new(100, 10);
            c.pledge(40).unwrap();
            assert_eq!(c.refund(), Err(Error::NotEnded));
            set_block(11);
            assert_eq!(c.refund(), Ok(40));
            assert_eq!(c.refund(), Err(Error::NothingToRefund));
        }

        #[ink::test]
        fn late_and_empty_pledges_are_rejected() {
            set_caller(accounts().alice);
            set_block(1);
            let mut c = PropertyCrowdfunding::new(100, 10);
            assert_eq!(c.pledge(0), Err(Error::InvalidAmount));
            set_block(11);
            assert_eq!(c.pledge(1), Err(Error::Ended));
        }
    }
}
