// بِسْمِ اللَّهِ الرَّحْمَنِ الرَّحِيم

// This file is part of Setheum.

// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use parity_scale_codec::{Decode, DecodeWithMemTracking, Encode};
use scale_info::TypeInfo;
#[cfg(feature = "std")]
use serde::{Deserialize, Serialize};
pub use sp_consensus_aura::sr25519::AuthorityId as AuraId;
use sp_core::crypto::KeyTypeId;
pub use sp_runtime::{
    generic,
    traits::ConstU32,
    BoundedVec, ConsensusEngineId, OpaqueExtrinsic as UncheckedExtrinsic, Perbill,
    traits::OpaqueKeys,
};
use sp_runtime::Perquintill;
pub use sp_staking::{EraIndex, SessionIndex};
use sp_std::vec::Vec;

use crate::{AccountId, Balance, SessionCount, Version};

pub const KEY_TYPE: KeyTypeId = KeyTypeId(*b"seth");

// Same as GRANDPA_ENGINE_ID because as of right now substrate sends only
// grandpa justifications over the network.
// TODO: change this once https://github.com/paritytech/substrate/issues/8172 will be resolved.
pub const SETBFT_ENGINE_ID: ConsensusEngineId = *b"FRNK";

mod app {
    use sp_application_crypto::{app_crypto, ed25519};
    app_crypto!(ed25519, super::KEY_TYPE);
}

sp_application_crypto::with_pair! {
    pub type AuthorityPair = app::Pair;
}

/// Authority Signature
pub type AuthoritySignature = app::Signature;

/// Authority ID
pub type AuthorityId = app::Public;

/// Key type id of the Aura session key.
pub const AURA_KEY_TYPE: KeyTypeId = KeyTypeId(*b"aura");
/// Key type id of the im-online session key.
pub const IM_ONLINE_KEY_TYPE: KeyTypeId = KeyTypeId(*b"imon");
/// Key type id of the authority-discovery session key.
pub const AUTHORITY_DISCOVERY_KEY_TYPE: KeyTypeId = KeyTypeId(*b"audi");

/// The session keys of a Setheum node.
///
/// This mirrors the layout (and therefore the SCALE encoding) of the runtime's `SessionKeys`,
/// so that `Session::QueuedKeys` can be decoded outside of the runtime (e.g. by the finality
/// integration). All session keys are fixed-size 32-byte public keys.
#[derive(Clone, Encode, Decode, DecodeWithMemTracking, PartialEq, Eq, TypeInfo)]
pub struct SetBFTNodeSessionKeys {
    pub aura: [u8; 32],
    pub setbft: [u8; 32],
    pub im_online: [u8; 32],
    pub authority_discovery: [u8; 32],
}

impl OpaqueKeys for SetBFTNodeSessionKeys {
    type KeyTypeIdProviders = ();

    fn key_ids() -> &'static [KeyTypeId] {
        &[
            AURA_KEY_TYPE,
            KEY_TYPE,
            IM_ONLINE_KEY_TYPE,
            AUTHORITY_DISCOVERY_KEY_TYPE,
        ]
    }

    fn get_raw(&self, i: KeyTypeId) -> &[u8] {
        match i {
            AURA_KEY_TYPE => &self.aura,
            KEY_TYPE => &self.setbft,
            IM_ONLINE_KEY_TYPE => &self.im_online,
            AUTHORITY_DISCOVERY_KEY_TYPE => &self.authority_discovery,
            _ => panic!("unknown session key type id"),
        }
    }
}

// Default number of heap pages that gives limit of 256MB for a runtime instance since each page is 64KB
pub const HEAP_PAGES: u64 = 4096;

pub const MILLISECS_PER_BLOCK: u64 = 1000;

/// Default folder (under the base path) used to store SetBFT backups.
pub const DEFAULT_BACKUP_FOLDER: &str = "sbft_backup";
// We agreed to 5MB as the block size limit.
pub const MAX_BLOCK_SIZE: u32 = 5 * 1024 * 1024;

// Quick sessions for testing purposes
#[cfg(feature = "short_session")]
pub const DEFAULT_SESSION_PERIOD: u32 = 30;
#[cfg(feature = "short_session")]
pub const DEFAULT_SESSIONS_PER_ERA: SessionIndex = 3;

// Default values outside testing
#[cfg(not(feature = "short_session"))]
pub const DEFAULT_SESSION_PERIOD: u32 = 900;
#[cfg(not(feature = "short_session"))]
pub const DEFAULT_SESSIONS_PER_ERA: SessionIndex = 96;



