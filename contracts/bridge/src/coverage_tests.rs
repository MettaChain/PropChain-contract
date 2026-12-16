// Additional deterministic coverage for the bridge contract: authorization,
// request validation and pause handling on invalid input.
// Included inside `mod bridge` (see `include!("coverage_tests.rs")` in lib.rs).

#[cfg(test)]
mod coverage_tests {
    use super::*;
    use ink::env::{test, DefaultEnvironment};

    fn setup_bridge() -> PropertyBridge {
        PropertyBridge::new(vec![1, 2, 3], 2, 5, 100, 500000)
    }

    fn metadata() -> PropertyMetadata {
        PropertyMetadata {
            location: String::from("Coverage Property"),
            size: 1000,
            legal_description: String::from("Test"),
            valuation: 100000,
            documents_url: String::from("ipfs://test"),
        }
    }

    #[ink::test]
    fn deployer_is_operator_and_not_validator() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let bridge = setup_bridge();
        assert!(bridge.is_bridge_operator(accounts.alice));
        assert!(!bridge.is_bridge_operator(accounts.bob));
        assert!(bridge.get_validators().is_empty());
    }

    #[ink::test]
    fn operator_management_is_admin_only() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();

        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(
            bridge.add_bridge_operator(accounts.bob),
            Err(Error::Unauthorized)
        );
        assert_eq!(
            bridge.remove_bridge_operator(accounts.alice),
            Err(Error::Unauthorized)
        );
        assert!(!bridge.is_bridge_operator(accounts.bob));
        assert!(bridge.is_bridge_operator(accounts.alice));

        test::set_caller::<DefaultEnvironment>(accounts.alice);
        assert_eq!(bridge.add_bridge_operator(accounts.bob), Ok(()));
        assert!(bridge.is_bridge_operator(accounts.bob));
        assert_eq!(bridge.remove_bridge_operator(accounts.bob), Ok(()));
        assert!(!bridge.is_bridge_operator(accounts.bob));
    }

    #[ink::test]
    fn validator_management_is_admin_only() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();

        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(
            bridge.add_validator(accounts.bob),
            Err(Error::Unauthorized)
        );
        assert_eq!(
            bridge.remove_validator(accounts.bob),
            Err(Error::Unauthorized)
        );
        assert!(!bridge.is_validator(accounts.bob));
    }

    #[ink::test]
    fn non_validator_cannot_sign_request() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();
        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(
            bridge.sign_bridge_request(1, true),
            Err(Error::Unauthorized)
        );
    }

    #[ink::test]
    fn signing_unknown_request_is_rejected_as_invalid_request() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();
        bridge
            .add_validator(accounts.bob)
            .expect("admin can add validator");
        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(
            bridge.sign_bridge_request(999, true),
            Err(Error::InvalidRequest)
        );
    }

    #[ink::test]
    fn initiate_rejects_unsupported_destination_chain() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();
        let result =
            bridge.initiate_bridge_multisig(1, 99, accounts.bob, 2, Some(50), metadata());
        assert_eq!(result, Err(Error::InvalidChain));
    }

    #[ink::test]
    fn initiate_rejects_signature_count_outside_configured_range() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();
        // min = 2, max = 5
        assert_eq!(
            bridge.initiate_bridge_multisig(1, 2, accounts.bob, 1, Some(50), metadata()),
            Err(Error::InsufficientSignatures)
        );
        assert_eq!(
            bridge.initiate_bridge_multisig(1, 2, accounts.bob, 6, Some(50), metadata()),
            Err(Error::InsufficientSignatures)
        );
    }

    #[ink::test]
    fn config_update_is_admin_only() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();
        let mut config = bridge.get_config();
        config.min_signatures_required = 3;

        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(bridge.update_config(config.clone()), Err(Error::Unauthorized));
        assert_eq!(bridge.get_config().min_signatures_required, 2);

        test::set_caller::<DefaultEnvironment>(accounts.alice);
        assert_eq!(bridge.update_config(config), Ok(()));
        assert_eq!(bridge.get_config().min_signatures_required, 3);
    }

    #[ink::test]
    fn admin_pause_blocks_new_requests_and_unpause_restores() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();
        assert!(!bridge.is_operation_paused(BridgeOperation::NewRequest));

        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(bridge.set_emergency_pause(true), Err(Error::Unauthorized));

        test::set_caller::<DefaultEnvironment>(accounts.alice);
        assert_eq!(bridge.set_emergency_pause(true), Ok(()));
        assert!(bridge.is_operation_paused(BridgeOperation::NewRequest));
        assert!(bridge.is_operation_paused(BridgeOperation::Signing));
        assert!(bridge
            .initiate_bridge_multisig(1, 2, accounts.bob, 2, Some(50), metadata())
            .is_err());

        assert_eq!(bridge.set_emergency_pause(false), Ok(()));
        assert!(!bridge.is_operation_paused(BridgeOperation::NewRequest));
    }

    #[ink::test]
    fn emergency_pause_requires_admin_or_guardian_and_unpause_requires_admin() {
        let accounts = test::default_accounts::<DefaultEnvironment>();
        let mut bridge = setup_bridge();

        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(
            bridge.emergency_pause(PauseFlags::all(), PauseReason::ManualAdmin, None),
            Err(Error::NotGuardian)
        );
        assert_eq!(
            bridge.add_guardian(accounts.bob),
            Err(Error::Unauthorized)
        );

        test::set_caller::<DefaultEnvironment>(accounts.alice);
        assert_eq!(bridge.add_guardian(accounts.bob), Ok(()));
        assert!(bridge.is_guardian(accounts.bob));

        test::set_caller::<DefaultEnvironment>(accounts.bob);
        assert_eq!(
            bridge.emergency_pause(PauseFlags::all(), PauseReason::GuardianTrigger, None),
            Ok(())
        );
        assert!(bridge.is_operation_paused(BridgeOperation::Signing));
        // Guardians may pause but not unpause.
        assert_eq!(
            bridge.emergency_unpause(PauseFlags::all()),
            Err(Error::Unauthorized)
        );
    }
}
