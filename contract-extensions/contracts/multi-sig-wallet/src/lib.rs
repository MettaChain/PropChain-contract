#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal three-owner, two-approval proposal ledger. No value is moved.

#[ink::contract]
mod multi_sig_wallet {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Proposal {
        pub to: AccountId,
        pub amount: Balance,
        pub approvals: u8,
        pub executed: bool,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        Unauthorized,
        NotFound,
        AlreadyApproved,
        AlreadyExecuted,
        NotEnoughApprovals,
    }

    const THRESHOLD: u8 = 2;

    #[ink(storage)]
    pub struct MultiSigWallet {
        owners: [AccountId; 3],
        next_id: u64,
        proposals: Mapping<u64, Proposal>,
        approved: Mapping<(u64, AccountId), bool>,
    }

    impl MultiSigWallet {
        #[ink(constructor)]
        pub fn new(first: AccountId, second: AccountId, third: AccountId) -> Self {
            assert!(first != second && first != third && second != third);
            Self { owners: [first, second, third], next_id: 0, proposals: Mapping::default(), approved: Mapping::default() }
        }

        fn ensure_owner(&self) -> Result<AccountId, Error> {
            let caller = self.env().caller();
            if !self.owners.contains(&caller) { return Err(Error::Unauthorized); }
            Ok(caller)
        }

        #[ink(message)]
        pub fn propose(&mut self, to: AccountId, amount: Balance) -> Result<u64, Error> {
            self.ensure_owner()?;
            let id = self.next_id;
            self.next_id = id.saturating_add(1);
            self.proposals.insert(id, &Proposal { to, amount, approvals: 0, executed: false });
            Ok(id)
        }

        #[ink(message)]
        pub fn approve(&mut self, id: u64) -> Result<(), Error> {
            let owner = self.ensure_owner()?;
            let mut proposal = self.proposals.get(id).ok_or(Error::NotFound)?;
            if proposal.executed { return Err(Error::AlreadyExecuted); }
            if self.approved.get((id, owner)).unwrap_or(false) { return Err(Error::AlreadyApproved); }
            self.approved.insert((id, owner), &true);
            proposal.approvals = proposal.approvals.saturating_add(1);
            self.proposals.insert(id, &proposal);
            Ok(())
        }

        #[ink(message)]
        pub fn execute(&mut self, id: u64) -> Result<(), Error> {
            self.ensure_owner()?;
            let mut proposal = self.proposals.get(id).ok_or(Error::NotFound)?;
            if proposal.executed { return Err(Error::AlreadyExecuted); }
            if proposal.approvals < THRESHOLD { return Err(Error::NotEnoughApprovals); }
            proposal.executed = true;
            self.proposals.insert(id, &proposal);
            Ok(())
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
        fn two_approvals_allow_one_execution() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = MultiSigWallet::new(a.alice, a.bob, a.charlie);
            let id = c.propose(a.django, 5).unwrap();
            c.approve(id).unwrap();
            set_caller(a.bob);
            c.approve(id).unwrap();
            assert_eq!(c.execute(id), Ok(()));
            assert_eq!(c.execute(id), Err(Error::AlreadyExecuted));
        }

        #[ink::test]
        fn outsiders_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = MultiSigWallet::new(a.alice, a.bob, a.charlie);
            let id = c.propose(a.django, 5).unwrap();
            set_caller(a.django);
            assert_eq!(c.approve(id), Err(Error::Unauthorized));
            assert_eq!(c.execute(id), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn duplicate_and_insufficient_approvals_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = MultiSigWallet::new(a.alice, a.bob, a.charlie);
            let id = c.propose(a.django, 5).unwrap();
            c.approve(id).unwrap();
            assert_eq!(c.approve(id), Err(Error::AlreadyApproved));
            assert_eq!(c.execute(id), Err(Error::NotEnoughApprovals));
        }
    }
}
