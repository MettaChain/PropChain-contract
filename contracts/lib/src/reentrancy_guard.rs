#![cfg_attr(not(feature = "std"), no_std)]

/// Error type for reentrancy protection
#[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
#[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
pub enum ReentrancyError {
    /// Attempt to call a protected function while already in a protected call
    ReentrantCall,
}

/// Simple mutex-based reentrancy guard (OpenZeppelin-style)
///
/// This guard prevents reentrancy attacks by tracking whether we're currently
/// in the middle of a protected operation. If a reentrancy attempt is detected,
/// the guard returns an error.
///
/// # Coverage in `PropertyRegistry`
///
/// Entry points that make cross-contract calls or move property ownership are
/// wrapped with [`non_reentrant!`]:
///
/// - `register_property` — identity/compliance external calls and state writes.
/// - `transfer_property` — recipient compliance/identity external calls,
///   reputation updates, and ownership writes.
/// - `update_valuation_from_oracle` — oracle external call and valuation write.
/// - `batch_register_properties` — identity/compliance external calls and
///   atomic batch writes.
/// - `batch_transfer_properties`, `batch_transfer_properties_to_multiple`, and
///   `batch_update_metadata` — batch ownership/metadata state transitions.
///
/// `release_escrow` is protected through the guarded `transfer_property` call
/// it delegates to; it must not take the guard itself, because the nested
/// `enter()` would be rejected. Read-only messages (`get_dynamic_fee`,
/// `check_account_compliance`) do not mutate state and do not take the guard.
/// Internal helpers (`check_compliance`, `check_identity_requirements`) are
/// always called from already-guarded entry points.
///
/// # Example
/// ```ignore
/// non_reentrant!(self, {
///     // This code cannot be reentered
///     self.env().transfer(recipient, amount)?;
///     state_update();
/// })
/// ```
#[derive(Default, Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
#[cfg_attr(
    feature = "std",
    derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
)]
pub struct ReentrancyGuard {
    locked: bool,
}

impl ReentrancyGuard {
    /// Create a new reentrancy guard
    pub fn new() -> Self {
        Self { locked: false }
    }

    /// Enter a protected section
    ///
    /// Returns Ok(()) if we're not currently locked, or Err(ReentrancyError::ReentrantCall)
    /// if a reentrancy attempt is detected.
    pub fn enter(&mut self) -> Result<(), ReentrancyError> {
        if self.locked {
            return Err(ReentrancyError::ReentrantCall);
        }
        self.locked = true;
        Ok(())
    }

    /// Exit a protected section
    ///
    /// This must always be called after enter(), typically via the non_reentrant! macro.
    pub fn exit(&mut self) {
        self.locked = false;
    }

    /// Check if currently locked without modifying state
    pub fn is_locked(&self) -> bool {
        self.locked
    }
}

/// Macro to simplify reentrancy protection usage
///
/// # Example
/// ```ignore
/// #[ink(message)]
/// pub fn transfer_and_update(&mut self, to: AccountId, amount: u128) -> Result<(), Error> {
///     non_reentrant!(self, {
///         // Check conditions first
///         if self.balance < amount {
///             return Err(Error::InsufficientBalance);
///         }
///
///         // Transfer (external call)
///         self.env().transfer(to, amount)?;
///
///         // Update state after transfer
///         self.balance -= amount;
///         self.emit_event();
///
///         Ok(())
///     })
/// }
/// ```
#[macro_export]
macro_rules! non_reentrant {
    ($self:ident, $body:block) => {{
        $self.reentrancy_guard.enter()?;
        let result = (|| $body)();
        $self.reentrancy_guard.exit();
        result
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_guard_creation() {
        let guard = ReentrancyGuard::new();
        assert!(!guard.is_locked());
    }

    #[test]
    fn test_enter_success() {
        let mut guard = ReentrancyGuard::new();
        assert!(guard.enter().is_ok());
        assert!(guard.is_locked());
    }

    #[test]
    fn test_reentrant_detection() {
        let mut guard = ReentrancyGuard::new();
        assert!(guard.enter().is_ok());
        // Second enter should fail
        assert_eq!(guard.enter(), Err(ReentrancyError::ReentrantCall));
    }

    #[test]
    fn test_exit_unlocks() {
        let mut guard = ReentrancyGuard::new();
        let _ = guard.enter();
        assert!(guard.is_locked());
        guard.exit();
        assert!(!guard.is_locked());
    }

    #[derive(Debug, PartialEq, Eq)]
    enum CallError {
        Reentrant,
        Failed,
    }

    impl From<ReentrancyError> for CallError {
        fn from(_: ReentrancyError) -> Self {
            CallError::Reentrant
        }
    }

    #[derive(Default)]
    struct Protected {
        reentrancy_guard: ReentrancyGuard,
        runs: u32,
    }

    impl Protected {
        fn run(&mut self, fail: bool) -> Result<(), CallError> {
            non_reentrant!(self, {
                if fail {
                    return Err(CallError::Failed);
                }
                self.runs += 1;
                Ok(())
            })
        }

        fn run_nested(&mut self) -> Result<Result<(), CallError>, CallError> {
            non_reentrant!(self, { Ok::<_, CallError>(self.run(false)) })
        }
    }

    #[test]
    fn default_guard_is_unlocked() {
        assert!(!ReentrancyGuard::default().is_locked());
    }

    #[test]
    fn rejected_enter_keeps_the_guard_locked() {
        let mut guard = ReentrancyGuard::new();
        assert!(guard.enter().is_ok());
        assert!(guard.enter().is_err());
        assert!(guard.is_locked());
    }

    #[test]
    fn exit_on_unlocked_guard_is_harmless() {
        let mut guard = ReentrancyGuard::new();
        guard.exit();
        assert!(!guard.is_locked());
        assert!(guard.enter().is_ok());
    }

    #[test]
    fn macro_rejects_nested_call_and_unlocks_afterwards() {
        let mut target = Protected::default();

        assert_eq!(target.run_nested(), Ok(Err(CallError::Reentrant)));
        assert_eq!(target.runs, 0, "the reentrant body must not run");
        assert!(!target.reentrancy_guard.is_locked());
        assert_eq!(target.run(false), Ok(()));
        assert_eq!(target.runs, 1);
    }

    #[test]
    fn macro_unlocks_when_the_body_returns_an_error() {
        let mut target = Protected::default();

        assert_eq!(target.run(true), Err(CallError::Failed));
        assert!(!target.reentrancy_guard.is_locked());
        assert_eq!(target.run(false), Ok(()));
    }

    #[test]
    fn macro_does_not_run_the_body_while_locked() {
        let mut target = Protected::default();
        assert!(target.reentrancy_guard.enter().is_ok());

        assert_eq!(target.run(false), Err(CallError::Reentrant));
        assert_eq!(target.runs, 0);
        assert!(target.reentrancy_guard.is_locked());
    }
}
