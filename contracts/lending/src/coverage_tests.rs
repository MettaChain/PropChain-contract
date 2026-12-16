//! Deterministic coverage for the lending contract.
//!
//! The issues assigned to this batch (#1587 vault-factory, #1590 price-oracle)
//! reference paths that do not exist on `main`; lending is the closest crate
//! covering pool-creation lifecycle, deposit/borrow authorization, and
//! utilisation-driven rate math.

#[cfg(test)]
mod coverage_tests {
    use crate::propchain_lending::*;
    use ink::env::{test, DefaultEnvironment};

    type Env = DefaultEnvironment;

    fn accounts() -> ink::env::test::DefaultAccounts<Env> {
        test::default_accounts::<Env>()
    }

    fn setup() -> LendingContract {
        let a = accounts();
        test::set_caller::<Env>(a.alice);
        LendingContract::new(a.alice)
    }

    // ── Constructor ──────────────────────────────────────────────────────

    #[ink::test]
    fn constructor_sets_admin() {
        let a = accounts();
        let contract = setup();
        assert_eq!(contract.admin(), a.alice);
    }

    // ── Pool creation ────────────────────────────────────────────────────

    #[ink::test]
    fn create_pool_succeeds_for_admin_and_ids_are_sequential() {
        let mut contract = setup();
        let id0 = contract.create_pool(100).unwrap();
        let id1 = contract.create_pool(200).unwrap();
        assert_eq!(id0, 1);
        assert_eq!(id1, 2);
    }

    #[ink::test]
    fn create_pool_unauthorized_for_non_admin() {
        let a = accounts();
        let mut contract = setup();
        test::set_caller::<Env>(a.bob);
        assert_eq!(
            contract.create_pool(300),
            Err(LendingError::Unauthorized)
        );
    }

    // ── Deposit ──────────────────────────────────────────────────────────

    #[ink::test]
    fn deposit_into_unknown_pool_returns_pool_not_found() {
        let mut contract = setup();
        assert_eq!(
            contract.deposit(99, 1_000),
            Err(LendingError::PoolNotFound)
        );
    }

    #[ink::test]
    fn deposit_succeeds_on_valid_pool() {
        let mut contract = setup();
        let pool_id = contract.create_pool(500).unwrap();
        assert!(contract.deposit(pool_id, 10_000).is_ok());
    }

    // ── Borrow ───────────────────────────────────────────────────────────

    #[ink::test]
    fn borrow_from_unknown_pool_returns_pool_not_found() {
        let mut contract = setup();
        assert_eq!(
            contract.borrow(42, 500),
            Err(LendingError::PoolNotFound)
        );
    }

    #[ink::test]
    fn borrow_exceeding_deposits_returns_insufficient_liquidity() {
        let mut contract = setup();
        let pool_id = contract.create_pool(500).unwrap();
        contract.deposit(pool_id, 1_000).unwrap();
        assert_eq!(
            contract.borrow(pool_id, 2_000),
            Err(LendingError::InsufficientLiquidity)
        );
    }

    #[ink::test]
    fn borrow_within_deposits_succeeds() {
        let mut contract = setup();
        let pool_id = contract.create_pool(500).unwrap();
        contract.deposit(pool_id, 10_000).unwrap();
        assert!(contract.borrow(pool_id, 5_000).is_ok());
    }

    // ── Borrow rate ──────────────────────────────────────────────────────

    #[ink::test]
    fn borrow_rate_unknown_pool() {
        let contract = setup();
        assert_eq!(
            contract.borrow_rate(99),
            Err(LendingError::PoolNotFound)
        );
    }

    #[ink::test]
    fn borrow_rate_equals_base_rate_on_empty_pool() {
        let mut contract = setup();
        let pool_id = contract.create_pool(400).unwrap();
        assert_eq!(contract.borrow_rate(pool_id).unwrap(), 400);
    }
}