/// Address Encoding (SS58Prefix - 42 is the basic substrate standard)
/// TODO: change this to 258 - 258 is Setheum's Prefix
pub const ADDRESSES_ENCODING: u8 = 42;
pub const DEFAULT_UNIT_CREATION_DELAY: u64 = 300;

pub const DEFAULT_COMMITTEE_SIZE: u32 = 4;

pub const DEFAULT_BAN_MINIMAL_EXPECTED_PERFORMANCE: Perbill = Perbill::from_percent(0);
pub const DEFAULT_BAN_SESSION_COUNT_THRESHOLD: SessionCount = 3;
pub const DEFAULT_BAN_REASON_LENGTH: u32 = 300;
pub const DEFAULT_MAX_WINNERS: u32 = u32::MAX;

pub const DEFAULT_CLEAN_SESSION_COUNTER_DELAY: SessionCount = 960;
pub const DEFAULT_BAN_PERIOD: EraIndex = 10;

/// Version returned when no version has been set.
pub const DEFAULT_FINALITY_VERSION: Version = 0;
/// Current version of setbft.
pub const CURRENT_FINALITY_VERSION: u16 = LEGACY_FINALITY_VERSION + 1;
/// Current version of setbft.
pub const LEGACY_FINALITY_VERSION: u16 = 2;
pub const LENIENT_THRESHOLD: Perquintill = Perquintill::from_percent(90);

pub const DEFAULT_MAX_NON_FINALIZED_BLOCKS: u32 = 20;

/// The number of SBFT batches between score submissions.
pub const SCORE_SUBMISSION_PERIOD: u32 = 10;

/// Hold set of validators that produce blocks and set of validators that participate in finality
/// during session.
#[derive(Decode, Encode, TypeInfo, Debug, Clone, PartialEq, Eq)]
pub struct SessionCommittee<T> {
    pub finality_committee: Vec<T>,
    pub block_producers: Vec<T>,
}

/// Openness of the process of the elections
#[derive(Decode, Encode, TypeInfo, Debug, Clone, PartialEq, Eq, parity_scale_codec::MaxEncodedLen, parity_scale_codec::DecodeWithMemTracking)]
pub enum ElectionOpenness {
    Permissioned,
    Permissionless,
}

/// Represent desirable size of a committee in a session
#[derive(Decode, Encode, TypeInfo, Debug, Clone, Copy, PartialEq, Eq, parity_scale_codec::MaxEncodedLen, parity_scale_codec::DecodeWithMemTracking)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub struct CommitteeSeats {
/// Size of reserved validators in a session
    pub reserved_seats: u32,
/// Size of non reserved validators in a session
    pub non_reserved_seats: u32,
/// Size of non reserved validators participating in the finality in a session.
/// A subset of the non reserved validators.
    pub non_reserved_finality_seats: u32,
}

impl CommitteeSeats {
    pub fn size(&self) -> u32 {
        self.reserved_seats.saturating_add(self.non_reserved_seats)
    }
}

impl Default for CommitteeSeats {
    fn default() -> Self {
        CommitteeSeats {
            reserved_seats: DEFAULT_COMMITTEE_SIZE,
            non_reserved_seats: 0,
            non_reserved_finality_seats: 0,
        }
    }
}

pub trait FinalityCommitteeManager<T> {
/// `committee` is the set elected for finality committee for the next session
    fn on_next_session_finality_committee(committee: Vec<T>);
}

pub trait SbftScoresProvider {
    fn scores_for_session(session_id: SessionIndex) -> Option<Score>;
    fn clear_scores();
    fn clear_nonce();
}

/// Configurable parameters for ban validator mechanism
#[derive(Decode, Encode, TypeInfo, Debug, Clone, PartialEq, Eq, DecodeWithMemTracking)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub struct FinalityBanConfig {
    /// Number representing how many rounds a parent of a head of an sbft round is allowed to be behind the head.
    pub minimal_expected_performance: u16,
    /// How many bad sessions force validator to be removed from the committee
    pub underperformed_session_count_threshold: SessionCount,
    /// how many eras a validator is banned for
    pub ban_period: EraIndex,
    /// underperformed session counter is cleared every subsequent `clean_session_counter_delay` sessions
    pub clean_session_counter_delay: SessionCount,
}

pub const DEFAULT_FINALITY_BAN_MINIMAL_EXPECTED_PERFORMANCE: u16 = 11;
// The value of the following param effectively turns off bans and rewords.
pub const DEFAULT_FINALITY_BAN_SESSION_COUNT_THRESHOLD: SessionCount = SessionCount::MAX;

