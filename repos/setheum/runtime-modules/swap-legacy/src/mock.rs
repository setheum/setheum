// This file is part of Setheum.

// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// Alternatively, this file is available under the MIT License:
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

#![cfg(test)]

use super::*;
use frame_support::{
	construct_runtime, derive_impl, ord_parameter_types, parameter_types,
	traits::{ConstU32, ConstU64, Nothing},
};
use frame_system::EnsureSignedBy;
use module_support::{swap_legacy::SpecificJointsSwap, CurrencyIdMapping};
use module_traits::{parameter_type_with_key, MultiReservableCurrency};
use primitives::evm::{EvmAddress, H160_POSITION_TOKEN};
use primitives::{Amount, TokenSymbol};
use sp_runtime::{traits::IdentityLookup, BuildStorage, DispatchResult};
use sp_std::cell::RefCell;

pub type BlockNumber = u64;
pub type AccountId = u128;

pub const ALICE: AccountId = 1;
pub const BOB: AccountId = 2;
pub const CAROL: AccountId = 3;
pub const SEUSD: CurrencyId = CurrencyId::Token(TokenSymbol::SEUSD);
pub const SEU: CurrencyId = CurrencyId::Token(TokenSymbol::SEU);
pub const WBTC: CurrencyId = CurrencyId::ForeignAsset(0);
pub const SEE: CurrencyId = CurrencyId::ForeignAsset(1);

parameter_types! {
	pub static SEUSDWBTCPair: TradingPair = TradingPair::from_currency_ids(SEUSD, WBTC).unwrap();
	pub static SEUSEUSDPair: TradingPair = TradingPair::from_currency_ids(SEU, SEUSD).unwrap();
	pub static SEUWBTCPair: TradingPair = TradingPair::from_currency_ids(SEU, WBTC).unwrap();
}

mod swap_legacy {
	pub use super::super::*;
}

#[derive_impl(frame_system::config_preludes::TestDefaultConfig as frame_system::DefaultConfig)]
impl frame_system::Config for Runtime {
	type AccountId = AccountId;
	type Lookup = IdentityLookup<Self::AccountId>;
	type Block = Block;
	type AccountData = pallet_balances::AccountData<Balance>;
}

parameter_type_with_key! {
	pub ExistentialDeposits: |_currency_id: CurrencyId| -> Balance {
		Default::default()
	};
}

impl module_tokens::Config for Runtime {
	type Balance = Balance;
	type Amount = Amount;
	type CurrencyId = CurrencyId;
	type WeightInfo = ();
	type ExistentialDeposits = ExistentialDeposits;
	type CurrencyHooks = ();
	type MaxLocks = ();
	type MaxReserves = ();
	type ReserveIdentifier = [u8; 8];
	type DustRemovalWhitelist = Nothing;
}

pub struct MockErc20InfoMapping;

impl CurrencyIdMapping for MockErc20InfoMapping {
	fn name(currency_id: CurrencyId) -> Option<Vec<u8>> {
		match currency_id {
			CurrencyId::Token(TokenSymbol::SEU) => Some(b"Setheum".to_vec()),
			CurrencyId::Token(TokenSymbol::SEUSD) => Some(b"Setheum USD".to_vec()),
			_ => None,
		}
	}

	fn symbol(currency_id: CurrencyId) -> Option<Vec<u8>> {
		match currency_id {
			CurrencyId::Token(TokenSymbol::SEU) => Some(b"SEU".to_vec()),
			CurrencyId::Token(TokenSymbol::SEUSD) => Some(b"SEUSD".to_vec()),
			_ => None,
		}
	}

	fn decimals(currency_id: CurrencyId) -> Option<u8> {
		match currency_id {
			CurrencyId::Token(TokenSymbol::SEU) => Some(18),
			CurrencyId::Token(TokenSymbol::SEUSD) => Some(18),
			_ => None,
		}
	}

	fn encode_evm_address(currency_id: CurrencyId) -> Option<EvmAddress> {
		EvmAddress::try_from(currency_id).ok()
	}

	fn decode_evm_address(address: EvmAddress) -> Option<CurrencyId> {
		let token = address.as_bytes()[H160_POSITION_TOKEN]
			.try_into()
			.map(CurrencyId::Token)
			.ok()?;
		EvmAddress::try_from(token)
			.map(|addr| if addr == address { Some(token) } else { None })
			.ok()?
	}
}

pub struct MockIncentives;
impl Incentives<AccountId, CurrencyId, Balance> for MockIncentives {
	fn do_deposit_share(who: &AccountId, lp_currency_id: CurrencyId, amount: Balance) -> DispatchResult {
		Tokens::reserve(lp_currency_id, who, amount)
	}

	fn do_withdraw_share(who: &AccountId, lp_currency_id: CurrencyId, amount: Balance) -> DispatchResult {
		let _ = Tokens::unreserve(lp_currency_id, who, amount);
		Ok(())
	}
}

