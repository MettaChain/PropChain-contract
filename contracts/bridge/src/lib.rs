#![allow(clippy::clone_on_copy)] // fires inside ink! generated storage code
#![cfg_attr(not(feature = "std"), no_std)]
#![allow(unexpected_cfgs)]
#![allow(
    clippy::too_many_arguments,
    clippy::result_large_err,
    dead_code,
    clippy::needless_borrows_for_generic_args,
    clippy::type_complexity,
    clippy::vec_init_then_push,
    clippy::match_like_matches_macro
)]

use ink::prelude::string::String;
use ink::storage::Mapping;
use propchain_traits::*;
#[cfg(not(feature = "std"))]
use scale_info::prelude::vec::Vec;

#[ink::contract]
mod bridge {
    use propchain_traits::{non_reentrant, ReentrancyError, ReentrancyGuard};

    use super::*;

    include!("errors.rs");

    /// Maximum number of entries kept in [`PropertyBridge::pause_audit_log`].
    /// When the log reaches this size, the oldest entry is dropped on insert.
    const PAUSE_AUDIT_LOG_LIMIT: usize = 256;
    /// Maximum number of [`BridgeTransaction`] entries kept per account in
    /// [`PropertyBridge::bridge_history`]. New entries evict the oldest ones,
    /// so reads stay bounded and storage rent stays predictable (#1104).
    const MAX_BRIDGE_HISTORY_PER_ACCOUNT: usize = 100;
    const SIGNATURE_BITMAP_BYTES: usize = 32;
    const MAX_VALIDATOR_BITMAP_SLOTS: usize = SIGNATURE_BITMAP_BYTES * 8;

    impl From<ReentrancyError> for Error {
        fn from(_: ReentrancyError) -> Self {
            Error::ReentrantCall
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    enum SignatureStorage {
        Bitmap([u8; SIGNATURE_BITMAP_BYTES]),
        Legacy(Vec<AccountId>),
    }

    #[derive(Debug, Clone, PartialEq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    struct StoredBridgeRequestV2 {
        request_id: u64,
        token_id: TokenId,
        source_chain: ChainId,
        destination_chain: ChainId,
        sender: AccountId,
        recipient: AccountId,
        required_signatures: u8,
        signature_storage: SignatureStorage,
        created_at: u64,
        expires_at: Option<u64>,
        status: BridgeOperationStatus,
        multi_hop_status: MultiHopStatus,
        route: Vec<ChainId>,
        current_hop: u32,
        total_gas_estimate: u64,
        metadata: PropertyMetadata,
    }

    #[derive(Debug, Clone, PartialEq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    struct LegacyStoredBridgeRequest {
        request_id: u64,
        token_id: TokenId,
        source_chain: ChainId,
        destination_chain: ChainId,
        sender: AccountId,
        recipient: AccountId,
        required_signatures: u8,
        signatures: Vec<AccountId>,
        created_at: u64,
        expires_at: Option<u64>,
        status: BridgeOperationStatus,
        multi_hop_status: MultiHopStatus,
        route: Vec<ChainId>,
        current_hop: u32,
        total_gas_estimate: u64,
        metadata: PropertyMetadata,
    }