impl Default for FinalityBanConfig {
    fn default() -> Self {
        FinalityBanConfig {
            minimal_expected_performance: DEFAULT_FINALITY_BAN_MINIMAL_EXPECTED_PERFORMANCE,
            underperformed_session_count_threshold: DEFAULT_FINALITY_BAN_SESSION_COUNT_THRESHOLD,
            ban_period: DEFAULT_BAN_PERIOD,
            clean_session_counter_delay: DEFAULT_CLEAN_SESSION_COUNTER_DELAY,
        }
    }
}

/// Configurable parameters for ban validator mechanism related to block production
#[derive(Decode, Encode, TypeInfo, Debug, Clone, PartialEq, Eq, DecodeWithMemTracking)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub struct ProductionBanConfig {
    /// performance ratio threshold in a session
    /// calculated as ratio of number of blocks produced to expected number of blocks for a single validator
    pub minimal_expected_performance: Perbill,
    /// how many bad uptime sessions force validator to be removed from the committee
    pub underperformed_session_count_threshold: SessionCount,
    /// underperformed session counter is cleared every subsequent `clean_session_counter_delay` sessions
    pub clean_session_counter_delay: SessionCount,
    /// how many eras a validator is banned for
    pub ban_period: EraIndex,
}

impl Default for ProductionBanConfig {
    fn default() -> Self {
        ProductionBanConfig {
            minimal_expected_performance: DEFAULT_BAN_MINIMAL_EXPECTED_PERFORMANCE,
            underperformed_session_count_threshold: DEFAULT_BAN_SESSION_COUNT_THRESHOLD,
            clean_session_counter_delay: DEFAULT_CLEAN_SESSION_COUNTER_DELAY,
            ban_period: DEFAULT_BAN_PERIOD,
        }
    }
}

/// Represent any possible reason a validator can be removed from the committee due to
#[derive(PartialEq, Eq, Clone, Encode, Decode, TypeInfo, Debug, DecodeWithMemTracking)]
pub enum BanReason {
    /// Validator has been removed from the committee due to insufficient production in a given number of sessions
    InsufficientProduction(u32),

    /// Validator has been removed from the committee due to insufficient sbft performance in a given number of sessions
    InsufficientFinalization(u32),

    /// Any arbitrary reason
    OtherReason(BoundedVec<u8, ConstU32<DEFAULT_BAN_REASON_LENGTH>>),
}

/// Details of why and for how long a validator is removed from the committee
#[derive(PartialEq, Eq, Clone, Encode, Decode, TypeInfo, Debug, DecodeWithMemTracking)]
pub struct BanInfo {
/// reason for banning a validator
    pub reason: BanReason,
/// index of the first era when a ban starts
    pub start: EraIndex,
}

/// Represent committee, ie set of nodes that produce and finalize blocks in the session
#[derive(Eq, PartialEq, Decode, Encode, TypeInfo)]
pub struct EraValidators<AccountId> {
/// Validators that are chosen to be in committee every single session.
    pub reserved: Vec<AccountId>,
/// Validators that can be banned out from the committee, under the circumstances
    pub non_reserved: Vec<AccountId>,
}

impl<AccountId> Default for EraValidators<AccountId> {
    fn default() -> Self {
        Self {
            reserved: Vec::new(),
            non_reserved: Vec::new(),
        }
    }
}

#[derive(Encode, Decode, TypeInfo, PartialEq, Eq, Debug)]
pub enum ApiError {
    DecodeKey,
}

#[derive(Encode, Decode, TypeInfo, PartialEq, Eq, Debug)]
pub enum SessionValidatorError {
    SessionNotWithinRange {
        lower_limit: SessionIndex,
        upper_limit: SessionIndex,
    },
    Other(Vec<u8>),
}

/// All the data needed to verify block finalization justifications.
#[derive(Clone, Debug, TypeInfo, Encode, Decode, PartialEq, Eq)]
pub struct SessionAuthorityData {
    authorities: Vec<AuthorityId>,
    emergency_finalizer: Option<AuthorityId>,
}

impl SessionAuthorityData {
    pub fn new(authorities: Vec<AuthorityId>, emergency_finalizer: Option<AuthorityId>) -> Self {
        SessionAuthorityData {
            authorities,
            emergency_finalizer,
        }
    }

    pub fn authorities(&self) -> &Vec<AuthorityId> {
        &self.authorities
    }

    pub fn emergency_finalizer(&self) -> &Option<AuthorityId> {
        &self.emergency_finalizer
    }
}

#[derive(Clone, Debug, Decode, DecodeWithMemTracking, Encode, PartialEq, Eq, TypeInfo)]
pub struct VersionChange {
    pub version_incoming: Version,
    pub session: SessionIndex,
}

