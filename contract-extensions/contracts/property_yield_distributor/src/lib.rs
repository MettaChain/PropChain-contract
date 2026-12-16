#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal pro-rata yield ledger: the admin assigns shares and records yield, holders claim. No value is moved.

#[ink::contract]
mod property_yield_distributor {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        InvalidAmount,
        NoShares,
        NothingToClaim,
        Overflow,
    }

    const SCALE: u128 = 1_000_000_000_000;

    #[ink(storage)]
    pub struct PropertyYieldDistributor {
        admin: AccountId,
        total_shares: u128,
        per_share: u128,
        shares: Mapping<AccountId, u128>,
        paid_per_share: Mapping<AccountId, u128>,
        owed: Mapping<AccountId, Balance>,
    }

    impl PropertyYieldDistributor {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self { admin: Self::env().caller(), total_shares: 0, per_share: 0, shares: Mapping::default(), paid_per_share: Mapping::default(), owed: Mapping::default() }
        }

        #[ink(message)]
        pub fn set_shares(&mut self, holder: AccountId, amount: u128) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            let pending = self.pending(holder);
            self.owed.insert(holder, &pending);
            self.paid_per_share.insert(holder, &self.per_share);
            let previous = self.shares.get(holder).unwrap_or(0);
            self.total_shares = self.total_shares.saturating_sub(previous).checked_add(amount).ok_or(Error::Overflow)?;
            self.shares.insert(holder, &amount);
            Ok(())
        }

        #[ink(message)]
        pub fn distribute(&mut self, amount: Balance) -> Result<(), Error> {
            if self.env().caller() != self.admin { return Err(Error::Unauthorized); }
            if amount == 0 { return Err(Error::InvalidAmount); }
            if self.total_shares == 0 { return Err(Error::NoShares); }
            let increment = amount.checked_mul(SCALE).ok_or(Error::Overflow)? / self.total_shares;
            self.per_share = self.per_share.checked_add(increment).ok_or(Error::Overflow)?;
            Ok(())
        }

        #[ink(message)]
        pub fn pending(&self, holder: AccountId) -> Balance {
            let shares = self.shares.get(holder).unwrap_or(0);
            let delta = self.per_share.saturating_sub(self.paid_per_share.get(holder).unwrap_or(0));
            self.owed.get(holder).unwrap_or(0).saturating_add(shares.saturating_mul(delta) / SCALE)
        }

        #[ink(message)]
        pub fn claim(&mut self) -> Result<Balance, Error> {
            let caller = self.env().caller();
            let amount = self.pending(caller);
            if amount == 0 { return Err(Error::NothingToClaim); }
            self.owed.insert(caller, &0);
            self.paid_per_share.insert(caller, &self.per_share);
            Ok(amount)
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
        fn yield_is_split_by_shares() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = PropertyYieldDistributor::new();
            c.set_shares(a.bob, 1).unwrap();
            c.set_shares(a.charlie, 3).unwrap();
            c.distribute(400).unwrap();
            assert_eq!(c.pending(a.charlie), 300);
            set_caller(a.bob);
            assert_eq!(c.claim(), Ok(100));
            assert_eq!(c.claim(), Err(Error::NothingToClaim));
        }

        #[ink::test]
        fn only_admin_sets_shares_and_distributes() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = PropertyYieldDistributor::new();
            set_caller(a.bob);
            assert_eq!(c.set_shares(a.bob, 1), Err(Error::Unauthorized));
            assert_eq!(c.distribute(1), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_distributions_are_rejected() {
            set_caller(accounts().alice);
            let mut c = PropertyYieldDistributor::new();
            assert_eq!(c.distribute(0), Err(Error::InvalidAmount));
            assert_eq!(c.distribute(10), Err(Error::NoShares));
        }
    }
}