ord_parameter_types! {
	pub const ListingOrigin: AccountId = 3;
}

parameter_types! {
	pub const GetExchangeFee: (u32, u32) = (1, 100);
	pub const SwapPalletId: PalletId = PalletId(*b"set/swap");
}

thread_local! {
	pub static SEUSD_SEU_POOL_RECORD: RefCell<(Balance, Balance)> = RefCell::new((0, 0));
}

pub struct MockOnLiquidityPoolUpdated;
impl Happened<(TradingPair, Balance, Balance)> for MockOnLiquidityPoolUpdated {
	fn happened(info: &(TradingPair, Balance, Balance)) {
		let (trading_pair, new_pool_0, new_pool_1) = info;
		if *trading_pair == SEUSEUSDPair::get() {
			SEUSD_SEU_POOL_RECORD.with(|v| *v.borrow_mut() = (*new_pool_0, *new_pool_1));
		}
	}
}

impl Config for Runtime {
	type RuntimeEvent = RuntimeEvent;
	type Currency = Tokens;
	type GetExchangeFee = GetExchangeFee;
	type TradingPathLimit = ConstU32<3>;
	type PalletId = SwapPalletId;
	type Erc20InfoMapping = MockErc20InfoMapping;
	type WeightInfo = ();
	type Incentives = MockIncentives;
	type ListingOrigin = EnsureSignedBy<ListingOrigin, AccountId>;
	type ExtendedProvisioningBlocks = ConstU64<2000>;
	type OnLiquidityPoolUpdated = MockOnLiquidityPoolUpdated;
}

parameter_types! {
	pub SEUSDJoint: Vec<Vec<CurrencyId>> = vec![vec![SEUSD]];
	pub SEEJoint: Vec<Vec<CurrencyId>> = vec![vec![SEE]];
}

pub type SEUSDJointSwap = SpecificJointsSwap<SwapLegacyModule, SEUSDJoint>;
pub type SEEJointSwap = SpecificJointsSwap<SwapLegacyModule, SEEJoint>;

type Block = frame_system::mocking::MockBlock<Runtime>;

construct_runtime!(
	pub enum Runtime {
		System: frame_system,
		SwapLegacyModule: swap_legacy,
		Tokens: module_tokens,
	}
);

pub struct ExtBuilder {
	balances: Vec<(AccountId, CurrencyId, Balance)>,
	initial_listing_trading_pairs: Vec<(TradingPair, (Balance, Balance), (Balance, Balance), BlockNumber)>,
	initial_enabled_trading_pairs: Vec<TradingPair>,
	initial_added_liquidity_pools: Vec<(AccountId, Vec<(TradingPair, (Balance, Balance))>)>,
}

impl Default for ExtBuilder {
	fn default() -> Self {
		Self {
			balances: vec![
				(ALICE, SEU, 1_000_000_000_000_000_000u128),
				(BOB, SEU, 1_000_000_000_000_000_000u128),
				(ALICE, SEUSD, 1_000_000_000_000_000_000u128),
				(BOB, SEUSD, 1_000_000_000_000_000_000u128),
				(ALICE, WBTC, 1_000_000_000_000_000_000u128),
				(BOB, WBTC, 1_000_000_000_000_000_000u128),
				(ALICE, SEE, 1_000_000_000_000_000_000u128),
				(BOB, SEE, 1_000_000_000_000_000_000u128),
			],
			initial_listing_trading_pairs: vec![],
			initial_enabled_trading_pairs: vec![],
			initial_added_liquidity_pools: vec![],
		}
	}
}

impl ExtBuilder {
	pub fn initialize_enabled_trading_pairs(mut self) -> Self {
		self.initial_enabled_trading_pairs = vec![SEUSEUSDPair::get(), SEUSDWBTCPair::get(), SEUWBTCPair::get()];
		self
	}

	pub fn initialize_added_liquidity_pools(mut self, who: AccountId) -> Self {
		self.initial_added_liquidity_pools = vec![(
			who,
			vec![
				(SEUSEUSDPair::get(), (1_000_000u128, 2_000_000u128)),
				(SEUSDWBTCPair::get(), (1_000_000u128, 2_000_000u128)),
				(SEUWBTCPair::get(), (1_000_000u128, 2_000_000u128)),
			],
		)];
		self
	}

	pub fn build(self) -> sp_io::TestExternalities {
		let mut t = frame_system::GenesisConfig::<Runtime>::default()
			.build_storage()
			.unwrap();

		module_tokens::GenesisConfig::<Runtime> {
			balances: self.balances,
		}
		.assimilate_storage(&mut t)
		.unwrap();

		swap_legacy::GenesisConfig::<Runtime> {
			initial_listing_trading_pairs: self.initial_listing_trading_pairs,
			initial_enabled_trading_pairs: self.initial_enabled_trading_pairs,
			initial_added_liquidity_pools: self.initial_added_liquidity_pools,
		}
		.assimilate_storage(&mut t)
		.unwrap();

		t.into()
	}
}