sp_api::decl_runtime_apis! {
    pub trait SetBFTSessionApi {
        fn next_session_authorities() -> Result<Vec<AuthorityId>, ApiError>;
        fn authorities() -> Vec<AuthorityId>;
        fn next_session_authority_data() -> Result<SessionAuthorityData, ApiError>;
        fn authority_data() -> SessionAuthorityData;
        fn session_period() -> u32;
        fn millisecs_per_block() -> u64;
        fn finality_version() -> Version;
        fn next_session_finality_version() -> Version;
        /// The number of SBFT batches between score submissions.
        fn score_submission_period() -> u32;
/// Predict finality committee and block producers for the given session. `session` must be
/// within the current era (current, in the staking context).
///
/// If the active era `E` starts in the session `a`, and ends in session `b` then from
/// session `a` to session `b-1` this function can answer question who will be in the
/// committee in the era `E`. In the last session of the era `E` (`b`) this can be used to
/// determine all of the sessions in the era `E+1`.
        fn predict_session_committee(
            session: SessionIndex
        ) -> Result<SessionCommittee<AccountId>, SessionValidatorError>;
        fn next_session_aura_authorities() -> Vec<(AccountId, AuraId)>;
/// Returns owner (`AccountId`) corresponding to an AuthorityId (in some contexts referenced
/// also as `setbft_key` - consensus engine's part of session keys) in the current session
/// of SetBFT (finalisation committee).
        fn key_owner(key: AuthorityId) -> Option<AccountId>;
        /// Submits score for a nonce in a session of performance of finality committee members.
        fn submit_sbft_score(score: Score, signature: crypto::SignatureSet<AuthoritySignature>) -> Option<()>;
    }
}

pub trait BanHandler {
    type AccountId;
/// returns whether the account can be banned
    fn can_ban(who: &Self::AccountId) -> bool;
}

pub trait ValidatorProvider {
    type AccountId;
/// returns validators for the current era.
    fn current_era_validators() -> EraValidators<Self::AccountId>;
/// returns committee seats for the current era.
    fn current_era_committee_size() -> CommitteeSeats;
/// returns the elected validators for the given era.
    fn elected_validators(era: sp_staking::EraIndex) -> Vec<Self::AccountId>;
}

#[derive(Decode, DecodeWithMemTracking, Encode, TypeInfo, Clone)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub struct SessionValidators<T> {
    pub committee: Vec<T>,
    pub finality_committee: Vec<T>,
    pub non_committee: Vec<T>,
}

impl<T> Default for SessionValidators<T> {
    fn default() -> Self {
        Self {
            committee: Vec::new(),
            finality_committee: Vec::new(),
            non_committee: Vec::new(),
        }
    }
}

/// Information provider from `pallet_session`. Loose pallet coupling via traits.
pub trait SessionInfoProvider<T> {
    fn current_session() -> SessionIndex;
    fn next_session_block_number(current_block: T) -> Option<T>;
}

pub trait BannedValidators {
    type AccountId;
/// returns currently banned validators
    fn banned() -> Vec<Self::AccountId>;
}

pub trait EraManager {
/// new era has been planned
    fn on_new_era(era: EraIndex);
}

/// Provides the current total issuance.
pub trait TotalIssuanceProvider {
    /// Get the current total issuance.
    fn get() -> Balance;
}

pub mod staking {
    use sp_runtime::Perbill;

    use crate::Balance;
    use crate::TOKEN;

    pub const MIN_VALIDATOR_BOND: u128 = 25_000 * TOKEN;
    pub const MIN_NOMINATOR_BOND: u128 = 100 * TOKEN;
    pub const MAX_NOMINATORS_REWARDED_PER_VALIDATOR: u32 = 1024;
    pub const YEARLY_INFLATION: Balance = 30_000_000 * TOKEN;
    pub const VALIDATOR_REWARD: Perbill = Perbill::from_percent(90);