    #[derive(Debug, Clone, PartialEq)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    struct StoredBridgeRequest {
        request_id: u64,
        token_id: TokenId,
        source_chain: ChainId,
        destination_chain: ChainId,
        sender: AccountId,
        recipient: AccountId,
        required_signatures: u8,
        signature_storage: SignatureStorage,
        created_at: u64,
        expires_at: Option<u64>,
        status: BridgeOperationStatus,
        multi_hop_status: MultiHopStatus,
        route: Vec<ChainId>,
        current_hop: u32,
        total_gas_estimate: u64,
        metadata: PropertyMetadata,
    }

    impl scale::Encode for StoredBridgeRequest {
        fn size_hint(&self) -> usize {
            StoredBridgeRequestV2::from(self.clone()).size_hint()
        }

        fn encode_to<T: scale::Output + ?Sized>(&self, dest: &mut T) {
            StoredBridgeRequestV2::from(self.clone()).encode_to(dest);
        }
    }

    impl scale::Decode for StoredBridgeRequest {
        fn decode<I: scale::Input>(input: &mut I) -> Result<Self, scale::Error> {
            // Linearise the drain: pre-allocate the destination buffer so
            // `Vec::push` does NOT reallocate on every byte. The previous
            // `Vec::new() + push` loop was O(n^2) because Vec::new() starts
            // at capacity 0 and every push reallocates the entire buffer
            // (1 -> 2 -> 4 -> 8 -> ...), and on a 1kB payload the decode
            // alone could exceed the block-gas limit (Issue #736).
            const INITIAL_CAPACITY: usize = 1024;
            let mut bytes: Vec<u8> = Vec::with_capacity(INITIAL_CAPACITY);
            while let Ok(byte) = input.read_byte() {
                bytes.push(byte);
            }

            if let Ok(decoded) = <StoredBridgeRequestV2 as scale::Decode>::decode(&mut &bytes[..]) {
                return Ok(decoded.into());
            }

            let legacy = <LegacyStoredBridgeRequest as scale::Decode>::decode(&mut &bytes[..])?;
            Ok(legacy.into())
        }
    }

    impl From<StoredBridgeRequest> for StoredBridgeRequestV2 {
        fn from(value: StoredBridgeRequest) -> Self {
            Self {
                request_id: value.request_id,
                token_id: value.token_id,
                source_chain: value.source_chain,
                destination_chain: value.destination_chain,
                sender: value.sender,
                recipient: value.recipient,
                required_signatures: value.required_signatures,
                signature_storage: value.signature_storage,
                created_at: value.created_at,
                expires_at: value.expires_at,
                status: value.status,
                multi_hop_status: value.multi_hop_status,
                route: value.route,
                current_hop: value.current_hop,
                total_gas_estimate: value.total_gas_estimate,
                metadata: value.metadata,
            }
        }
    }

    impl From<StoredBridgeRequestV2> for StoredBridgeRequest {
        fn from(value: StoredBridgeRequestV2) -> Self {
            Self {
                request_id: value.request_id,
                token_id: value.token_id,
                source_chain: value.source_chain,
                destination_chain: value.destination_chain,
                sender: value.sender,
                recipient: value.recipient,
                required_signatures: value.required_signatures,
                signature_storage: value.signature_storage,
                created_at: value.created_at,
                expires_at: value.expires_at,
                status: value.status,
                multi_hop_status: value.multi_hop_status,
                route: value.route,
                current_hop: value.current_hop,
                total_gas_estimate: value.total_gas_estimate,
                metadata: value.metadata,
            }
        }
    }

    impl From<LegacyStoredBridgeRequest> for StoredBridgeRequest {
        fn from(value: LegacyStoredBridgeRequest) -> Self {
            Self {
                request_id: value.request_id,
                token_id: value.token_id,
                source_chain: value.source_chain,
                destination_chain: value.destination_chain,
                sender: value.sender,
                recipient: value.recipient,
                required_signatures: value.required_signatures,
                signature_storage: SignatureStorage::Legacy(value.signatures),
                created_at: value.created_at,
                expires_at: value.expires_at,
                status: value.status,
                multi_hop_status: value.multi_hop_status,
                route: value.route,
                current_hop: value.current_hop,
                total_gas_estimate: value.total_gas_estimate,
                metadata: value.metadata,
            }
        }
    }

    impl StoredBridgeRequest {
        fn new(
            request_id: u64,
            token_id: TokenId,
            source_chain: ChainId,
            destination_chain: ChainId,
            sender: AccountId,
            recipient: AccountId,
            required_signatures: u8,
            created_at: u64,
            expires_at: Option<u64>,
            route: Vec<ChainId>,
            total_gas_estimate: u64,
            metadata: PropertyMetadata,
        ) -> Self {
            Self {
                request_id,
                token_id,
                source_chain,
                destination_chain,
                sender,
                recipient,
                required_signatures,
                signature_storage: SignatureStorage::Bitmap([0; SIGNATURE_BITMAP_BYTES]),
                created_at,
                expires_at,
                status: BridgeOperationStatus::Pending,
                multi_hop_status: MultiHopStatus::InProgress,
                route,
                current_hop: 0,
                total_gas_estimate,
                metadata,
            }
        }

        fn signature_count(&self) -> u8 {
            match &self.signature_storage {
                SignatureStorage::Bitmap(bitmap) => bitmap
                    .iter()
                    .map(|byte| byte.count_ones() as u16)
                    .sum::<u16>() as u8,
                SignatureStorage::Legacy(signers) => signers.len() as u8,
            }
        }

        fn clear_signatures(&mut self) {
            self.signature_storage = SignatureStorage::Bitmap([0; SIGNATURE_BITMAP_BYTES]);
        }
    }

    impl scale::EncodeLike for StoredBridgeRequest {}

    /// Emergency multi-sig request data structure
    #[derive(Debug, Clone, PartialEq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    pub struct EmergencyRequest {
        request_id: u64,
        request_type: EmergencyRequestType,
        proposed_by: AccountId,
        signatures: Vec<AccountId>,
        created_at: u64,
        expires_at: Option<u64>,
        executed: bool,
        // For pause_bridge: the pause flags and reason
        pause_flags: Option<PauseFlags>,
        pause_reason: Option<PauseReason>,
        pause_detail: Option<String>,
        // For freeze_asset: asset address and reason
        asset_address: Option<AccountId>,
        freeze_reason: Option<String>,
    }

    /// Types of emergency multi-sig requests
    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    pub enum EmergencyRequestType {
        PauseBridge,
        FreezeAsset,
    }

    /// Asset freeze information
    #[derive(Debug, Clone, PartialEq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    pub struct AssetFreezeInfo {
        asset_address: AccountId,
        frozen_by: AccountId,
        frozen_at: u64,
        reason: String,
        affects_inflight: bool,
    }

    // ── Rate-limit governance events (#1107) ─────────────────────────────

    /// Emitted when the admin updates the bridge rate-limit configuration.
    #[ink(event)]
    pub struct RateLimitConfigUpdated {
        #[ink(topic)]
        pub admin: AccountId,
        pub window_seconds: u64,
        pub max_requests_per_day: u64,
        pub max_value_per_day: u128,
    }

    // ── Validator staking events (#1109) ──────────────────────────────────

    /// Emitted when a validator self-stakes.
    #[ink(event)]
    pub struct ValidatorStaked {
        #[ink(topic)]
        pub validator: AccountId,
        pub amount: u128,
        pub total_staked: u128,
    }

    /// Emitted when a validator withdraws stake.
    #[ink(event)]
    pub struct ValidatorUnstaked {
        #[ink(topic)]
        pub validator: AccountId,
        pub amount: u128,
        pub total_staked: u128,
    }

    /// Emitted when a validator is slashed (automatically on a conflicting
    /// vote, or via `slash_validator`).
    #[ink(event)]
    pub struct ValidatorSlashed {
        #[ink(topic)]
        pub validator: AccountId,
        #[ink(topic)]
        pub request_id: Option<u64>,
        pub penalty: u128,
        pub slash_pool: u128,
    }

    /// Bridge contract for cross-chain property token transfers
    #[ink(storage)]
    pub struct PropertyBridge {
        /// Bridge configuration
        config: BridgeConfig,

        /// Multi-signature bridge requests
        bridge_requests: Mapping<u64, StoredBridgeRequest>,

        /// Bridge transaction history
        bridge_history: Mapping<AccountId, Vec<BridgeTransaction>>,

        /// Chain-specific information
        chain_info: Mapping<ChainId, ChainBridgeInfo>,

        /// Transaction verification records
        verified_transactions: Mapping<Hash, bool>,

        /// Cross-chain DEX settlement intents tracked by the bridge
        cross_chain_trades: Mapping<u64, CrossChainTradeIntent>,

        /// Per-request cross-chain transaction status tracker. Stores the
        /// per-chain status of every bridge request so callers and indexers
        /// can observe the full lifecycle on both source and destination.
        cross_chain_tx_status: Mapping<u64, CrossChainTxStatus>,

        /// Reverse index from a chain-native transaction hash to the bridge
        /// `request_id`, enabling status lookups by hash from any chain.
        tx_hash_index: Mapping<Hash, u64>,

        /// Bridge operators
        bridge_operators: Vec<AccountId>,

        /// Registered validators for multi-signature cross-chain transactions.
        /// Only accounts in this set may sign bridge requests (issue #203).
        validators: Vec<AccountId>,
        /// Stable per-validator bit positions used for signature bitmaps.
        validator_bit_positions: Mapping<AccountId, u8>,
        /// Historical bitmap slots. Slots are not recycled so old bitmaps stay readable.
        validator_slots: Vec<Option<AccountId>>,

        /// Request counter
        request_counter: u64,

        /// Transaction counter
        transaction_counter: u64,

        /// Cross-chain trade settlement counter
        cross_chain_trade_counter: u64,

        /// Admin account
        admin: AccountId,

        /// Registered ECDSA public keys for optional cryptographic signature verification
        operator_public_keys: Mapping<AccountId, [u8; 33]>,

        /// Pending admin key rotation request
        pending_admin_rotation: Option<propchain_traits::KeyRotationRequest>,

        /// Account daily bridge request count for rate limiting
        account_daily_requests: Mapping<AccountId, u64>,

        /// Account last reset day for rate limiting
        account_last_reset_day: Mapping<AccountId, u64>,

        /// Chain daily volume for rate limiting
        chain_daily_volume: Mapping<ChainId, u128>,

        /// Chain last reset day for rate limiting
        chain_last_reset_day: Mapping<ChainId, u64>,

        /// Account daily volume (amount) for rate limiting (#764)
        account_daily_volume: Mapping<AccountId, u128>,

        /// Account last reset day for volume rate limiting (#764)
        account_daily_volume_last_reset_day: Mapping<AccountId, u64>,

        /// Governance-configurable rate-limit parameters (#1107). Single
        /// source of truth for all rate-limit decisions; replaces the
        /// hardcoded counter that used to live in `BridgeConfig`.
        rate_limit: crate::rate_limit_config::RateLimitConfig,

        /// Staked weight of each validator and the ledger's slash pool (#1109).
        /// Approvals require a staked-weight quorum, and conflicting votes
        /// slash the signer.
        staking: crate::validator_staking::ValidatorStaking,

        /// Vote side recorded for each `(request_id, signer)` pair (#1109).
        /// Lets the contract detect flip-flopping validators and slash them.
        vote_sides: Mapping<(u64, AccountId), bool>,

        /// Reentrancy protection
        reentrancy_guard: ReentrancyGuard,

        // ── Emergency pause / circuit-breaker (TASK 2) ──────────────────────────
        /// Granular pause flags. Per-operation kill-switches plus a master
        /// `all_operations` flag so individual flows can be frozen without a
        /// full bridge halt.
        pause_flags: PauseFlags,

        /// Registered guardians (security incident-responders). Guardians
        /// can trigger an emergency pause but only the admin may unpause.
        guardians: Vec<AccountId>,

        /// Bounded chronological audit log of every pause / unpause event.
        /// Capped to `PAUSE_AUDIT_LOG_LIMIT` entries; oldest dropped on
        /// overflow to keep storage usage predictable.
        pause_audit_log: Vec<PauseAuditEntry>,

        /// Tunable thresholds that drive automatic pausing.
        suspicious_config: SuspiciousActivityConfig,

        /// Per-account counters: number of bridge requests submitted in the
        /// most recent observed block. Reset when a new block is observed.
        account_block_request_count: Mapping<AccountId, u32>,
        /// Per-account: the block number `account_block_request_count`
        /// applies to.
        account_block_request_block: Mapping<AccountId, u64>,

        /// Per-chain rolling 1-hour volume counter (sum of `amount_in` from
        /// `register_cross_chain_trade`).
        chain_hourly_volume: Mapping<ChainId, u128>,
        /// Per-chain: the start-of-hour block timestamp the counter applies to.
        chain_hourly_window_start: Mapping<ChainId, u64>,

        /// Rolling 1-hour count of `approve = false` signatures.
        failed_signatures_window_count: u32,
        /// Start-of-hour timestamp the failed-signature counter applies to.
        failed_signatures_window_start: u64,

        // ── Travel rule (FATF) ──────────────────────────────────────────────
        /// Encrypted hash of travel rule data per bridge request (actual data stored off-chain).
        travel_rule_data: Mapping<u64, TravelRuleData>,
        /// Jurisdiction-specific travel rule thresholds (chain_id -> minimum amount requiring compliance).
        travel_rule_thresholds: Mapping<ChainId, u128>,

        // ── Emergency multi-sig for pause/freeze operations ────────────────
        /// Emergency multi-sig members authorized to trigger pause/freeze operations.
        emergency_signers: Vec<AccountId>,
        /// Number of signatures required for emergency multi-sig operations.
        emergency_threshold: u8,
        /// Pending emergency multi-sig requests (request_id -> request data).
        emergency_requests: Mapping<u64, EmergencyRequest>,
        /// Emergency request counter.
        emergency_request_counter: u64,
        /// Frozen assets (asset_address -> freeze info).
        frozen_assets: Mapping<AccountId, AssetFreezeInfo>,
        /// Frozen tokens (token_id -> bool). Freeze-by-token (#12).
        frozen_tokens: Mapping<TokenId, bool>,

        // ── Batched Merkle verification for performance ────────────────────
        /// Batch verification windows keyed by (source_chain, window_id).
        /// Stores the Merkle root for each batch window.
        batch_merkle_roots: Mapping<(ChainId, u64), Hash>,
        /// Transaction to batch window mapping (transaction_hash -> (source_chain, window_id)).
        transaction_to_batch: Mapping<Hash, (ChainId, u64)>,
        /// Batch window counter per source chain.
        batch_window_counter: Mapping<ChainId, u64>,
        /// Transactions in each batch window (source_chain, window_id -> Vec<transaction_hash>).
        batch_transactions: Mapping<(ChainId, u64), Vec<Hash>>,
        /// Batch window size (number of transactions per batch).
        batch_window_size: u64,
        /// Current batch window start timestamp per source chain.
        batch_window_start: Mapping<ChainId, u64>,
        /// Batch window duration in seconds.
        batch_window_duration: u64,
    }

    /// Events for bridge operations
    #[ink(event)]
    pub struct BridgeRequestCreated {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub token_id: TokenId,
        #[ink(topic)]
        pub source_chain: ChainId,
        #[ink(topic)]
        pub destination_chain: ChainId,
        #[ink(topic)]
        pub requester: AccountId,
    }

    #[ink(event)]
    pub struct BridgeRequestSigned {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub signer: AccountId,
        pub signatures_collected: u8,
        pub signatures_required: u8,
    }

    #[ink(event)]
    pub struct BridgeExecuted {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub token_id: TokenId,
        #[ink(topic)]
        pub transaction_hash: Hash,
    }

    #[ink(event)]
    pub struct BridgeFailed {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub token_id: TokenId,
        pub error: String,
    }

    #[ink(event)]
    pub struct BridgeRecovered {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub recovery_action: RecoveryAction,
        /// Native value refunded to the original sender as part of the
        /// recovery (gas refunds / escrow returns). Zero for bookkeeping-only
        /// recoveries such as retries (#1105).
        pub refunded_amount: u128,
    }

    /// Emitted when a bridge transaction is atomically rolled back (#201).
    #[ink(event)]
    pub struct BridgeRolledBack {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub token_id: TokenId,
        /// Original sender whose funds are now unlocked.
        pub requester: AccountId,
        /// Human-readable rollback reason for audit trail.
        pub reason: String,
        /// Block number at which the rollback was executed.
        pub rolled_back_at: u32,
    }

    /// Emitted whenever the per-chain status of a cross-chain transaction
    /// changes (creation, leg confirmation, failure, etc.). Off-chain
    /// indexers can subscribe to this event to mirror full bridge state.
    #[ink(event)]
    pub struct CrossChainTxStatusUpdated {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub chain_id: ChainId,
        pub status: ChainTxStatus,
        pub overall_status: BridgeOperationStatus,
        pub tx_hash: Option<Hash>,
        pub confirmations: u32,
        pub timestamp: u64,
    }

    // ── Emergency pause events (TASK 2) ───────────────────────────────────

    /// Emitted when the bridge enters (or extends) an emergency-paused state.
    #[ink(event)]
    pub struct EmergencyPauseTriggered {
        #[ink(topic)]
        pub triggered_by: AccountId,
        pub reason: PauseReason,
        pub flags: PauseFlags,
        pub detail: Option<String>,
        pub block_number: u32,
        pub timestamp: u64,
    }

    /// Emitted when the bridge exits (fully or partially) an emergency-paused state.
    #[ink(event)]
    pub struct EmergencyUnpaused {
        #[ink(topic)]
        pub triggered_by: AccountId,
        pub flags: PauseFlags,
        pub block_number: u32,
        pub timestamp: u64,
    }

    /// Emitted when a guardian is added or removed.
    #[ink(event)]
    pub struct GuardianSetUpdated {
        #[ink(topic)]
        pub guardian: AccountId,
        /// `true` when added, `false` when removed.
        pub added: bool,
    }

    /// Emitted when the auto-pause subsystem flags suspicious activity
    /// (whether or not the threshold is exceeded). Useful for early
    /// dashboards / alerting.
    #[ink(event)]
    pub struct SuspiciousActivityDetected {
        #[ink(topic)]
        pub reason: PauseReason,
        #[ink(topic)]
        pub subject: AccountId,
        pub chain_id: Option<ChainId>,
        pub measured: u128,
        pub threshold: u128,
        pub triggered_pause: bool,
        pub timestamp: u64,
    }

    // ── Travel rule (FATF) data structure ─────────────────────────────────

    /// Originator and beneficiary information required by FATF Recommendation 16.
    /// The raw PII is stored off-chain; only the `data_hash` (SHA-256 of the
    /// canonical off-chain payload) is persisted on-chain.
    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    pub struct TravelRuleData {
        /// UTF-8 name of the originator (hashed reference; actual name stored off-chain).
        pub originator_name: Vec<u8>,
        /// On-chain account of the originator.
        pub originator_account: AccountId,
        /// UTF-8 name of the beneficiary.
        pub beneficiary_name: Vec<u8>,
        /// On-chain account of the beneficiary.
        pub beneficiary_account: AccountId,
        /// Transfer amount in the base token unit.
        pub transfer_amount: u128,
        /// SHA-256 hash of the canonical off-chain compliance payload.
        pub data_hash: [u8; 32],
        /// Block timestamp at which the data was submitted (set by the contract).
        pub submitted_at: u64,
    }

    /// Emitted when travel rule data is submitted for a bridge request.
    #[ink(event)]
    pub struct TravelRuleDataSubmitted {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub originator_account: AccountId,
        pub data_hash: [u8; 32],
        pub timestamp: u64,
    }

    /// Emitted when a jurisdiction-specific travel rule threshold is updated.
    #[ink(event)]
    pub struct TravelRuleThresholdUpdated {
        pub chain_id: ChainId,
        pub threshold_amount: u128,
        pub timestamp: u64,
    }

    // ── Emergency multi-sig events ────────────────────────────────────────

    /// Emitted when an emergency multi-sig request is created.
    #[ink(event)]
    pub struct EmergencyRequestCreated {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub request_type: EmergencyRequestType,
        #[ink(topic)]
        pub proposed_by: AccountId,
        pub timestamp: u64,
    }

    /// Emitted when an emergency multi-sig request is signed.
    #[ink(event)]
    pub struct EmergencyRequestSigned {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub signer: AccountId,
        pub signatures_collected: u8,
        pub signatures_required: u8,
    }

    /// Emitted when an emergency multi-sig request is executed.
    #[ink(event)]
    pub struct EmergencyRequestExecuted {
        #[ink(topic)]
        pub request_id: u64,
        #[ink(topic)]
        pub request_type: EmergencyRequestType,
        #[ink(topic)]
        pub executed_by: AccountId,
        pub timestamp: u64,
    }

    /// Emitted when an asset is frozen.
    #[ink(event)]
    pub struct AssetFrozen {
        #[ink(topic)]
        pub asset_address: AccountId,
        #[ink(topic)]
        pub frozen_by: AccountId,
        pub reason: String,
        pub affects_inflight: bool,
        pub timestamp: u64,
    }

    /// Emitted when an asset freeze is lifted.
    #[ink(event)]
    pub struct AssetUnfrozen {
        #[ink(topic)]
        pub asset_address: AccountId,
        #[ink(topic)]
        pub unfrozen_by: AccountId,
        pub timestamp: u64,
    }

    // ── Token freeze events (#12) ────────────────────────────────────────────

    /// Emitted when a token is frozen by ID.
    #[ink(event)]
    pub struct TokenFrozen {
        #[ink(topic)]
        pub token_id: TokenId,
        #[ink(topic)]
        pub frozen_by: AccountId,
        pub timestamp: u64,
    }

    /// Emitted when a token freeze is lifted.
    #[ink(event)]
    pub struct TokenUnfrozen {
        #[ink(topic)]
        pub token_id: TokenId,
        #[ink(topic)]
        pub unfrozen_by: AccountId,
        pub timestamp: u64,
    }

    // ── Batched Merkle verification events ───────────────────────────────

    /// Emitted when a new batch verification window is created.
    #[ink(event)]
    pub struct BatchWindowCreated {
        #[ink(topic)]
        pub source_chain: ChainId,
        pub window_id: u64,
        pub window_start: u64,
        pub window_duration: u64,
        pub timestamp: u64,
    }

    /// Emitted when a batch Merkle root is submitted for verification.
    #[ink(event)]
    pub struct BatchMerkleRootSubmitted {
        #[ink(topic)]
        pub source_chain: ChainId,
        pub window_id: u64,
        pub merkle_root: Hash,
        pub transaction_count: u64,
        pub submitted_by: AccountId,
        pub timestamp: u64,
    }

    /// Emitted when a batch Merkle root is verified.
    #[ink(event)]
    pub struct BatchMerkleRootVerified {
        #[ink(topic)]
        pub source_chain: ChainId,
        pub window_id: u64,
        pub merkle_root: Hash,
        pub verified_by: AccountId,
        pub timestamp: u64,
    }

    /// Emitted when a transaction is added to a batch window.
    #[ink(event)]
    pub struct TransactionAddedToBatch {
        #[ink(topic)]
        pub transaction_hash: Hash,
        #[ink(topic)]
        pub source_chain: ChainId,
        pub window_id: u64,
        pub timestamp: u64,
    }

    impl PropertyBridge {
        /// Creates a new PropertyBridge contract
        #[ink(constructor)]
        pub fn new(
            supported_chains: Vec<ChainId>,
            min_signatures: u8,
            max_signatures: u8,
            default_timeout: u64,
            gas_limit: u64,
        ) -> Self {
            let caller = Self::env().caller();
            let config = BridgeConfig {
                supported_chains: supported_chains.clone(),
                min_signatures_required: min_signatures,
                max_signatures_required: max_signatures,
                default_timeout_blocks: default_timeout,
                gas_limit_per_bridge: gas_limit,
                emergency_pause: false,
                metadata_preservation: true,
            };

            // Initialize chain info for supported chains
            let mut bridge = Self {
                config,
                bridge_requests: Mapping::default(),
                bridge_history: Mapping::default(),
                chain_info: Mapping::default(),
                verified_transactions: Mapping::default(),
                cross_chain_trades: Mapping::default(),
                cross_chain_tx_status: Mapping::default(),
                tx_hash_index: Mapping::default(),
                bridge_operators: vec![caller],
                validators: Vec::new(),
                validator_bit_positions: Mapping::default(),
                validator_slots: Vec::new(),
                request_counter: 0,
                transaction_counter: 0,
                cross_chain_trade_counter: 0,
                admin: caller,
                operator_public_keys: Mapping::default(),
                pending_admin_rotation: None,
                account_daily_requests: Mapping::default(),
                account_last_reset_day: Mapping::default(),
                chain_daily_volume: Mapping::default(),
                chain_last_reset_day: Mapping::default(),
                account_daily_volume: Mapping::default(),
                account_daily_volume_last_reset_day: Mapping::default(),
                rate_limit: crate::rate_limit_config::RateLimitConfig::default(),
                staking: crate::validator_staking::ValidatorStaking::default(),
                vote_sides: Mapping::default(),
                reentrancy_guard: ReentrancyGuard::new(),
                pause_flags: PauseFlags::none(),
                guardians: Vec::new(),
                pause_audit_log: Vec::new(),
                suspicious_config: SuspiciousActivityConfig::default_config(),
                account_block_request_count: Mapping::default(),
                account_block_request_block: Mapping::default(),
                chain_hourly_volume: Mapping::default(),
                chain_hourly_window_start: Mapping::default(),
                failed_signatures_window_count: 0,
                failed_signatures_window_start: 0,
                travel_rule_data: Mapping::default(),
                travel_rule_thresholds: Mapping::default(),
                emergency_signers: Vec::new(),
                emergency_threshold: 2, // Default threshold
                emergency_requests: Mapping::default(),
                emergency_request_counter: 0,
                frozen_assets: Mapping::default(),
                frozen_tokens: Mapping::default(),
                batch_merkle_roots: Mapping::default(),
                transaction_to_batch: Mapping::default(),
                batch_window_counter: Mapping::default(),
                batch_transactions: Mapping::default(),
                batch_window_size: 10, // Default batch size
                batch_window_start: Mapping::default(),
                batch_window_duration: 300, // Default 5 minutes in seconds
            };

            // Set up default chain information
            for chain_id in supported_chains {
                let chain_info = ChainBridgeInfo {
                    chain_id,
                    chain_name: format!("Chain-{}", chain_id),
                    bridge_contract_address: None,
                    is_active: true,
                    gas_multiplier: propchain_traits::constants::DEFAULT_GAS_MULTIPLIER,
                    confirmation_blocks: propchain_traits::constants::DEFAULT_CONFIRMATION_BLOCKS,
                    supported_tokens: Vec::new(),
                    chain_daily_limit: 10_000_000_000_000_000_000, // Example large default
                };
                bridge.chain_info.insert(chain_id, &chain_info);
            }

            bridge
        }

        /// Initiates a bridge request with multi-signature requirement
        #[ink(message)]
        pub fn initiate_bridge_multisig(
            &mut self,
            token_id: TokenId,
            destination_chain: ChainId,
            recipient: AccountId,
            required_signatures: u8,
            timeout_blocks: Option<u64>,
            metadata: PropertyMetadata,
        ) -> Result<u64, Error> {
            let caller = self.env().caller();

            // Granular pause check: blocks if `new_requests`, `all_operations`,
            // or the legacy `BridgeConfig::emergency_pause` is set.
            self.ensure_not_paused(BridgeOperation::NewRequest)?;

            // Suspicious-activity heuristic: per-block request burst.
            // If the burst threshold is hit on this very call, the auto-pause
            // kicks in and the offending request is also rejected.
            self.track_request_burst(caller)?;

            // Validate destination chain
            if !self.config.supported_chains.contains(&destination_chain) {
                return Err(Error::InvalidChain);
            }

            // Validate signature requirements
            if required_signatures < self.config.min_signatures_required
                || required_signatures > self.config.max_signatures_required
            {
                return Err(Error::InsufficientSignatures);
            }

            // Check if caller is authorized (token owner or approved operator)
            if !self.is_authorized_for_token(caller, token_id) {
                return Err(Error::Unauthorized);
            }

            // Enforce rate limiting
            // For NFT bridge, we count requests but value is 0 here since NFT value isn't strictly defined by amount.
            self.check_and_update_rate_limits(caller, destination_chain, 0, true)?;

            self.ensure_token_not_frozen(token_id)?;

            // Create bridge request
            self.request_counter += 1;
            let request_id = self.request_counter;
            let current_block = u64::from(self.env().block_number());
            let expires_at = timeout_blocks.map(|blocks| current_block.saturating_add(blocks));

            let request = StoredBridgeRequest::new(
                request_id,
                token_id,
                self.get_current_chain_id(),
                destination_chain,
                caller,
                recipient,
                required_signatures,
                current_block,
                expires_at,
                Vec::new(),
                0,
                metadata,
            );

            self.bridge_requests.insert(request_id, &request);

            // Initialize cross-chain transaction status: source leg starts in
            // `Submitted`, destination leg has `NotStarted` until a relayer
            // reports inclusion on the destination chain.
            self.init_cross_chain_status(
                request_id,
                token_id,
                request.source_chain,
                destination_chain,
            );

            self.env().emit_event(BridgeRequestCreated {
                request_id,
                token_id,
                source_chain: request.source_chain,
                destination_chain,
                requester: caller,
            });

            Ok(request_id)
        }

        /// Initiates a multi-hop bridge request that routes through one or more intermediate chains.
        #[ink(message)]
        pub fn initiate_multi_hop_bridge(
            &mut self,
            token_id: TokenId,
            route: Vec<ChainId>,
            recipient: AccountId,
            required_signatures: u8,
            timeout_blocks: Option<u64>,
            metadata: PropertyMetadata,
        ) -> Result<u64, Error> {
            let caller = self.env().caller();
            self.ensure_not_paused(BridgeOperation::NewRequest)?;
            self.track_request_burst(caller)?;

            if route.len() < 2 {
                return Err(Error::InvalidChain);
            }

            let current_chain = self.get_current_chain_id();
            if route[0] == current_chain {
                return Err(Error::InvalidChain);
            }
            if route
                .iter()
                .any(|chain| !self.config.supported_chains.contains(chain))
            {
                return Err(Error::InvalidChain);
            }

            if required_signatures < self.config.min_signatures_required
                || required_signatures > self.config.max_signatures_required
            {
                return Err(Error::InsufficientSignatures);
            }

            if !self.is_authorized_for_token(caller, token_id) {
                return Err(Error::Unauthorized);
            }

            // Non-panicking terminal-hop extraction: a caller-supplied route
            // must never be able to unwind the message with an untyped panic.
            let destination_chain = route.last().copied().ok_or(Error::InvalidChain)?;
            self.check_and_update_rate_limits(caller, destination_chain, 0, true)?;

            self.ensure_token_not_frozen(token_id)?;

            let total_gas_estimate = self.estimate_multi_hop_bridge_gas(route.clone())?;

            self.request_counter += 1;
            let request_id = self.request_counter;
            let current_block = u64::from(self.env().block_number());
            let expires_at = timeout_blocks.map(|blocks| current_block.saturating_add(blocks));

            let request = StoredBridgeRequest::new(
                request_id,
                token_id,
                current_chain,
                route[0],
                caller,
                recipient,
                required_signatures,
                current_block,
                expires_at,
                route.clone(),
                total_gas_estimate,
                metadata,
            );

            self.bridge_requests.insert(request_id, &request);
            self.init_cross_chain_status(request_id, token_id, current_chain, route[0]);

            self.env().emit_event(BridgeRequestCreated {
                request_id,
                token_id,
                source_chain: current_chain,
                destination_chain: route[0],
                requester: caller,
            });

            Ok(request_id)
        }

        /// Estimates the total gas for a multi-hop route.
        #[ink(message)]
        pub fn estimate_multi_hop_bridge_gas(&self, route: Vec<ChainId>) -> Result<u64, Error> {
            if route.is_empty() {
                return Err(Error::InvalidChain);
            }

            let mut total_gas = 0u64;
            for chain in route {
                let gas = self.estimate_bridge_gas(0, chain)?;
                total_gas = total_gas.checked_add(gas).ok_or(Error::GasLimitExceeded)?;
            }
            Ok(total_gas)
        }

        /// Returns the current multi-hop progress status for a bridge request.
        #[ink(message)]
        pub fn get_multi_hop_status(&self, request_id: u64) -> Result<MultiHopStatus, Error> {
            let request = self
                .bridge_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;
            Ok(request.multi_hop_status.clone())
        }

        /// Signs a bridge request
        #[ink(message)]
        pub fn sign_bridge_request(&mut self, request_id: u64, approve: bool) -> Result<(), Error> {
            let caller = self.env().caller();

            // Granular pause check: blocks if `signing` or `all_operations`
            // is set (or the legacy emergency-pause boolean).
            self.ensure_not_paused(BridgeOperation::Signing)?;

            // Check if caller is a registered validator (issue #203: only validators may sign)
            if !self.validators.contains(&caller) {
                return Err(Error::Unauthorized);
            }

            let mut request = self
                .bridge_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;
            self.normalize_signature_storage(&mut request)?;

            // Check if request has expired
            if let Some(expires_at) = request.expires_at {
                if u64::from(self.env().block_number()) > expires_at {
                    return Err(Error::RequestExpired);
                }
            }

            // Check if already signed
            let bit_position = self.get_validator_bit_position(caller)?;
            let already_signed = self.request_has_signature(&request, caller, bit_position);
            if already_signed {
                let prior_vote = self.vote_sides.get((request_id, caller)).unwrap_or(approve);
                if prior_vote == approve {
                    return Err(Error::AlreadySigned);
                }

                // The validator flip-flopped its vote for this request:
                // slash it and do not record the contradictory signal.
                let penalty = self.staking.slash(caller);
                let pool = self.staking.pool();
                self.env().emit_event(ValidatorSlashed {
                    validator: caller,
                    request_id: Some(request_id),
                    penalty,
                    slash_pool: pool,
                });
                return Err(Error::VoteConflict);
            }

            self.vote_sides.insert((request_id, caller), &approve);
            self.add_request_signature(&mut request, caller, bit_position)?;

            // Update status based on approval and signatures collected
            if !approve {
                request.status = BridgeOperationStatus::Failed;
                request.multi_hop_status = MultiHopStatus::Failed;
            } else if request.signature_count() >= request.required_signatures
                && self.signers_staked_weight(&request) >= self.staking_weight_quorum()
            {
                request.status = BridgeOperationStatus::Locked;
            }

            self.bridge_requests.insert(request_id, &request);

            // Suspicious-activity heuristic: surge of failed-signature votes
            // may indicate validator compromise or coordinated attack.
            if !approve {
                self.track_failed_signature(caller);
            }

            self.env().emit_event(BridgeRequestSigned {
                request_id,
                signer: caller,
                signatures_collected: request.signature_count(),
                signatures_required: request.required_signatures,
            });

            Ok(())
        }

        /// Register an ECDSA public key for cryptographic signature verification.
        #[ink(message)]
        pub fn register_operator_public_key(&mut self, public_key: [u8; 33]) -> Result<(), Error> {
            let caller = self.env().caller();
            if !self.bridge_operators.contains(&caller) {
                return Err(Error::Unauthorized);
            }
            self.operator_public_keys.insert(caller, &public_key);
            Ok(())
        }

        /// Canonical signature-binding payload for a signed bridge approval.
        ///
        /// Covers request_id, approve flag, caller, block, and the transfer
        /// amount + chains drawn from the STORED request (Issue #1111).
        fn signature_binding_hash(
            request_id: u64,
            approve: bool,
            caller: AccountId,
            block_number: u32,
            amount: u128,
            source_chain: ChainId,
            destination_chain: ChainId,
        ) -> Hash {
            propchain_traits::crypto::hash_encoded(&(
                request_id,
                approve,
                caller,
                block_number,
                amount,
                source_chain,
                destination_chain,
            ))
        }

        /// Sign a bridge request with optional ECDSA cryptographic signature verification.
        #[ink(message)]
        pub fn sign_bridge_request_with_signature(
            &mut self,
            request_id: u64,
            approve: bool,
            signed_approval: Option<propchain_traits::SignedApproval>,
        ) -> Result<(), Error> {
            let caller = self.env().caller();

            if let Some(ref approval) = signed_approval {
                let expected_key = self
                    .operator_public_keys
                    .get(caller)
                    .ok_or(Error::Unauthorized)?;

                // Bind the signature to the full request payload before doing
                // any crypto: the cheapest check fires first. The stored
                // request's amount (metadata.valuation), source chain and
                // destination chain must be covered so an approval cannot be
                // replayed against an altered transfer payload.
                let request = self
                    .bridge_requests
                    .get(request_id)
                    .ok_or(Error::InvalidRequest)?;
                let expected_hash = Self::signature_binding_hash(
                    request_id,
                    approve,
                    caller,
                    self.env().block_number(),
                    request.metadata.valuation,
                    request.source_chain,
                    request.destination_chain,
                );
                if approval.message_hash != <[u8; 32]>::from(expected_hash) {
                    return Err(Error::Unauthorized);
                }

                propchain_traits::crypto::verify_signed_approval(approval, &expected_key)
                    .map_err(|_| Error::Unauthorized)?;
            }

            self.sign_bridge_request(request_id, approve)
        }

        /// Executes a bridge request after collecting required signatures
        #[ink(message)]
        pub fn execute_bridge(&mut self, request_id: u64) -> Result<(), Error> {
            non_reentrant!(self, {
                let caller = self.env().caller();

                // Granular pause check: blocks if `execution` or
                // `all_operations` is set (or the legacy emergency-pause).
                self.ensure_not_paused(BridgeOperation::Execution)?;

                // Check if caller is a bridge operator
                if !self.bridge_operators.contains(&caller) {
                    return Err(Error::Unauthorized);
                }

                let mut request = self
                    .bridge_requests
                    .get(request_id)
                    .ok_or(Error::InvalidRequest)?;
                self.normalize_signature_storage(&mut request)?;

                // Check if request is ready for execution
                if request.status != BridgeOperationStatus::Locked {
                    return Err(Error::InvalidRequest);
                }

                // Check if enough signatures are collected
                if request.signature_count() < request.required_signatures {
                    return Err(Error::InsufficientSignatures);
                }

                // Approvals require staked-weight quorum, not a bare
                // signature count (#1109). Skipped when nothing is staked
                // (quorum is zero), preserving legacy behaviour.
                if self.signers_staked_weight(&request) < self.staking_weight_quorum() {
                    return Err(Error::InsufficientStakeWeight);
                }

                // FATF travel rule compliance check
                self.ensure_travel_rule_compliance(request_id, &request)?;

                self.ensure_token_not_frozen(request.token_id)?;

                // Generate transaction hash
                let transaction_hash = self.generate_transaction_hash(&request);
                let old_source_chain = request.source_chain;
                let old_destination_chain = request.destination_chain;

                // Create bridge transaction record
                self.transaction_counter += 1;
                let transaction = BridgeTransaction {
                    transaction_id: self.transaction_counter,
                    token_id: request.token_id,
                    source_chain: old_source_chain,
                    destination_chain: old_destination_chain,
                    sender: request.sender,
                    recipient: request.recipient,
                    transaction_hash,
                    timestamp: self.env().block_timestamp(),
                    gas_used: self.estimate_gas_usage(&request),
                    status: BridgeOperationStatus::InTransit,
                    metadata: request.metadata.clone(),
                };

                let is_last_hop = request.route.is_empty()
                    || (request.current_hop as usize + 1) >= request.route.len();

                if is_last_hop {
                    request.status = BridgeOperationStatus::Completed;
                    request.multi_hop_status = MultiHopStatus::HopCompleted;
                } else {
                    request.current_hop += 1;
                    request.source_chain = old_destination_chain;
                    request.destination_chain = request.route[request.current_hop as usize];
                    request.status = BridgeOperationStatus::Pending;
                    request.clear_signatures();
                    request.multi_hop_status = MultiHopStatus::InProgress;

                    self.env().emit_event(BridgeRequestCreated {
                        request_id,
                        token_id: request.token_id,
                        source_chain: request.source_chain,
                        destination_chain: request.destination_chain,
                        requester: request.sender,
                    });
                }

                self.bridge_requests.insert(request_id, &request);

                // Add transaction to batch window for batched verification
                self.add_transaction_to_batch(transaction_hash, old_source_chain);

                self.advance_cross_chain_status_on_execute(
                    request_id,
                    old_source_chain,
                    old_destination_chain,
                    transaction_hash,
                );

                if !is_last_hop {
                    self.init_cross_chain_status(
                        request_id,
                        request.token_id,
                        request.source_chain,
                        request.destination_chain,
                    );
                }

                // Add to bridge history. Histories are oldest-first and capped
                // at MAX_BRIDGE_HISTORY_PER_ACCOUNT: when the cap is exceeded
                // the oldest entries are drained from the front so reads stay
                // bounded and storage rent stays predictable (#1104).
                let mut history = self.bridge_history.get(request.sender).unwrap_or_default();
                history.push(transaction.clone());
                if history.len() > MAX_BRIDGE_HISTORY_PER_ACCOUNT {
                    let overflow = history.len() - MAX_BRIDGE_HISTORY_PER_ACCOUNT;
                    history.drain(..overflow);
                }
                self.bridge_history.insert(request.sender, &history);

                self.env().emit_event(BridgeExecuted {
                    request_id,
                    token_id: request.token_id,
                    transaction_hash,
                });

                Ok(())
            })
        }

        /// Recovers from a failed bridge operation
        #[ink(message)]
        pub fn recover_failed_bridge(
            &mut self,
            request_id: u64,
            recovery_action: RecoveryAction,
        ) -> Result<(), Error> {
            non_reentrant!(self, {
                let caller = self.env().caller();

                // Only admin can recover failed bridges
                if caller != self.admin {
                    return Err(Error::Unauthorized);
                }

                let mut request = self
                    .bridge_requests
                    .get(request_id)
                    .ok_or(Error::InvalidRequest)?;
                self.normalize_signature_storage(&mut request)?;

                // Check if request is in a failed state
                if !matches!(
                    request.status,
                    BridgeOperationStatus::Failed | BridgeOperationStatus::Expired
                ) {
                    return Err(Error::InvalidRequest);
                }

                // Execute recovery action
                match recovery_action {
                    RecoveryAction::UnlockToken => {
                        // Verify the full signer set was collected before the
                        // request failed — a partial signature set is not a
                        // valid unlock candidate (#1105).
                        if request.signature_count() < request.required_signatures {
                            return Err(Error::InsufficientSignatures);
                        }
                        // The token escrow itself is held by the source-chain
                        // property token contract; the bridge records the
                        // unlock and returns the escrowed value to the sender.
                        request.status = BridgeOperationStatus::Failed;
                        request.multi_hop_status = MultiHopStatus::Failed;
                        self.env().emit_event(BridgeRecovered {
                            request_id,
                            recovery_action,
                            refunded_amount: 0,
                        });
                    }
                    RecoveryAction::RefundGas => {
                        // Return the escrowed native gas for this request to
                        // the original sender (multi-hop requests carry a
                        // non-zero gas estimate; single-hop ones have none).
                        let refunded_amount = u128::from(request.total_gas_estimate);
                        request.status = BridgeOperationStatus::Failed;
                        request.multi_hop_status = MultiHopStatus::Failed;
                        self.refund_sender(request.sender, refunded_amount)?;
                        self.env().emit_event(BridgeRecovered {
                            request_id,
                            recovery_action,
                            refunded_amount,
                        });
                    }
                    RecoveryAction::RetryBridge => {
                        // Reset request to pending for retry
                        request.status = BridgeOperationStatus::Pending;
                        request.multi_hop_status = MultiHopStatus::InProgress;
                        request.clear_signatures();
                        self.env().emit_event(BridgeRecovered {
                            request_id,
                            recovery_action,
                            refunded_amount: 0,
                        });
                    }
                    RecoveryAction::CancelBridge => {
                        // Mark as cancelled
                        request.status = BridgeOperationStatus::Failed;
                        request.multi_hop_status = MultiHopStatus::Failed;
                        self.env().emit_event(BridgeRecovered {
                            request_id,
                            recovery_action,
                            refunded_amount: 0,
                        });
                    }
                }

                self.bridge_requests.insert(request_id, &request);

                Ok(())
            })
        }

        /// Transfer `amount` of native value back to `recipient` as part of a
        /// failed-bridge recovery. A zero amount is a no-op so recovery
        /// messages never fail on empty escrows (#1105).
        fn refund_sender(&mut self, recipient: AccountId, amount: u128) -> Result<(), Error> {
            if amount == 0 {
                return Ok(());
            }
            self.env()
                .transfer(recipient, amount)
                .map_err(|_| Error::TransferFailed)
        }

        // ── Travel rule (FATF) messages ────────────────────────────────────────

        /// Submit travel rule data for a bridge request (must be called before
        /// [`execute_bridge`] when the transfer amount exceeds the jurisdiction threshold).
        ///
        /// Only the request originator or the admin may submit travel rule data.
        /// The raw PII should be stored off-chain; supply its SHA-256 hash as `data.data_hash`.
        #[ink(message)]
        pub fn submit_travel_rule_data(
            &mut self,
            request_id: u64,
            data: TravelRuleData,
        ) -> Result<(), Error> {
            let caller = self.env().caller();

            let request = self
                .bridge_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;

            if request.sender != caller && caller != self.admin {
                return Err(Error::Unauthorized);
            }

            if self.travel_rule_data.contains(request_id) {
                return Err(Error::TravelRuleDataAlreadySubmitted);
            }

            let mut stored = data;
            stored.submitted_at = self.env().block_timestamp();
            self.travel_rule_data.insert(request_id, &stored);

            self.env().emit_event(TravelRuleDataSubmitted {
                request_id,
                originator_account: stored.originator_account,
                data_hash: stored.data_hash,
                timestamp: stored.submitted_at,
            });

            Ok(())
        }

        /// Return the on-chain travel rule record for `request_id`, or `None` if not yet submitted.
        /// The returned `data_hash` is a reference to the off-chain compliance payload.
        #[ink(message)]
        pub fn get_travel_rule_data(&self, request_id: u64) -> Option<TravelRuleData> {
            self.travel_rule_data.get(request_id)
        }

        /// Admin: set the minimum transfer amount above which travel rule data is required
        /// for transfers to `chain_id`.  Set to `u128::MAX` to disable for a jurisdiction.
        #[ink(message)]
        pub fn set_travel_rule_threshold(
            &mut self,
            chain_id: ChainId,
            threshold_amount: u128,
        ) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            self.travel_rule_thresholds
                .insert(chain_id, &threshold_amount);
            self.env().emit_event(TravelRuleThresholdUpdated {
                chain_id,
                threshold_amount,
                timestamp: self.env().block_timestamp(),
            });
            Ok(())
        }

        /// Return the travel rule threshold for `chain_id`.
        /// Defaults to `u128::MAX` (disabled) when no threshold has been configured.
        #[ink(message)]
        pub fn get_travel_rule_threshold(&self, chain_id: ChainId) -> u128 {
            self.travel_rule_thresholds
                .get(chain_id)
                .unwrap_or(u128::MAX)
        }

        // ── #201: Transaction rollback mechanism ─────────────────────────────────

        /// Rollback a failed or expired bridge transaction (#201).
        ///
        /// This provides a structured, atomic rollback path for bridge requests that
        /// got stuck in `Failed`, `Expired`, or `InTransit` states. Unlike the more
        /// general `recover_failed_bridge`, a rollback:
        ///
        ///   1. Resets the request to `Recovering` (prevents concurrent rollbacks).
        ///   2. Clears all collected signatures so the request cannot be accidentally
        ///      re-executed.
        ///   3. Marks the request as `Failed` (terminal rollback state).
        ///   4. Records the rollback block number for audit.
        ///   5. Emits a `BridgeRolledBack` event for off-chain indexers.
        ///
        /// Only the bridge admin may trigger a rollback.
        #[ink(message)]
        pub fn rollback_bridge_transaction(
            &mut self,
            request_id: u64,
            reason: String,
        ) -> Result<(), Error> {
            non_reentrant!(self, {
                let caller = self.env().caller();
                if caller != self.admin {
                    return Err(Error::Unauthorized);
                }

                let mut request = self
                    .bridge_requests
                    .get(request_id)
                    .ok_or(Error::InvalidRequest)?;

                // Only rollback requests that are in a non-terminal, non-completed state
                match request.status {
                    BridgeOperationStatus::Completed => {
                        // Completed requests cannot be rolled back — funds already moved
                        return Err(Error::InvalidRequest);
                    }
                    BridgeOperationStatus::None => {
                        return Err(Error::InvalidRequest);
                    }
                    _ => {}
                }

                // Step 1: mark as Recovering to prevent concurrent rollbacks
                request.status = BridgeOperationStatus::Recovering;
                self.bridge_requests.insert(request_id, &request);

                // Step 2: clear signatures so the request cannot be re-executed
                self.normalize_signature_storage(&mut request)?;
                request.clear_signatures();

                // Step 3: mark as Failed (terminal rollback state)
                request.status = BridgeOperationStatus::Failed;
                self.bridge_requests.insert(request_id, &request);

                // Step 4 + 5: emit structured rollback event for indexers
                self.env().emit_event(BridgeRolledBack {
                    request_id,
                    token_id: request.token_id,
                    requester: request.sender,
                    reason,
                    rolled_back_at: self.env().block_number(),
                });

                // Mark both source and destination legs as Failed in the
                // cross-chain tracker so external observers see a terminal
                // state instead of stale in-flight statuses.
                self.fail_cross_chain_status(
                    request_id,
                    request.source_chain,
                    request.destination_chain,
                );

                Ok(())
            })
        }

        /// Gets gas estimation for a bridge operation
        #[ink(message)]
        pub fn estimate_bridge_gas(
            &self,
            _token_id: TokenId,
            destination_chain: ChainId,
        ) -> Result<u64, Error> {
            let chain_info = self
                .chain_info
                .get(destination_chain)
                .ok_or(Error::InvalidChain)?;
            if !chain_info.is_active {
                return Err(Error::InvalidChain);
            }

            let base_gas = propchain_traits::constants::BRIDGE_BASE_GAS;
            let multiplier = u64::from(chain_info.gas_multiplier);
            let confirmation_blocks = u64::from(chain_info.confirmation_blocks);
            let adjusted_base = base_gas.saturating_mul(multiplier) / 100;
            let confirmation_overhead = adjusted_base.saturating_mul(confirmation_blocks) / 100;
            let estimated = adjusted_base.saturating_add(confirmation_overhead);

            Ok(estimated.min(self.config.gas_limit_per_bridge))
        }

        /// Monitors bridge status
        #[ink(message)]
        pub fn monitor_bridge_status(&self, request_id: u64) -> Option<BridgeMonitoringInfo> {
            let request = self.bridge_requests.get(request_id)?;

            Some(BridgeMonitoringInfo {
                bridge_request_id: request.request_id,
                token_id: request.token_id,
                source_chain: request.source_chain,
                destination_chain: request.destination_chain,
                status: request.status.clone(),
                created_at: request.created_at,
                expires_at: request.expires_at,
                signatures_collected: request.signature_count(),
                signatures_required: request.required_signatures,
                error_message: None,
            })
        }

        /// Returns the raw 256-bit signature bitmap for a bridge request.
        #[ink(message)]
        pub fn get_signature_bitmap(
            &self,
            request_id: u64,
        ) -> Result<[u8; SIGNATURE_BITMAP_BYTES], Error> {
            let request = self
                .bridge_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;
            Ok(self.bitmap_for_request(&request))
        }

        /// Returns the signers for a bridge request in account form.
        #[ink(message)]
        pub fn get_signer_list(&self, request_id: u64) -> Result<Vec<AccountId>, Error> {
            let request = self
                .bridge_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;
            Ok(self.signer_list_for_request(&request))
        }

        /// Verifies a bridge transaction
        #[ink(message)]
        pub fn verify_bridge_transaction(
            &self,
            transaction_hash: Hash,
            _source_chain: ChainId,
        ) -> bool {
            // Check if transaction is individually verified
            if self
                .verified_transactions
                .get(transaction_hash)
                .unwrap_or(false)
            {
                return true;
            }

            // Check if transaction is in a verified batch
            if let Some((source_chain, window_id)) = self.transaction_to_batch.get(transaction_hash)
            {
                let batch_key = (source_chain, window_id);
                if let Some(_merkle_root) = self.batch_merkle_roots.get(batch_key) {
                    // Transaction is in a batch that has a Merkle root submitted
                    // In production, this would verify the Merkle proof
                    // For now, we consider it verified if the batch has a root
                    return true;
                }
            }

            false
        }

        /// Gets a page of bridge history for an account.
        ///
        /// The history is stored oldest-first and capped at
        /// [`MAX_BRIDGE_HISTORY_PER_ACCOUNT`] entries per account. `page` is
        /// zero-indexed and `page_size` bounds the returned slice, so the
        /// UI-facing query never materialises the whole vector (#1104).
        #[ink(message)]
        pub fn get_bridge_history(
            &self,
            account: AccountId,
            page: u64,
            page_size: u64,
        ) -> Vec<BridgeTransaction> {
            let full = self.bridge_history.get(account).unwrap_or_default();
            bridge_history_pagination::PaginatedBridgeHistory::new(
                MAX_BRIDGE_HISTORY_PER_ACCOUNT,
            )
            .paginate(&full, page as usize, page_size as usize)
        }

        /// Quotes bridge fees for a DEX settlement.
        #[ink(message)]
        pub fn quote_cross_chain_trade(
            &self,
            destination_chain: ChainId,
            amount_in: u128,
        ) -> Result<BridgeFeeQuote, Error> {
            let chain_info = self
                .chain_info
                .get(destination_chain)
                .ok_or(Error::InvalidChain)?;
            let gas_estimate = self.estimate_bridge_gas(0, destination_chain)?;
            let protocol_fee = amount_in / 200;
            // Convert gas usage into an amount-based fee so totals stay in token units.
            let gas_fee = if self.config.gas_limit_per_bridge == 0 {
                0
            } else {
                let gas_ratio_bps = (u128::from(gas_estimate).saturating_mul(10_000))
                    / u128::from(self.config.gas_limit_per_bridge);
                let chain_risk_bps = u128::from(chain_info.confirmation_blocks).saturating_mul(10);
                let adjusted_bps = gas_ratio_bps.saturating_add(chain_risk_bps).min(2_500);
                amount_in.saturating_mul(adjusted_bps) / 10_000
            };
            Ok(BridgeFeeQuote {
                destination_chain,
                gas_estimate,
                protocol_fee,
                total_fee: protocol_fee.saturating_add(gas_fee),
            })
        }

        /// Registers a cross-chain DEX trade intent on the bridge.
        #[ink(message)]
        pub fn register_cross_chain_trade(
            &mut self,
            pair_id: u64,
            order_id: Option<u64>,
            destination_chain: ChainId,
            recipient: AccountId,
            amount_in: u128,
            min_amount_out: u128,
        ) -> Result<u64, Error> {
            let caller = self.env().caller();

            // Granular pause check: blocks if `cross_chain_trades` or
            // `all_operations` is set (or the legacy emergency-pause).
            self.ensure_not_paused(BridgeOperation::CrossChainTrade)?;

            if !self.config.supported_chains.contains(&destination_chain) {
                return Err(Error::InvalidChain);
            }

            // Suspicious-activity heuristic: rolling 1-hour per-chain volume.
            self.track_chain_volume(caller, destination_chain, amount_in)?;

            // Enforce rate limiting
            // For cross-chain trades, we track the volume (amount_in) but don't count it as an NFT request.
            self.check_and_update_rate_limits(caller, destination_chain, amount_in, false)?;

            self.cross_chain_trade_counter += 1;
            let trade_id = self.cross_chain_trade_counter;
            let quote = self.quote_cross_chain_trade(destination_chain, amount_in)?;
            let intent = CrossChainTradeIntent {
                trade_id,
                pair_id,
                order_id,
                source_chain: self.get_current_chain_id(),
                destination_chain,
                trader: self.env().caller(),
                recipient,
                amount_in,
                min_amount_out,
                bridge_request_id: None,
                bridge_fee_quote: quote,
                status: CrossChainTradeStatus::Pending,
                created_at: self.env().block_timestamp(),
            };
            self.cross_chain_trades.insert(trade_id, &intent);
            Ok(trade_id)
        }

        /// Attaches a bridge request to a pending cross-chain trade.
        #[ink(message)]
        pub fn attach_bridge_request_to_trade(
            &mut self,
            trade_id: u64,
            bridge_request_id: u64,
        ) -> Result<(), Error> {
            let caller = self.env().caller();

            // Pause-aware: still allow admin recovery actions even when
            // cross-chain trades are paused.
            if caller != self.admin {
                self.ensure_not_paused(BridgeOperation::CrossChainTrade)?;
            }

            let mut trade = self
                .cross_chain_trades
                .get(trade_id)
                .ok_or(Error::InvalidRequest)?;
            if caller != trade.trader && caller != self.admin {
                return Err(Error::Unauthorized);
            }
            trade.bridge_request_id = Some(bridge_request_id);
            trade.status = CrossChainTradeStatus::BridgeRequested;
            self.cross_chain_trades.insert(trade_id, &trade);
            Ok(())
        }

        /// Marks a cross-chain trade settlement as complete.
        #[ink(message)]
        pub fn settle_cross_chain_trade(&mut self, trade_id: u64) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin && !self.bridge_operators.contains(&caller) {
                return Err(Error::Unauthorized);
            }

            // Pause-aware: admin can always finalize trades for recovery,
            // operators are blocked while cross-chain trades are paused.
            if caller != self.admin {
                self.ensure_not_paused(BridgeOperation::CrossChainTrade)?;
            }

            let mut trade = self
                .cross_chain_trades
                .get(trade_id)
                .ok_or(Error::InvalidRequest)?;
            trade.status = CrossChainTradeStatus::Settled;
            self.cross_chain_trades.insert(trade_id, &trade);
            Ok(())
        }

        /// Gets a cross-chain trade settlement intent.
        #[ink(message)]
        pub fn get_cross_chain_trade(&self, trade_id: u64) -> Option<CrossChainTradeIntent> {
            self.cross_chain_trades.get(trade_id)
        }

        /// Adds a bridge operator
        #[ink(message)]
        pub fn add_bridge_operator(&mut self, operator: AccountId) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            if !self.bridge_operators.contains(&operator) {
                self.bridge_operators.push(operator);
            }

            Ok(())
        }

        /// Removes a bridge operator
        #[ink(message)]
        pub fn remove_bridge_operator(&mut self, operator: AccountId) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            self.bridge_operators.retain(|op| op != &operator);
            Ok(())
        }

        /// Checks if an account is a bridge operator
        #[ink(message)]
        pub fn is_bridge_operator(&self, account: AccountId) -> bool {
            self.bridge_operators.contains(&account)
        }

        /// Gets all bridge operators
        #[ink(message)]
        pub fn get_bridge_operators(&self) -> Vec<AccountId> {
            self.bridge_operators.clone()
        }

        /// Adds a validator (admin only). Only validators may sign bridge requests (issue #203).
        #[ink(message)]
        pub fn add_validator(&mut self, validator: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            if self.validators.contains(&validator) {
                return Ok(());
            }
            self.assign_validator_bit_position(validator)?;
            self.validators.push(validator);
            Ok(())
        }

        /// Removes a validator (admin only).
        #[ink(message)]
        pub fn remove_validator(&mut self, validator: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            self.validators.retain(|v| v != &validator);
            Ok(())
        }

        /// Returns all registered validators.
        #[ink(message)]
        pub fn get_validators(&self) -> Vec<AccountId> {
            self.validators.clone()
        }

        /// Returns whether an account is a registered validator.
        #[ink(message)]
        pub fn is_validator(&self, account: AccountId) -> bool {
            self.validators.contains(&account)
        }

        /// Self-stakes as a registered validator (#1109).
        ///
        /// Approvals require a staked-weight quorum of `total_staked`
        /// (`STAKED_QUORUM_BPS`, default 60%), so staking increases the
        /// influence a validator's signature carries in the multi-sig.
        #[ink(message)]
        pub fn stake_validator(&mut self, amount: u128) -> Result<(), Error> {
            let caller = self.env().caller();
            if !self.validators.contains(&caller) {
                return Err(Error::Unauthorized);
            }
            self.staking
                .stake(caller, amount)
                .map_err(|_| Error::InvalidRequest)?;

            let total_staked = self.staking.total();
            self.env().emit_event(ValidatorStaked {
                validator: caller,
                amount,
                total_staked,
            });
            Ok(())
        }

        /// Withdraws stake previously self-staked by the caller (#1109).
        #[ink(message)]
        pub fn withdraw_stake(&mut self, amount: u128) -> Result<(), Error> {
            let caller = self.env().caller();
            if !self.validators.contains(&caller) {
                return Err(Error::Unauthorized);
            }
            self.staking
                .unstake(caller, amount)
                .map_err(|_| Error::InvalidRequest)?;

            let total_staked = self.staking.total();
            self.env().emit_event(ValidatorUnstaked {
                validator: caller,
                amount,
                total_staked,
            });
            Ok(())
        }

        /// Manually slashes a validator's stake into the slash pool
        /// (admin only). Validators are also slashed automatically when they
        /// cast a conflicting vote on a bridge request (#1109).
        #[ink(message)]
        pub fn slash_validator(&mut self, validator: AccountId) -> Result<u128, Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            let penalty = self.staking.slash(validator);
            let pool = self.staking.pool();
            self.env().emit_event(ValidatorSlashed {
                validator,
                request_id: None,
                penalty,
                slash_pool: pool,
            });
            Ok(penalty)
        }

        /// Returns the staked weight of an account (0 when unstaked) (#1109).
        #[ink(message)]
        pub fn get_validator_stake(&self, account: AccountId) -> u128 {
            self.staking.weight(account)
        }

        /// Returns the total amount staked across all validators (#1109).
        #[ink(message)]
        pub fn get_total_staked(&self) -> u128 {
            self.staking.total()
        }

        /// Returns the accumulated slash pool (#1109).
        #[ink(message)]
        pub fn get_slash_pool(&self) -> u128 {
            self.staking.pool()
        }

        /// Updates bridge configuration (admin only)
        #[ink(message)]
        pub fn update_config(&mut self, config: BridgeConfig) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            self.config = config;
            Ok(())
        }

        /// Gets current bridge configuration
        #[ink(message)]
        pub fn get_config(&self) -> BridgeConfig {
            self.config.clone()
        }

        /// Updates the bridge rate-limit configuration (admin only) (#1107).
        ///
        /// Every rate-limit decision in [`check_and_update_rate_limits`]
        /// routes through this config; the previous hardcoded counter in
        /// `BridgeConfig` has been removed.
        #[ink(message)]
        pub fn set_rate_limit_config(
            &mut self,
            config: crate::rate_limit_config::RateLimitConfig,
        ) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            config.validate().map_err(|_| Error::InvalidRateLimit)?;

            let admin = self.admin;
            let window_seconds = config.window_seconds;
            let max_requests_per_day = config.max_requests_per_day;
            let max_value_per_day = config.max_value_per_day;
            self.rate_limit = config;

            self.env().emit_event(RateLimitConfigUpdated {
                admin,
                window_seconds,
                max_requests_per_day,
                max_value_per_day,
            });
            Ok(())
        }

        /// Gets the current rate-limit configuration (#1107).
        #[ink(message)]
        pub fn get_rate_limit_config(&self) -> crate::rate_limit_config::RateLimitConfig {
            self.rate_limit
        }

        /// Pauses or unpauses the bridge (admin only).
        ///
        /// Backwards-compatible entry point: `paused = true` sets the master
        /// kill-switch via [`apply_pause`] (full audit + event), and
        /// `paused = false` clears every pause flag via [`apply_unpause`].
        #[ink(message)]
        pub fn set_emergency_pause(&mut self, paused: bool) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            if paused {
                self.apply_pause(
                    caller,
                    PauseFlags::all(),
                    PauseReason::ManualAdmin,
                    Some(String::from("Legacy set_emergency_pause(true)")),
                );
            } else {
                self.apply_unpause(caller, PauseFlags::all());
            }
            Ok(())
        }

        /// Gets chain information
        #[ink(message)]
        pub fn get_chain_info(&self, chain_id: ChainId) -> Option<ChainBridgeInfo> {
            self.chain_info.get(chain_id)
        }

        /// Updates chain information (admin only)
        #[ink(message)]
        pub fn update_chain_info(
            &mut self,
            chain_id: ChainId,
            info: ChainBridgeInfo,
        ) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            self.chain_info.insert(chain_id, &info);
            Ok(())
        }

        /// Request a two-step admin rotation with cooldown.
        #[ink(message)]
        pub fn request_admin_rotation(&mut self, new_admin: AccountId) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            let block = self.env().block_number();
            let effective_at =
                block.saturating_add(propchain_traits::constants::KEY_ROTATION_COOLDOWN_BLOCKS);

            self.pending_admin_rotation = Some(propchain_traits::KeyRotationRequest {
                old_account: caller,
                new_account: new_admin,
                requested_at: block,
                effective_at,
                confirmed: false,
            });

            Ok(())
        }

        /// Confirm a pending admin rotation after cooldown.
        #[ink(message)]
        pub fn confirm_admin_rotation(&mut self) -> Result<(), Error> {
            let caller = self.env().caller();
            let block = self.env().block_number();

            let request = self
                .pending_admin_rotation
                .as_ref()
                .ok_or(Error::InvalidRequest)?;

            if request.new_account != caller {
                return Err(Error::Unauthorized);
            }
            if block < request.effective_at {
                return Err(Error::InvalidRequest);
            }
            let expiry = request
                .effective_at
                .saturating_add(propchain_traits::constants::KEY_ROTATION_EXPIRY_BLOCKS);
            if block > expiry {
                self.pending_admin_rotation = None;
                return Err(Error::RequestExpired);
            }

            self.admin = caller;
            self.pending_admin_rotation = None;
            Ok(())
        }

        /// Cancel a pending admin rotation.
        #[ink(message)]
        pub fn cancel_admin_rotation(&mut self) -> Result<(), Error> {
            let caller = self.env().caller();
            let request = self
                .pending_admin_rotation
                .as_ref()
                .ok_or(Error::InvalidRequest)?;

            if caller != request.old_account && caller != request.new_account {
                return Err(Error::Unauthorized);
            }

            self.pending_admin_rotation = None;
            Ok(())
        }

        // ── Emergency pause / circuit-breaker (TASK 2) ─────────────────────

        /// Register a guardian. Guardians can trigger an emergency pause but
        /// cannot unpause; only the admin may lift a pause. Admin only.
        #[ink(message)]
        pub fn add_guardian(&mut self, guardian: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            if !self.guardians.contains(&guardian) {
                self.guardians.push(guardian);
                self.env().emit_event(GuardianSetUpdated {
                    guardian,
                    added: true,
                });
            }
            Ok(())
        }

        /// Remove a guardian. Admin only.
        #[ink(message)]
        pub fn remove_guardian(&mut self, guardian: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            let before = self.guardians.len();
            self.guardians.retain(|g| g != &guardian);
            if self.guardians.len() != before {
                self.env().emit_event(GuardianSetUpdated {
                    guardian,
                    added: false,
                });
            }
            Ok(())
        }

        /// Returns whether `account` is a registered guardian.
        #[ink(message)]
        pub fn is_guardian(&self, account: AccountId) -> bool {
            self.guardians.contains(&account)
        }

        /// Returns the full guardian set.
        #[ink(message)]
        pub fn get_guardians(&self) -> Vec<AccountId> {
            self.guardians.clone()
        }

        /// Trigger an emergency pause. The `flags` argument is OR-merged
        /// onto the existing flags so partial pauses can be escalated
        /// (e.g. "new requests" -> "new requests + signing") without
        /// clobbering already-set bits. Both admin and guardians may call.
        ///
        /// `reason` categorizes the incident for dashboards; `detail` is an
        /// optional free-form string (incident ticket / IoC / etc.).
        #[ink(message)]
        pub fn emergency_pause(
            &mut self,
            flags: PauseFlags,
            reason: PauseReason,
            detail: Option<String>,
        ) -> Result<(), Error> {
            let caller = self.env().caller();
            let is_admin = caller == self.admin;
            let is_guardian = self.guardians.contains(&caller);
            if !is_admin && !is_guardian {
                return Err(Error::NotGuardian);
            }
            // Reject "empty pause" calls so we don't pollute the audit log.
            if !(flags.all_operations
                || flags.new_requests
                || flags.signing
                || flags.execution
                || flags.cross_chain_trades)
            {
                return Err(Error::InvalidRequest);
            }
            self.apply_pause(caller, flags, reason, detail);
            Ok(())
        }

        /// Lift an emergency pause. The `flags` argument tells *which* bits
        /// to clear (the rest stay paused). Pass [`PauseFlags::all()`] for a
        /// full unpause. Admin only — guardians may pause but not unpause.
        #[ink(message)]
        pub fn emergency_unpause(&mut self, flags: PauseFlags) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }
            self.apply_unpause(caller, flags);
            Ok(())
        }

        /// Returns whether `op` is currently paused (either via its own
        /// flag or via the master `all_operations` flag).
        #[ink(message)]
        pub fn is_operation_paused(&self, op: BridgeOperation) -> bool {
            self.is_op_paused(op)
        }

        /// Returns the full pause-flag snapshot.
        #[ink(message)]
        pub fn get_pause_flags(&self) -> PauseFlags {
            self.pause_flags
        }

        /// Returns the chronological pause/unpause audit log.
        #[ink(message)]
        pub fn get_pause_audit_log(&self) -> Vec<PauseAuditEntry> {
            self.pause_audit_log.clone()
        }

        /// Generic audit-log accessor (#1110). The pause audit log is the
        /// one instance of [`audit_log_bounded::BoundedAuditLog`], stored
        /// capped at [`PAUSE_AUDIT_LOG_LIMIT`] entries.
        #[ink(message)]
        pub fn get_audit_logs(&self) -> Vec<PauseAuditEntry> {
            self.pause_audit_log.clone()
        }

        /// Returns the current suspicious-activity thresholds.
        #[ink(message)]
        pub fn get_suspicious_config(&self) -> SuspiciousActivityConfig {
            self.suspicious_config.clone()
        }

        /// Update the suspicious-activity thresholds. Admin only.
        #[ink(message)]
        pub fn update_suspicious_config(
            &mut self,
            config: SuspiciousActivityConfig,
        ) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            self.suspicious_config = config;
            Ok(())
        }

        /// Manually report a suspicious activity event from off-chain
        /// monitoring. Admin or guardians may call. The contract emits a
        /// [`SuspiciousActivityDetected`] event and, when
        /// `auto_pause_enabled` is on, immediately triggers an emergency
        /// pause for the relevant operation class.
        #[ink(message)]
        pub fn report_suspicious_activity(
            &mut self,
            reason: PauseReason,
            subject: AccountId,
            chain_id: Option<ChainId>,
            measured: u128,
            threshold: u128,
            detail: Option<String>,
        ) -> Result<(), Error> {
            let caller = self.env().caller();
            let is_admin = caller == self.admin;
            let is_guardian = self.guardians.contains(&caller);
            if !is_admin && !is_guardian {
                return Err(Error::NotGuardian);
            }
            let auto_pause =
                self.suspicious_config.auto_pause_enabled && measured >= threshold && threshold > 0;

            self.env().emit_event(SuspiciousActivityDetected {
                reason: reason.clone(),
                subject,
                chain_id,
                measured,
                threshold,
                triggered_pause: auto_pause,
                timestamp: self.env().block_timestamp(),
            });

            if auto_pause {
                let flags = pause_flags_for_reason(&reason);
                self.apply_pause(caller, flags, reason, detail);
            }
            Ok(())
        }

        // ── Emergency multi-sig for pause/freeze operations ─────────────────

        /// Add an emergency signer. Admin only.
        #[ink(message)]
        pub fn add_emergency_signer(&mut self, signer: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            if !self.emergency_signers.contains(&signer) {
                self.emergency_signers.push(signer);
            }
            Ok(())
        }

        /// Remove an emergency signer. Admin only.
        #[ink(message)]
        pub fn remove_emergency_signer(&mut self, signer: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            self.emergency_signers.retain(|s| s != &signer);
            Ok(())
        }

        /// Set the emergency signature threshold. Admin only.
        #[ink(message)]
        pub fn set_emergency_threshold(&mut self, threshold: u8) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            if threshold == 0 || threshold > self.emergency_signers.len() as u8 {
                return Err(Error::InsufficientSignatures);
            }
            self.emergency_threshold = threshold;
            Ok(())
        }

        /// Get the current emergency signers and threshold.
        #[ink(message)]
        pub fn get_emergency_config(&self) -> (Vec<AccountId>, u8) {
            (self.emergency_signers.clone(), self.emergency_threshold)
        }

        /// Propose a bridge pause via emergency multi-sig.
        #[ink(message)]
        pub fn propose_pause_bridge(
            &mut self,
            flags: PauseFlags,
            reason: PauseReason,
            detail: Option<String>,
            timeout_blocks: Option<u64>,
        ) -> Result<u64, Error> {
            let caller = self.env().caller();
            if !self.emergency_signers.contains(&caller) {
                return Err(Error::NotEmergencySigner);
            }

            self.emergency_request_counter += 1;
            let request_id = self.emergency_request_counter;
            let current_block = u64::from(self.env().block_number());
            let expires_at = timeout_blocks.map(|blocks| current_block.saturating_add(blocks));

            let request = EmergencyRequest {
                request_id,
                request_type: EmergencyRequestType::PauseBridge,
                proposed_by: caller,
                signatures: vec![caller],
                created_at: current_block,
                expires_at,
                executed: false,
                pause_flags: Some(flags),
                pause_reason: Some(reason),
                pause_detail: detail,
                asset_address: None,
                freeze_reason: None,
            };

            self.emergency_requests.insert(request_id, &request);

            self.env().emit_event(EmergencyRequestCreated {
                request_id,
                request_type: EmergencyRequestType::PauseBridge,
                proposed_by: caller,
                timestamp: self.env().block_timestamp(),
            });

            Ok(request_id)
        }

        /// Propose an asset freeze via emergency multi-sig.
        #[ink(message)]
        pub fn propose_freeze_asset(
            &mut self,
            asset_address: AccountId,
            reason: String,
            _affects_inflight: bool,
            timeout_blocks: Option<u64>,
        ) -> Result<u64, Error> {
            let caller = self.env().caller();
            if !self.emergency_signers.contains(&caller) {
                return Err(Error::NotEmergencySigner);
            }

            self.emergency_request_counter += 1;
            let request_id = self.emergency_request_counter;
            let current_block = u64::from(self.env().block_number());
            let expires_at = timeout_blocks.map(|blocks| current_block.saturating_add(blocks));

            let request = EmergencyRequest {
                request_id,
                request_type: EmergencyRequestType::FreezeAsset,
                proposed_by: caller,
                signatures: vec![caller],
                created_at: current_block,
                expires_at,
                executed: false,
                pause_flags: None,
                pause_reason: None,
                pause_detail: None,
                asset_address: Some(asset_address),
                freeze_reason: Some(reason),
            };

            self.emergency_requests.insert(request_id, &request);

            self.env().emit_event(EmergencyRequestCreated {
                request_id,
                request_type: EmergencyRequestType::FreezeAsset,
                proposed_by: caller,
                timestamp: self.env().block_timestamp(),
            });

            Ok(request_id)
        }

        /// Sign an emergency multi-sig request.
        #[ink(message)]
        pub fn sign_emergency_request(&mut self, request_id: u64) -> Result<(), Error> {
            let caller = self.env().caller();
            if !self.emergency_signers.contains(&caller) {
                return Err(Error::NotEmergencySigner);
            }

            let mut request = self
                .emergency_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;

            if request.executed {
                return Err(Error::EmergencyRequestAlreadyExecuted);
            }

            if let Some(expires_at) = request.expires_at {
                if u64::from(self.env().block_number()) > expires_at {
                    return Err(Error::EmergencyRequestExpired);
                }
            }

            if request.signatures.contains(&caller) {
                return Err(Error::AlreadySigned);
            }

            request.signatures.push(caller);
            self.emergency_requests.insert(request_id, &request);

            self.env().emit_event(EmergencyRequestSigned {
                request_id,
                signer: caller,
                signatures_collected: request.signatures.len() as u8,
                signatures_required: self.emergency_threshold,
            });

            Ok(())
        }

        /// Execute an emergency multi-sig request once threshold is reached.
        #[ink(message)]
        pub fn execute_emergency_request(&mut self, request_id: u64) -> Result<(), Error> {
            let caller = self.env().caller();
            if !self.emergency_signers.contains(&caller) {
                return Err(Error::NotEmergencySigner);
            }

            let mut request = self
                .emergency_requests
                .get(request_id)
                .ok_or(Error::InvalidRequest)?;

            if request.executed {
                return Err(Error::EmergencyRequestAlreadyExecuted);
            }

            if let Some(expires_at) = request.expires_at {
                if u64::from(self.env().block_number()) > expires_at {
                    return Err(Error::EmergencyRequestExpired);
                }
            }

            if request.signatures.len() < self.emergency_threshold as usize {
                return Err(Error::InsufficientEmergencySignatures);
            }

            request.executed = true;
            self.emergency_requests.insert(request_id, &request);

            match request.request_type {
                EmergencyRequestType::PauseBridge => {
                    let flags = request.pause_flags.ok_or(Error::InvalidRequest)?;
                    let reason = request.pause_reason.ok_or(Error::InvalidRequest)?;
                    let detail = request.pause_detail.clone();
                    self.apply_pause(caller, flags, reason, detail);
                }
                EmergencyRequestType::FreezeAsset => {
                    let asset_address = request.asset_address.ok_or(Error::InvalidRequest)?;
                    let freeze_reason = request.freeze_reason.ok_or(Error::InvalidRequest)?;
                    self.apply_asset_freeze(caller, asset_address, freeze_reason, true);
                }
            }

            self.env().emit_event(EmergencyRequestExecuted {
                request_id,
                request_type: request.request_type,
                executed_by: caller,
                timestamp: self.env().block_timestamp(),
            });

            Ok(())
        }

        /// Get an emergency request by ID.
        #[ink(message)]
        pub fn get_emergency_request(&self, request_id: u64) -> Option<EmergencyRequest> {
            self.emergency_requests.get(request_id)
        }

        /// Check if an asset is frozen.
        #[ink(message)]
        pub fn is_asset_frozen(&self, asset_address: AccountId) -> bool {
            self.frozen_assets.get(asset_address).is_some()
        }

        /// Get freeze info for an asset.
        #[ink(message)]
        pub fn get_asset_freeze_info(&self, asset_address: AccountId) -> Option<AssetFreezeInfo> {
            self.frozen_assets.get(asset_address)
        }

        /// Unfreeze an asset. Admin only.
        #[ink(message)]
        pub fn unfreeze_asset(&mut self, asset_address: AccountId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }

            if self.frozen_assets.get(asset_address).is_none() {
                return Err(Error::AssetNotFrozen);
            }

            self.frozen_assets.remove(asset_address);

            self.env().emit_event(AssetUnfrozen {
                asset_address,
                unfrozen_by: self.env().caller(),
                timestamp: self.env().block_timestamp(),
            });

            Ok(())
        }

        // ── Freeze-by-token (#12) ──────────────────────────────────────────────

        /// Freeze a token by its ID. Admin only.
        /// Once frozen, all bridge operations involving this token_id are blocked.
        #[ink(message)]
        pub fn freeze_token(&mut self, token_id: TokenId) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin {
                return Err(Error::Unauthorized);
            }

            if self.frozen_tokens.get(token_id).unwrap_or(false) {
                return Err(Error::AssetAlreadyFrozen);
            }

            self.frozen_tokens.insert(token_id, &true);

            self.env().emit_event(TokenFrozen {
                token_id,
                frozen_by: caller,
                timestamp: self.env().block_timestamp(),
            });

            Ok(())
        }

        /// Unfreeze a token by its ID. Admin only.
        #[ink(message)]
        pub fn unfreeze_token(&mut self, token_id: TokenId) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }

            if !self.frozen_tokens.get(token_id).unwrap_or(false) {
                return Err(Error::AssetNotFrozen);
            }

            // Remove the key entirely instead of writing an explicit `false`
            // so no stale boolean value survives on the next storage scan.
            // `is_token_frozen` / `ensure_token_not_frozen` already default to
            // "not frozen" for absent keys (#1106).
            self.frozen_tokens.remove(token_id);

            self.env().emit_event(TokenUnfrozen {
                token_id,
                unfrozen_by: self.env().caller(),
                timestamp: self.env().block_timestamp(),
            });

            Ok(())
        }

        /// Check whether a token is currently frozen by its ID.
        #[ink(message)]
        pub fn is_token_frozen(&self, token_id: TokenId) -> bool {
            self.frozen_tokens.get(token_id).unwrap_or(false)
        }

        /// Apply an asset freeze to storage.
        fn apply_asset_freeze(
            &mut self,
            frozen_by: AccountId,
            asset_address: AccountId,
            reason: String,
            affects_inflight: bool,
        ) {
            let freeze_info = AssetFreezeInfo {
                asset_address,
                frozen_by,
                frozen_at: self.env().block_timestamp(),
                reason: reason.clone(),
                affects_inflight,
            };

            self.frozen_assets.insert(asset_address, &freeze_info);

            self.env().emit_event(AssetFrozen {
                asset_address,
                frozen_by,
                reason,
                affects_inflight,
                timestamp: self.env().block_timestamp(),
            });
        }

        /// Check if an asset transfer should be blocked due to an AccountId-keyed
        /// contract-level freeze (`propose_freeze_asset` / emergency multi-sig).
        /// Bridge initiation now gates on `ensure_token_not_frozen` (token_id-keyed);
        /// this remains for the emergency asset-freeze feature to wire in.
        #[allow(dead_code)]
        fn ensure_asset_not_frozen(&self, asset_address: AccountId) -> Result<(), Error> {
            if let Some(freeze_info) = self.frozen_assets.get(asset_address) {
                if freeze_info.affects_inflight {
                    return Err(Error::OperationPaused);
                }
            }
            Ok(())
        }

        /// Check that a token is not frozen; returns `AssetAlreadyFrozen` if it is.
        /// Used by initiate_bridge_multisig, initiate_multi_hop_bridge, and execute_bridge.
        fn ensure_token_not_frozen(&self, token_id: TokenId) -> Result<(), Error> {
            if self.frozen_tokens.get(token_id).unwrap_or(false) {
                return Err(Error::AssetAlreadyFrozen);
            }
            Ok(())
        }

        // ── Batched Merkle verification for performance ─────────────────────

        /// Configure batch verification parameters. Admin only.
        #[ink(message)]
        pub fn configure_batch_verification(
            &mut self,
            window_size: u64,
            window_duration: u64,
        ) -> Result<(), Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            if window_size == 0 || window_duration == 0 {
                return Err(Error::InvalidRequest);
            }
            self.batch_window_size = window_size;
            self.batch_window_duration = window_duration;
            Ok(())
        }

        /// Get the current batch verification configuration.
        #[ink(message)]
        pub fn get_batch_config(&self) -> (u64, u64) {
            (self.batch_window_size, self.batch_window_duration)
        }

        /// Get or create a batch window for a source chain.
        fn get_or_create_batch_window(&mut self, source_chain: ChainId) -> (ChainId, u64) {
            let current_time = self.env().block_timestamp();
            let window_start = self.batch_window_start.get(source_chain).unwrap_or(0);
            let window_duration = self.batch_window_duration;

            // Check if we need to create a new window
            if window_start == 0 || current_time >= window_start.saturating_add(window_duration) {
                let window_counter = self.batch_window_counter.get(source_chain).unwrap_or(0) + 1;
                self.batch_window_counter
                    .insert(source_chain, &window_counter);
                self.batch_window_start.insert(source_chain, &current_time);

                self.env().emit_event(BatchWindowCreated {
                    source_chain,
                    window_id: window_counter,
                    window_start: current_time,
                    window_duration,
                    timestamp: current_time,
                });

                (source_chain, window_counter)
            } else {
                let window_id = self.batch_window_counter.get(source_chain).unwrap_or(0);
                (source_chain, window_id)
            }
        }

        /// Add a transaction to a batch window.
        fn add_transaction_to_batch(
            &mut self,
            transaction_hash: Hash,
            source_chain: ChainId,
        ) -> (ChainId, u64) {
            let (chain, window_id) = self.get_or_create_batch_window(source_chain);
            let batch_key = (chain, window_id);

            // Add transaction to batch
            let mut transactions = self.batch_transactions.get(batch_key).unwrap_or_default();
            transactions.push(transaction_hash);
            self.batch_transactions.insert(batch_key, &transactions);

            // Map transaction to batch
            self.transaction_to_batch
                .insert(transaction_hash, &batch_key);

            self.env().emit_event(TransactionAddedToBatch {
                transaction_hash,
                source_chain: chain,
                window_id,
                timestamp: self.env().block_timestamp(),
            });

            batch_key
        }

        /// Submit a batch Merkle root for verification. Admin or operators only.
        #[ink(message)]
        pub fn submit_batch_merkle_root(
            &mut self,
            source_chain: ChainId,
            window_id: u64,
            merkle_root: Hash,
        ) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin && !self.bridge_operators.contains(&caller) {
                return Err(Error::Unauthorized);
            }

            let batch_key = (source_chain, window_id);
            let transactions = self
                .batch_transactions
                .get(batch_key)
                .ok_or(Error::InvalidRequest)?;

            if transactions.is_empty() {
                return Err(Error::InvalidRequest);
            }

            self.batch_merkle_roots.insert(batch_key, &merkle_root);

            self.env().emit_event(BatchMerkleRootSubmitted {
                source_chain,
                window_id,
                merkle_root,
                transaction_count: transactions.len() as u64,
                submitted_by: caller,
                timestamp: self.env().block_timestamp(),
            });

            Ok(())
        }

        /// Verify a batch Merkle root. Admin or operators only.
        #[ink(message)]
        pub fn verify_batch_merkle_root(
            &mut self,
            source_chain: ChainId,
            window_id: u64,
            merkle_root: Hash,
        ) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin && !self.bridge_operators.contains(&caller) {
                return Err(Error::Unauthorized);
            }

            let batch_key = (source_chain, window_id);
            let stored_root = self
                .batch_merkle_roots
                .get(batch_key)
                .ok_or(Error::InvalidRequest)?;

            if stored_root != merkle_root {
                return Err(Error::InvalidRequest);
            }

            // Mark all transactions in the batch as verified
            let transactions = self
                .batch_transactions
                .get(batch_key)
                .ok_or(Error::InvalidRequest)?;

            for tx_hash in transactions {
                self.verified_transactions.insert(tx_hash, &true);
            }

            self.env().emit_event(BatchMerkleRootVerified {
                source_chain,
                window_id,
                merkle_root,
                verified_by: caller,
                timestamp: self.env().block_timestamp(),
            });

            Ok(())
        }

        /// Get batch window information.
        #[ink(message)]
        pub fn get_batch_window_info(
            &self,
            source_chain: ChainId,
            window_id: u64,
        ) -> Option<(Hash, Vec<Hash>)> {
            let batch_key = (source_chain, window_id);
            let merkle_root = self.batch_merkle_roots.get(batch_key)?;
            let transactions = self.batch_transactions.get(batch_key)?;
            Some((merkle_root, transactions))
        }

        /// Get the batch window for a transaction.
        #[ink(message)]
        pub fn get_transaction_batch(&self, transaction_hash: Hash) -> Option<(ChainId, u64)> {
            self.transaction_to_batch.get(transaction_hash)
        }

        // ── Cross-chain transaction status tracking (TASK 1) ───────────────

        /// Update the per-chain status of an in-flight cross-chain transaction.
        ///
        /// Authorized callers (admin or any registered bridge operator) can
        /// post status reports for either the source or destination chain as
        /// the transaction progresses. The bridge contract itself records
        /// updates for the source chain on initiate/execute/rollback; this
        /// message is primarily intended for relayers reporting on the
        /// destination chain.
        ///
        /// `chain_id` must match either the source or destination chain of
        /// the request. The latest snapshot replaces the previous one for
        /// that leg, and a copy is appended to `history` for audit.
        #[ink(message)]
        pub fn update_chain_tx_status(
            &mut self,
            request_id: u64,
            chain_id: ChainId,
            status: ChainTxStatus,
            tx_hash: Option<Hash>,
            block_number: u64,
            confirmations: u32,
            error_message: Option<String>,
        ) -> Result<(), Error> {
            let caller = self.env().caller();
            if caller != self.admin && !self.bridge_operators.contains(&caller) {
                return Err(Error::Unauthorized);
            }

            let mut tracker = self
                .cross_chain_tx_status
                .get(request_id)
                .ok_or(Error::TransactionNotFound)?;

            if chain_id != tracker.source_chain && chain_id != tracker.destination_chain {
                return Err(Error::InvalidChain);
            }

            // Reject obviously invalid transitions (e.g. moving a Confirmed
            // leg back to NotStarted/Submitted). Failed → * is allowed only
            // via the recovery flow, not via status reports.
            let current = if chain_id == tracker.source_chain {
                tracker.source_status.status
            } else {
                tracker.destination_status.status
            };
            if !is_valid_chain_status_transition(current, status) {
                return Err(Error::InvalidStatusTransition);
            }

            let timestamp = self.env().block_timestamp();
            let update = ChainStatusUpdate {
                chain_id,
                status,
                tx_hash,
                block_number,
                timestamp,
                confirmations,
                error_message,
            };

            if chain_id == tracker.source_chain {
                tracker.source_status = update.clone();
            } else {
                tracker.destination_status = update.clone();
            }
            tracker.history.push(update.clone());
            tracker.last_updated = timestamp;
            tracker.overall_status = compute_overall_status(
                tracker.source_status.status,
                tracker.destination_status.status,
            );

            // Index by tx_hash so callers can look up status from any chain.
            if let Some(hash) = tx_hash {
                self.tx_hash_index.insert(hash, &request_id);
            }

            self.cross_chain_tx_status.insert(request_id, &tracker);

            self.env().emit_event(CrossChainTxStatusUpdated {
                request_id,
                chain_id,
                status,
                overall_status: to_public_bridge_status(tracker.overall_status.clone()),
                tx_hash,
                confirmations,
                timestamp,
            });

            Ok(())
        }

        /// Convenience message for relayers to mark the destination leg as
        /// `Confirmed` once the foreign-chain transaction has reached the
        /// configured confirmation depth.
        #[ink(message)]
        pub fn confirm_destination_delivery(
            &mut self,
            request_id: u64,
            destination_tx_hash: Hash,
            block_number: u64,
            confirmations: u32,
        ) -> Result<(), Error> {
            let tracker = self
                .cross_chain_tx_status
                .get(request_id)
                .ok_or(Error::TransactionNotFound)?;
            let destination_chain = tracker.destination_chain;
            self.update_chain_tx_status(
                request_id,
                destination_chain,
                ChainTxStatus::Confirmed,
                Some(destination_tx_hash),
                block_number,
                confirmations,
                None,
            )
        }

        /// Returns the full cross-chain transaction status, including the
        /// latest snapshot on each chain plus the chronological update log.
        #[ink(message)]
        pub fn get_cross_chain_tx_status(&self, request_id: u64) -> Option<CrossChainTxStatus> {
            self.cross_chain_tx_status.get(request_id)
        }

        /// Returns the latest status snapshot for a specific chain leg of a
        /// given request. `None` if the request is unknown or the supplied
        /// `chain_id` is neither the source nor destination of the request.
        #[ink(message)]
        pub fn get_chain_status(
            &self,
            request_id: u64,
            chain_id: ChainId,
        ) -> Option<ChainStatusUpdate> {
            let tracker = self.cross_chain_tx_status.get(request_id)?;
            if chain_id == tracker.source_chain {
                Some(tracker.source_status)
            } else if chain_id == tracker.destination_chain {
                Some(tracker.destination_status)
            } else {
                None
            }
        }

        /// Look up a cross-chain transaction status by any chain-native
        /// transaction hash that has been reported to the bridge.
        #[ink(message)]
        pub fn get_tx_status_by_hash(&self, tx_hash: Hash) -> Option<CrossChainTxStatus> {
            let request_id = self.tx_hash_index.get(tx_hash)?;
            self.cross_chain_tx_status.get(request_id)
        }

        /// Returns the full chronological per-chain update history for a
        /// request. Useful for off-chain audit and dashboards.
        #[ink(message)]
        pub fn get_tx_status_history(&self, request_id: u64) -> Vec<ChainStatusUpdate> {
            self.cross_chain_tx_status
                .get(request_id)
                .map(|t| t.history)
                .unwrap_or_default()
        }

        // ── Bridge Analytics Dashboard ───────────────────────────────────

        /// Returns aggregate bridge analytics: (total_requests, total_transactions,
        /// active_validators, total_cross_chain_trades, pending_count, completed_count,
        /// failed_count).
        #[ink(message)]
        pub fn get_bridge_analytics(&self) -> BridgeAnalytics {
            let validator_count = self.validators.len() as u32;
            let operator_count = self.bridge_operators.len() as u32;
            let active_chains = self.config.supported_chains.len() as u32;

            // Count requests by status by scanning storage.
            // For efficiency, we derive what we can from counters and config.
            BridgeAnalytics {
                total_requests: self.request_counter,
                total_transactions: self.transaction_counter,
                total_cross_chain_trades: self.cross_chain_trade_counter,
                active_validators: validator_count,
                active_operators: operator_count,
                supported_chains: active_chains,
                guardian_count: self.guardians.len() as u32,
            }
        }

        /// Returns per-chain volume statistics.
        #[ink(message)]
        pub fn get_chain_volume_stats(&self, chain_id: ChainId) -> Option<ChainVolumeStats> {
            self.chain_info.get(chain_id).map(|info| {
                let daily_volume = self.chain_daily_volume.get(chain_id).unwrap_or(0);
                let hourly_volume = self.chain_hourly_volume.get(chain_id).unwrap_or(0);
                ChainVolumeStats {
                    chain_id,
                    chain_name: info.chain_name.clone(),
                    is_active: info.is_active,
                    daily_volume,
                    hourly_volume,
                    daily_limit: info.chain_daily_limit,
                }
            })
        }

        /// Returns the current daily volume for a chain (admin-only, #764).
        ///
        /// Returns 0 if no volume has been tracked for this chain yet.
        #[ink(message)]
        pub fn get_daily_volume(&self, chain_id: ChainId) -> Result<u128, Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            let current_day = self.rate_limit.window_id(self.env().block_timestamp());
            let last_reset = self.chain_last_reset_day.get(chain_id).unwrap_or(0);
            if last_reset < current_day {
                return Ok(0);
            }
            Ok(self.chain_daily_volume.get(chain_id).unwrap_or(0))
        }

        /// Returns the current daily volume for an account (admin-only, #764).
        ///
        /// Returns 0 if no volume has been tracked for this account yet.
        #[ink(message)]
        pub fn get_account_daily_volume(&self, account: AccountId) -> Result<u128, Error> {
            if self.env().caller() != self.admin {
                return Err(Error::Unauthorized);
            }
            let current_day = self.rate_limit.window_id(self.env().block_timestamp());
            let last_reset = self
                .account_daily_volume_last_reset_day
                .get(account)
                .unwrap_or(0);
            if last_reset < current_day {
                return Ok(0);
            }
            Ok(self.account_daily_volume.get(account).unwrap_or(0))
        }

        /// Returns the current pause state summary for the dashboard.
        #[ink(message)]
        pub fn get_bridge_health_status(&self) -> BridgeHealthStatus {
            BridgeHealthStatus {
                is_paused: self.config.emergency_pause || self.pause_flags.all_operations,
                new_requests_paused: self.pause_flags.new_requests,
                signing_paused: self.pause_flags.signing,
                execution_paused: self.pause_flags.execution,
                cross_chain_trades_paused: self.pause_flags.cross_chain_trades,
                active_validator_count: self.validators.len() as u32,
                active_operator_count: self.bridge_operators.len() as u32,
                guardian_count: self.guardians.len() as u32,
            }
        }

        // Helper functions

        fn is_authorized_for_token(&self, _account: AccountId, _token_id: TokenId) -> bool {
            // This would typically check with the property token contract
            // For now, we'll assume any account can initiate a bridge
            true
        }

        fn get_current_chain_id(&self) -> ChainId {
            // This should return the current chain ID
            // For now, we'll use a default value
            1
        }

        fn bitmap_has_signature(&self, bitmap: &[u8; SIGNATURE_BITMAP_BYTES], bit: u8) -> bool {
            let byte_index = (bit / 8) as usize;
            let bit_mask = 1u8 << (bit % 8);
            bitmap[byte_index] & bit_mask != 0
        }

        fn set_bitmap_signature(&self, bitmap: &mut [u8; SIGNATURE_BITMAP_BYTES], bit: u8) {
            let byte_index = (bit / 8) as usize;
            let bit_mask = 1u8 << (bit % 8);
            bitmap[byte_index] |= bit_mask;
        }

        fn assign_validator_bit_position(&mut self, validator: AccountId) -> Result<u8, Error> {
            if let Some(position) = self.validator_bit_positions.get(validator) {
                return Ok(position);
            }

            // Enforce the proven bitmap-cap bound via `ValidatorBitmapSigner`
            // (fixes validator_bitmap; guards the 256-bit bitmap from index
            // overflow while capping the registry at 100 slots) (#1110).
            let position = crate::validator_bitmap_fix::ValidatorBitmapSigner::default()
                .get_bit_position(self.validator_slots.len() as u32)
                .map_err(|_| Error::InsufficientSignatures)?;

            let position = position as u8;
            self.validator_slots.push(Some(validator));
            self.validator_bit_positions.insert(validator, &position);
            Ok(position)
        }

        fn get_validator_bit_position(&mut self, validator: AccountId) -> Result<u8, Error> {
            if let Some(position) = self.validator_bit_positions.get(validator) {
                return Ok(position);
            }

            if !self.validators.contains(&validator) {
                return Err(Error::Unauthorized);
            }

            self.assign_validator_bit_position(validator)
        }

        fn readonly_validator_bit_position(&self, validator: &AccountId) -> Option<u8> {
            if let Some(position) = self.validator_bit_positions.get(*validator) {
                return Some(position);
            }

            self.validators
                .iter()
                .position(|candidate| candidate == validator)
                .and_then(|position| {
                    (position < MAX_VALIDATOR_BITMAP_SLOTS).then_some(position as u8)
                })
        }

        fn bitmap_for_request(
            &self,
            request: &StoredBridgeRequest,
        ) -> [u8; SIGNATURE_BITMAP_BYTES] {
            match &request.signature_storage {
                SignatureStorage::Bitmap(bitmap) => *bitmap,
                SignatureStorage::Legacy(signers) => {
                    let mut bitmap = [0; SIGNATURE_BITMAP_BYTES];
                    for signer in signers {
                        if let Some(position) = self.readonly_validator_bit_position(signer) {
                            self.set_bitmap_signature(&mut bitmap, position);
                        }
                    }
                    bitmap
                }
            }
        }

        fn signer_list_for_request(&self, request: &StoredBridgeRequest) -> Vec<AccountId> {
            match &request.signature_storage {
                SignatureStorage::Legacy(signers) => signers.clone(),
                SignatureStorage::Bitmap(bitmap) => self
                    .validator_slots
                    .iter()
                    .enumerate()
                    .filter_map(|(index, account)| {
                        account
                            .as_ref()
                            .filter(|_| self.bitmap_has_signature(bitmap, index as u8))
                            .copied()
                    })
                    .collect(),
            }
        }

        /// Total stake backing the signers that have approved `request`.
        ///
        /// #1109: approvals are granted by *staked weight*, so a group of
        /// signers with little/no stake cannot lock a request on its own.
        fn signers_staked_weight(&self, request: &StoredBridgeRequest) -> u128 {
            self.signer_list_for_request(request)
                .iter()
                .fold(0u128, |acc, signer| {
                    acc.saturating_add(self.staking.weight(*signer))
                })
        }

        /// The staked weight required to approve a request:
        /// `STAKED_QUORUM_BPS` (default 60%) of the total amount staked.
        /// Zero when nothing is staked, preserving legacy bare-count
        /// behaviour for unstaked deployments.
        fn staking_weight_quorum(&self) -> u128 {
            self.staking.total() * crate::validator_staking::STAKED_QUORUM_BPS / 10_000
        }

        fn normalize_signature_storage(
            &mut self,
            request: &mut StoredBridgeRequest,
        ) -> Result<(), Error> {
            let SignatureStorage::Legacy(signers) = &request.signature_storage else {
                return Ok(());
            };

            let mut bitmap = [0; SIGNATURE_BITMAP_BYTES];
            for signer in signers {
                let position = self.get_validator_bit_position(*signer)?;
                self.set_bitmap_signature(&mut bitmap, position);
            }
            request.signature_storage = SignatureStorage::Bitmap(bitmap);
            Ok(())
        }

        fn request_has_signature(
            &self,
            request: &StoredBridgeRequest,
            signer: AccountId,
            bit_position: u8,
        ) -> bool {
            match &request.signature_storage {
                SignatureStorage::Bitmap(bitmap) => self.bitmap_has_signature(bitmap, bit_position),
                SignatureStorage::Legacy(signers) => signers.contains(&signer),
            }
        }

        fn add_request_signature(
            &self,
            request: &mut StoredBridgeRequest,
            signer: AccountId,
            bit_position: u8,
        ) -> Result<(), Error> {
            match &mut request.signature_storage {
                SignatureStorage::Bitmap(bitmap) => {
                    if self.bitmap_has_signature(bitmap, bit_position) {
                        return Err(Error::AlreadySigned);
                    }
                    self.set_bitmap_signature(bitmap, bit_position);
                    Ok(())
                }
                SignatureStorage::Legacy(signers) => {
                    if signers.contains(&signer) {
                        return Err(Error::AlreadySigned);
                    }
                    signers.push(signer);
                    Ok(())
                }
            }
        }

        fn generate_transaction_hash(&self, request: &StoredBridgeRequest) -> Hash {
            let data = (
                request.request_id,
                request.token_id,
                request.source_chain,
                request.destination_chain,
                request.sender,
                request.recipient,
                self.env().block_timestamp(),
            );
            propchain_traits::crypto::hash_encoded(&data)
        }

        fn estimate_gas_usage(&self, request: &StoredBridgeRequest) -> u64 {
            // Estimate gas usage based on request complexity
            let base_gas = 100000; // Base gas for bridge operation
            let metadata_gas = request.metadata.legal_description.len() as u64 * 100; // Gas for metadata
            base_gas + metadata_gas
        }

        /// Check FATF travel rule compliance for the given bridge request.
        ///
        /// Returns `Ok(())` when the transfer amount is below the configured threshold or when
        /// travel rule data has already been submitted. Returns `Err(TravelRuleDataRequired)`
        /// when the amount exceeds the threshold and no data has been submitted.
        fn ensure_travel_rule_compliance(
            &self,
            request_id: u64,
            request: &StoredBridgeRequest,
        ) -> Result<(), Error> {
            let threshold = self
                .travel_rule_thresholds
                .get(request.destination_chain)
                .unwrap_or(u128::MAX);

            if request.metadata.valuation <= threshold {
                return Ok(());
            }

            if !self.travel_rule_data.contains(request_id) {
                return Err(Error::TravelRuleDataRequired);
            }

            Ok(())
        }

        fn check_and_update_rate_limits(
            &mut self,
            account: AccountId,
            destination_chain: ChainId,
            amount: u128,
            is_nft: bool,
        ) -> Result<(), Error> {
            let current_window = self.rate_limit.window_id(self.env().block_timestamp());

            if is_nft {
                let last_reset = self.account_last_reset_day.get(account).unwrap_or(0);
                let mut daily_requests = self.account_daily_requests.get(account).unwrap_or(0);

                if last_reset < current_window {
                    daily_requests = 0;
                    self.account_last_reset_day.insert(account, &current_window);
                }

                if !self.rate_limit.requests_allowed(daily_requests) {
                    return Err(Error::RateLimitExceeded);
                }

                self.account_daily_requests
                    .insert(account, &(daily_requests + 1));
            }

            if amount > 0 {
                let chain_info = self
                    .chain_info
                    .get(destination_chain)
                    .ok_or(Error::InvalidChain)?;
                let last_chain_reset = self
                    .chain_last_reset_day
                    .get(destination_chain)
                    .unwrap_or(0);
                let mut chain_volume = self.chain_daily_volume.get(destination_chain).unwrap_or(0);

                if last_chain_reset < current_window {
                    chain_volume = 0;
                    self.chain_last_reset_day
                        .insert(destination_chain, &current_window);
                }

                // Per-route cap: the tighter of the configured global value
                // cap and the destination chain's own daily limit (#1107).
                let route_cap = self
                    .rate_limit
                    .max_value_per_day
                    .min(chain_info.chain_daily_limit);

                if !self
                    .rate_limit
                    .volume_allowed(chain_volume, amount, route_cap)
                {
                    return Err(Error::RateLimitExceeded);
                }

                self.chain_daily_volume
                    .insert(destination_chain, &(chain_volume + amount));

                // Track per-account daily volume (#764)
                let last_account_reset = self
                    .account_daily_volume_last_reset_day
                    .get(account)
                    .unwrap_or(0);
                let mut account_volume = self.account_daily_volume.get(account).unwrap_or(0);

                if last_account_reset < current_window {
                    account_volume = 0;
                    self.account_daily_volume_last_reset_day
                        .insert(account, &current_window);
                }

                self.account_daily_volume
                    .insert(account, &account_volume.saturating_add(amount));
            }

            Ok(())
        }

        // ── Cross-chain status helper methods ──────────────────────────

        /// Initialize the cross-chain transaction tracker for a new request.
        /// The source leg is recorded as `Submitted` (the on-chain initiation
        /// is itself the source-chain submission); the destination leg is
        /// `NotStarted` until a relayer reports activity on that chain.
        fn init_cross_chain_status(
            &mut self,
            request_id: u64,
            token_id: TokenId,
            source_chain: ChainId,
            destination_chain: ChainId,
        ) {
            let timestamp = self.env().block_timestamp();
            let block_number = u64::from(self.env().block_number());

            let source = ChainStatusUpdate {
                chain_id: source_chain,
                status: ChainTxStatus::Submitted,
                tx_hash: None,
                block_number,
                timestamp,
                confirmations: 0,
                error_message: None,
            };
            let destination = ChainStatusUpdate {
                chain_id: destination_chain,
                status: ChainTxStatus::NotStarted,
                tx_hash: None,
                block_number: 0,
                timestamp,
                confirmations: 0,
                error_message: None,
            };

            let mut history = Vec::new();
            history.push(source.clone());

            let tracker = CrossChainTxStatus {
                request_id,
                token_id,
                source_chain,
                destination_chain,
                source_status: source.clone(),
                destination_status: destination,
                overall_status: propchain_traits::bridge::BridgeOperationStatus::Pending,
                history,
                last_updated: timestamp,
            };
            self.cross_chain_tx_status.insert(request_id, &tracker);

            self.env().emit_event(CrossChainTxStatusUpdated {
                request_id,
                chain_id: source_chain,
                status: ChainTxStatus::Submitted,
                overall_status: BridgeOperationStatus::Pending,
                tx_hash: None,
                confirmations: 0,
                timestamp,
            });
        }

        /// Advance the tracker on successful `execute_bridge`: source leg is
        /// `Confirmed` (with the generated tx_hash), destination leg moves
        /// to `Submitted` awaiting relayer confirmation.
        fn advance_cross_chain_status_on_execute(
            &mut self,
            request_id: u64,
            source_chain: ChainId,
            destination_chain: ChainId,
            tx_hash: Hash,
        ) {
            let mut tracker = match self.cross_chain_tx_status.get(request_id) {
                Some(t) => t,
                // Defensive: should always exist (init on initiate), but if
                // a record is somehow missing we silently no-op rather than
                // panic the execute flow.
                None => return,
            };
            let timestamp = self.env().block_timestamp();
            let block_number = u64::from(self.env().block_number());

            let source_update = ChainStatusUpdate {
                chain_id: source_chain,
                status: ChainTxStatus::Confirmed,
                tx_hash: Some(tx_hash),
                block_number,
                timestamp,
                confirmations: 1,
                error_message: None,
            };
            let destination_update = ChainStatusUpdate {
                chain_id: destination_chain,
                status: ChainTxStatus::Submitted,
                tx_hash: None,
                block_number: 0,
                timestamp,
                confirmations: 0,
                error_message: None,
            };

            tracker.source_status = source_update.clone();
            tracker.destination_status = destination_update.clone();
            tracker.history.push(source_update);
            tracker.history.push(destination_update);
            tracker.last_updated = timestamp;
            tracker.overall_status = propchain_traits::bridge::BridgeOperationStatus::InTransit;

            // Record the source-chain tx hash in the reverse index.
            self.tx_hash_index.insert(tx_hash, &request_id);

            self.cross_chain_tx_status.insert(request_id, &tracker);

            self.env().emit_event(CrossChainTxStatusUpdated {
                request_id,
                chain_id: source_chain,
                status: ChainTxStatus::Confirmed,
                overall_status: BridgeOperationStatus::InTransit,
                tx_hash: Some(tx_hash),
                confirmations: 1,
                timestamp,
            });
        }

        /// Mark both legs as failed on rollback so dashboards observe a
        /// terminal state instead of a stale in-flight status.
        fn fail_cross_chain_status(
            &mut self,
            request_id: u64,
            source_chain: ChainId,
            destination_chain: ChainId,
        ) {
            let mut tracker = match self.cross_chain_tx_status.get(request_id) {
                Some(t) => t,
                None => return,
            };
            let timestamp = self.env().block_timestamp();
            let block_number = u64::from(self.env().block_number());

            // Only mark a leg as Failed if it isn't already in a terminal
            // success state (Confirmed). This preserves accurate per-chain
            // history when only one side failed.
            if tracker.source_status.status != ChainTxStatus::Confirmed {
                let upd = ChainStatusUpdate {
                    chain_id: source_chain,
                    status: ChainTxStatus::Failed,
                    tx_hash: tracker.source_status.tx_hash,
                    block_number,
                    timestamp,
                    confirmations: tracker.source_status.confirmations,
                    error_message: Some(String::from("Bridge rollback")),
                };
                tracker.source_status = upd.clone();
                tracker.history.push(upd);
            }
            if tracker.destination_status.status != ChainTxStatus::Confirmed {
                let upd = ChainStatusUpdate {
                    chain_id: destination_chain,
                    status: ChainTxStatus::Failed,
                    tx_hash: tracker.destination_status.tx_hash,
                    block_number,
                    timestamp,
                    confirmations: tracker.destination_status.confirmations,
                    error_message: Some(String::from("Bridge rollback")),
                };
                tracker.destination_status = upd.clone();
                tracker.history.push(upd);
            }
            tracker.last_updated = timestamp;
            tracker.overall_status = propchain_traits::bridge::BridgeOperationStatus::Failed;
            self.cross_chain_tx_status.insert(request_id, &tracker);

            self.env().emit_event(CrossChainTxStatusUpdated {
                request_id,
                chain_id: source_chain,
                status: ChainTxStatus::Failed,
                overall_status: BridgeOperationStatus::Failed,
                tx_hash: None,
                confirmations: 0,
                timestamp,
            });
        }

        // ── Emergency pause helper methods (TASK 2) ──────────────────────

        /// Returns whether a given operation class is currently blocked
        /// (either by its own flag, the master flag, or the legacy
        /// `BridgeConfig::emergency_pause` boolean kept for back-compat).
        fn is_op_paused(&self, op: BridgeOperation) -> bool {
            if self.config.emergency_pause || self.pause_flags.all_operations {
                return true;
            }
            match op {
                BridgeOperation::NewRequest => self.pause_flags.new_requests,
                BridgeOperation::Signing => self.pause_flags.signing,
                BridgeOperation::Execution => self.pause_flags.execution,
                BridgeOperation::CrossChainTrade => self.pause_flags.cross_chain_trades,
            }
        }

        /// Returns `Err(OperationPaused)` if the given op is currently paused.
        fn ensure_not_paused(&self, op: BridgeOperation) -> Result<(), Error> {
            if self.is_op_paused(op) {
                Err(Error::OperationPaused)
            } else {
                Ok(())
            }
        }

        /// Apply a pause: OR-merge `flags` onto current state, mirror to the
        /// legacy `config.emergency_pause` master switch, append a bounded
        /// audit entry, and emit [`EmergencyPauseTriggered`].
        fn apply_pause(
            &mut self,
            triggered_by: AccountId,
            flags: PauseFlags,
            reason: PauseReason,
            detail: Option<String>,
        ) {
            self.pause_flags.all_operations |= flags.all_operations;
            self.pause_flags.new_requests |= flags.new_requests;
            self.pause_flags.signing |= flags.signing;
            self.pause_flags.execution |= flags.execution;
            self.pause_flags.cross_chain_trades |= flags.cross_chain_trades;

            // Mirror master flag onto the legacy boolean so existing callers
            // (and existing checks elsewhere in the contract) see the pause.
            if self.pause_flags.all_operations {
                self.config.emergency_pause = true;
            }

            let block_number = u64::from(self.env().block_number());
            let timestamp = self.env().block_timestamp();
            let entry = PauseAuditEntry {
                triggered_by,
                paused: true,
                flags_after: self.pause_flags,
                reason: reason.clone(),
                detail: detail.clone(),
                block_number,
                timestamp,
            };
            self.push_audit_entry(entry);

            self.env().emit_event(EmergencyPauseTriggered {
                triggered_by,
                reason,
                flags: self.pause_flags,
                detail,
                block_number: self.env().block_number(),
                timestamp,
            });
        }

        /// Apply an unpause: clear the bits set in `flags` from current
        /// state, sync the legacy master boolean, audit and emit.
        fn apply_unpause(&mut self, triggered_by: AccountId, flags: PauseFlags) {
            if flags.all_operations {
                self.pause_flags.all_operations = false;
            }
            if flags.new_requests {
                self.pause_flags.new_requests = false;
            }
            if flags.signing {
                self.pause_flags.signing = false;
            }
            if flags.execution {
                self.pause_flags.execution = false;
            }
            if flags.cross_chain_trades {
                self.pause_flags.cross_chain_trades = false;
            }
            // Sync legacy master boolean.
            self.config.emergency_pause = self.pause_flags.all_operations;

            let block_number = u64::from(self.env().block_number());
            let timestamp = self.env().block_timestamp();
            let entry = PauseAuditEntry {
                triggered_by,
                paused: false,
                flags_after: self.pause_flags,
                reason: PauseReason::ManualAdmin,
                detail: None,
                block_number,
                timestamp,
            };
            self.push_audit_entry(entry);

            self.env().emit_event(EmergencyUnpaused {
                triggered_by,
                flags: self.pause_flags,
                block_number: self.env().block_number(),
                timestamp,
            });
        }

        /// Append `entry` to the bounded audit log, dropping the oldest
        /// entry if [`PAUSE_AUDIT_LOG_LIMIT`] would be exceeded.
        ///
        /// The cap is enforced by [`audit_log_bounded::BoundedAuditLog`]
        /// (fixes audit_log_bounded) (#1110).
        fn push_audit_entry(&mut self, entry: PauseAuditEntry) {
            crate::audit_log_bounded::BoundedAuditLog::new(PAUSE_AUDIT_LOG_LIMIT)
                .push_record(&mut self.pause_audit_log, entry);
        }

        // ── Suspicious activity detection (TASK 2) ───────────────────────

        /// Track that `account` just submitted a new bridge request and
        /// auto-pause new-requests if the per-block burst threshold is hit.
        ///
        /// Returns `Err(OperationPaused)` only if the auto-pause kicked in
        /// during this very call, so the offending request itself is also
        /// rejected (defense-in-depth).
        fn track_request_burst(&mut self, account: AccountId) -> Result<(), Error> {
            if !self.suspicious_config.auto_pause_enabled {
                return Ok(());
            }
            let current_block = u64::from(self.env().block_number());
            let last_block = self.account_block_request_block.get(account).unwrap_or(0);
            let mut count = if last_block == current_block {
                self.account_block_request_count.get(account).unwrap_or(0)
            } else {
                0
            };
            count = count.saturating_add(1);
            self.account_block_request_block
                .insert(account, &current_block);
            self.account_block_request_count.insert(account, &count);

            let threshold = self.suspicious_config.max_requests_per_block_per_account;
            if threshold > 0 && count >= threshold {
                let flags = pause_flags_for_reason(&PauseReason::SuspiciousFrequency);
                self.env().emit_event(SuspiciousActivityDetected {
                    reason: PauseReason::SuspiciousFrequency,
                    subject: account,
                    chain_id: None,
                    measured: u128::from(count),
                    threshold: u128::from(threshold),
                    triggered_pause: true,
                    timestamp: self.env().block_timestamp(),
                });
                self.apply_pause(
                    account,
                    flags,
                    PauseReason::SuspiciousFrequency,
                    Some(String::from("Auto: per-block request burst")),
                );
                return Err(Error::OperationPaused);
            }
            Ok(())
        }

        /// Track per-chain rolling 1-hour volume and auto-pause cross-chain
        /// trades if the configured threshold is exceeded.
        fn track_chain_volume(
            &mut self,
            account: AccountId,
            chain_id: ChainId,
            amount: u128,
        ) -> Result<(), Error> {
            if !self.suspicious_config.auto_pause_enabled || amount == 0 {
                return Ok(());
            }
            let now = self.env().block_timestamp();
            // 1-hour window in milliseconds (block_timestamp is ms in ink!).
            const HOUR_MS: u64 = 3_600_000;
            let window_start = self.chain_hourly_window_start.get(chain_id).unwrap_or(0);
            let mut volume = if now.saturating_sub(window_start) < HOUR_MS {
                self.chain_hourly_volume.get(chain_id).unwrap_or(0)
            } else {
                self.chain_hourly_window_start.insert(chain_id, &now);
                0
            };
            volume = volume.saturating_add(amount);
            self.chain_hourly_volume.insert(chain_id, &volume);

            let threshold = self.suspicious_config.max_volume_per_hour_per_chain;
            if threshold > 0 && volume >= threshold {
                let flags = pause_flags_for_reason(&PauseReason::SuspiciousVolume);
                self.env().emit_event(SuspiciousActivityDetected {
                    reason: PauseReason::SuspiciousVolume,
                    subject: account,
                    chain_id: Some(chain_id),
                    measured: volume,
                    threshold,
                    triggered_pause: true,
                    timestamp: now,
                });
                self.apply_pause(
                    account,
                    flags,
                    PauseReason::SuspiciousVolume,
                    Some(String::from("Auto: chain hourly volume")),
                );
                return Err(Error::OperationPaused);
            }
            Ok(())
        }

        /// Track failed-signature surge and auto-pause signing if the
        /// configured 1-hour threshold is exceeded. Called from
        /// [`sign_bridge_request`] when `approve == false`.
        fn track_failed_signature(&mut self, signer: AccountId) {
            if !self.suspicious_config.auto_pause_enabled {
                return;
            }
            let now = self.env().block_timestamp();
            const HOUR_MS: u64 = 3_600_000;
            if now.saturating_sub(self.failed_signatures_window_start) >= HOUR_MS {
                self.failed_signatures_window_start = now;
                self.failed_signatures_window_count = 0;
            }
            self.failed_signatures_window_count =
                self.failed_signatures_window_count.saturating_add(1);

            let threshold = self.suspicious_config.max_failed_signatures_per_hour;
            if threshold > 0 && self.failed_signatures_window_count >= threshold {
                let flags = pause_flags_for_reason(&PauseReason::FailedSignatureSurge);
                self.env().emit_event(SuspiciousActivityDetected {
                    reason: PauseReason::FailedSignatureSurge,
                    subject: signer,
                    chain_id: None,
                    measured: u128::from(self.failed_signatures_window_count),
                    threshold: u128::from(threshold),
                    triggered_pause: true,
                    timestamp: now,
                });
                self.apply_pause(
                    signer,
                    flags,
                    PauseReason::FailedSignatureSurge,
                    Some(String::from("Auto: failed-signature surge")),
                );
            }
        }
    }

    fn to_public_bridge_status(
        status: propchain_traits::bridge::BridgeOperationStatus,
    ) -> BridgeOperationStatus {
        match status {
            propchain_traits::bridge::BridgeOperationStatus::None => BridgeOperationStatus::None,
            propchain_traits::bridge::BridgeOperationStatus::Pending => {
                BridgeOperationStatus::Pending
            }
            propchain_traits::bridge::BridgeOperationStatus::Locked => {
                BridgeOperationStatus::Locked
            }
            propchain_traits::bridge::BridgeOperationStatus::InTransit => {
                BridgeOperationStatus::InTransit
            }
            propchain_traits::bridge::BridgeOperationStatus::Completed => {
                BridgeOperationStatus::Completed
            }
            propchain_traits::bridge::BridgeOperationStatus::Failed => {
                BridgeOperationStatus::Failed
            }
            propchain_traits::bridge::BridgeOperationStatus::Recovering => {
                BridgeOperationStatus::Recovering
            }
            propchain_traits::bridge::BridgeOperationStatus::Expired => {
                BridgeOperationStatus::Expired
            }
        }
    }

    /// Free helper: validate per-chain status transitions.
    ///
    /// Allowed transitions (forward progress only):
    ///   NotStarted → {Submitted, Failed}
    ///   Submitted  → {Submitted, Confirming, Confirmed, Failed}
    ///   Confirming → {Confirming, Confirmed, Failed}
    ///   Confirmed  → {Confirmed}            (terminal-success; only confirmation count may change)
    ///   Failed     → {Failed}               (terminal-failure)
    fn is_valid_chain_status_transition(from: ChainTxStatus, to: ChainTxStatus) -> bool {
        use ChainTxStatus::*;
        match (from, to) {
            (NotStarted, Submitted)
            | (NotStarted, Failed)
            | (Submitted, Submitted)
            | (Submitted, Confirming)
            | (Submitted, Confirmed)
            | (Submitted, Failed)
            | (Confirming, Confirming)
            | (Confirming, Confirmed)
            | (Confirming, Failed)
            | (Confirmed, Confirmed)
            | (Failed, Failed) => true,
            _ => false,
        }
    }

    /// Free helper: derive the aggregated `BridgeOperationStatus` from the
    /// individual per-chain statuses.
    fn compute_overall_status(
        source: ChainTxStatus,
        destination: ChainTxStatus,
    ) -> propchain_traits::bridge::BridgeOperationStatus {
        use ChainTxStatus::*;
        match (source, destination) {
            (Failed, _) | (_, Failed) => propchain_traits::bridge::BridgeOperationStatus::Failed,
            (Confirmed, Confirmed) => propchain_traits::bridge::BridgeOperationStatus::Completed,
            (Confirmed, _) => propchain_traits::bridge::BridgeOperationStatus::InTransit,
            (Submitted, NotStarted) | (Confirming, NotStarted) => {
                propchain_traits::bridge::BridgeOperationStatus::Pending
            }
            _ => propchain_traits::bridge::BridgeOperationStatus::InTransit,
        }
    }

    /// Map a [`PauseReason`] to the minimal set of pause flags that should
    /// be activated when that reason fires (e.g. a request-burst triggers
    /// `new_requests`, a failed-signature surge triggers `signing`).
    fn pause_flags_for_reason(reason: &PauseReason) -> PauseFlags {
        let mut flags = PauseFlags::none();
        match reason {
            PauseReason::SuspiciousFrequency => flags.new_requests = true,
            PauseReason::SuspiciousVolume => flags.cross_chain_trades = true,
            PauseReason::FailedSignatureSurge => flags.signing = true,
            PauseReason::ManualAdmin | PauseReason::GuardianTrigger | PauseReason::Custom => {
                flags.all_operations = true
            }
        }
        flags
    }

    #[cfg(test)]
    include!("tests.rs");

    #[cfg(test)]
    include!("coverage_tests.rs");
}

pub mod audit_log_bounded;
pub mod rate_limit_config;
pub mod validator_bitmap_fix;
pub mod validator_staking;
pub mod bridge_history_pagination;