    pub fn era_payout(miliseconds_per_era: u64) -> (Balance, Balance) {
// Milliseconds per year for the Julian year (365.25 days).
        const MILLISECONDS_PER_YEAR: u64 = 1000 * 3600 * 24 * 36525 / 100;

        let portion = Perbill::from_rational(miliseconds_per_era, MILLISECONDS_PER_YEAR);
        let total_payout = portion * YEARLY_INFLATION;
        let validators_payout = VALIDATOR_REWARD * total_payout;
        let rest = total_payout - validators_payout;

        (validators_payout, rest)
    }

/**
     * Macro for making a default implementation of non-self methods from given class.
     * As an input it expects list of tuples of form
     * `(method_name(arg1: type1, arg2: type2, ...), class_name, return_type)`
     * where
     * `method_name`is a wrapee method,
     * `arg1: type1, arg2: type,...`is a list of arguments and will be passed as is, can be empty
     * `class_name`is a class that has non-self `method-name`,ie symbol `class_name::method_name` exists,
     * `return_type` is type returned from `method_name`
     * Example
     * ```ignore
     * wrap_methods!(
     * (bond(), SubstrateStakingWeights, Weight),
     * (bond_extra(), SubstrateStakingWeights, Weight)
     * );
     * ```
     *
     * @var mixed #[macro_export]
     */
    #[macro_export]
    macro_rules! wrap_methods {
        ($(($wrapped_method:ident( $($arg_name:ident: $argument_type:ty), *), $wrapped_class:ty, $return_type:ty)), *) => {
            $(
                fn $wrapped_method($($arg_name: $argument_type), *) -> $return_type {
                    <$wrapped_class>::$wrapped_method($($arg_name), *)
                }
            )*
        };
    }
}

impl<T> module_traits::NextSessionAuthorityProvider<AuthorityId> for module_traits::SessionNextSessionAuthorityProvider<T>
where
    T: pallet_session::Config,
{
    fn next_authorities() -> Vec<AuthorityId> {
        let next: Option<Vec<AuthorityId>> = pallet_session::Pallet::<T>::queued_keys()
            .iter()
            .map(|(_, key)| key.get(KEY_TYPE))
            .collect();

        next.unwrap_or_else(|| {
            log::error!(target: "module_setbft", "Missing next session keys");
            sp_std::vec![]
        })
    }
}

pub type ScoreNonce = u32;
pub type RawScore = sp_std::vec::Vec<u16>;

#[derive(PartialEq, parity_scale_codec::Decode, DecodeWithMemTracking, parity_scale_codec::Encode, scale_info::TypeInfo, Debug, Clone)]
pub struct Score {
    pub session_id: SessionIndex,
    pub nonce: ScoreNonce,
    pub points: RawScore,
}

pub mod crypto {
    use core::marker::PhantomData;

    use parity_scale_codec::{Decode, DecodeWithMemTracking, Encode};
    use scale_info::TypeInfo;
    use sp_runtime::RuntimeAppPublic;
    use sp_std::vec::Vec;

    use super::AuthoritySignature;

    #[derive(PartialEq, Decode, DecodeWithMemTracking, Encode, TypeInfo, Debug, Clone)]
    pub struct IndexedSignature<S> {
        pub index: u64,
        pub signature: S,
    }

    #[derive(PartialEq, Decode, DecodeWithMemTracking, Encode, TypeInfo, Debug, Clone)]
    pub struct SignatureSet<S>(pub Vec<IndexedSignature<S>>);

    #[cfg_attr(feature = "std", derive(Hash))]
    #[derive(PartialEq, Eq, Clone, Debug, Decode, Encode, TypeInfo)]
    pub struct Signature(pub AuthoritySignature);

    impl From<AuthoritySignature> for Signature {
        fn from(authority_signature: AuthoritySignature) -> Signature {
            Signature(authority_signature)
        }
    }

    impl From<Signature> for AuthoritySignature {
        fn from(signature: Signature) -> AuthoritySignature {
            signature.0
        }
    }

    #[derive(PartialEq, Clone, Debug, Default, Decode, Encode, TypeInfo)]
    pub struct AuthorityVerifier<AID, S> {
        authorities: Vec<AID>,
        _phantom: PhantomData<S>,
    }

    impl<AID: RuntimeAppPublic<Signature = S>, S> AuthorityVerifier<AID, S> {
        pub fn new(authorities: Vec<AID>) -> Self {
            AuthorityVerifier {
                authorities,
                _phantom: PhantomData,
            }
        }

        pub fn verify(&self, msg: &Vec<u8>, sgn: &S, index: u64) -> bool {
            match self.authorities.get(index as usize) {
                Some(authority) => authority.verify(msg, sgn),
                None => false,
            }
        }

        pub fn node_count(&self) -> usize {
            self.authorities.len()
        }

        fn threshold(&self) -> usize {
            2 * self.node_count() / 3 + 1
        }

        pub fn is_complete(
            verifier: &AuthorityVerifier<AID, S>,
            msg: &Vec<u8>,
            partial: &SignatureSet<S>,
        ) -> bool {
            let signature_count = partial.0.len();
            if signature_count < verifier.threshold() {
                return false;
            }
            partial
                .0
                .iter()
                .all(|i_sgn| verifier.verify(msg, &i_sgn.signature, i_sgn.index))
        }
    }
}
