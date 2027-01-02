// Ï¿┘ÉÏ│┘Æ┘à┘É Ïº┘ä┘ä┘Ä┘æ┘ç┘É Ïº┘äÏ▒┘Ä┘æÏ¡┘Æ┘à┘Ä┘å┘É Ïº┘äÏ▒┘Ä┘æÏ¡┘É┘è┘à
// This file is part of Setheum.

// Copyright (C) 2019-Present Setheum Developers.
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
use frame_support::{assert_noop, assert_ok};
use mock::{
	SEEJointSwap, SEUSDWBTCPair, SEUSEUSDPair, SEUSDJointSwap, SEUWBTCPair, SwapLegacyModule, ExtBuilder, ListingOrigin, Runtime,
	RuntimeEvent, RuntimeOrigin, System, Tokens, SEE, ALICE, SEUSD, SEUSD_SEU_POOL_RECORD, BOB, WBTC, CAROL, SEU,
};
use module_support::swap_legacy::{Swap, SwapError};
use module_traits::MultiReservableCurrency;
use sp_core::H160;
use sp_runtime::traits::BadOrigin;
use std::str::FromStr;

#[test]
fn list_provisioning_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_noop!(
			SwapLegacyModule::list_provisioning(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			BadOrigin
		);

		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 10,
			})
		);
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::ListProvisioning {
			trading_pair: SEUSEUSDPair::get(),
		}));

		assert_noop!(
			SwapLegacyModule::list_provisioning(
				RuntimeOrigin::signed(ListingOrigin::get()),
				SEUSD,
				SEUSD,
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			Error::<Runtime>::InvalidCurrencyId
		);

		assert_noop!(
			SwapLegacyModule::list_provisioning(
				RuntimeOrigin::signed(ListingOrigin::get()),
				SEUSD,
				SEU,
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			Error::<Runtime>::MustBeDisabled
		);

		assert_noop!(
			SwapLegacyModule::list_provisioning(
				RuntimeOrigin::signed(ListingOrigin::get()),
				CurrencyId::ForeignAsset(0),
				SEUSD,
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			Error::<Runtime>::AssetUnregistered
		);
		assert_noop!(
			SwapLegacyModule::list_provisioning(
				RuntimeOrigin::signed(ListingOrigin::get()),
				SEUSD,
				CurrencyId::ForeignAsset(0),
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			Error::<Runtime>::AssetUnregistered
		);
	});
}

#[test]
fn update_provisioning_parameters_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_noop!(
			SwapLegacyModule::update_provisioning_parameters(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			BadOrigin
		);

		assert_noop!(
			SwapLegacyModule::update_provisioning_parameters(
				RuntimeOrigin::signed(ListingOrigin::get()),
				SEUSD,
				SEU,
				1_000_000_000_000u128,
				1_000_000_000_000u128,
				5_000_000_000_000u128,
				2_000_000_000_000u128,
				10,
			),
			Error::<Runtime>::MustBeProvisioning
		);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 10,
			})
		);

		assert_ok!(SwapLegacyModule::update_provisioning_parameters(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			2_000_000_000_000u128,
			0,
			3_000_000_000_000u128,
			2_000_000_000_000u128,
			50,
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (2_000_000_000_000u128, 0),
				target_provision: (3_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 50,
			})
		);
	});
}

#[test]
fn enable_diabled_trading_pair_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_noop!(
			SwapLegacyModule::enable_trading_pair(RuntimeOrigin::signed(ALICE), SEUSD, SEU),
			BadOrigin
		);

		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		assert_ok!(SwapLegacyModule::enable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Enabled
		);
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::EnableTradingPair {
			trading_pair: SEUSEUSDPair::get(),
		}));

		assert_noop!(
			SwapLegacyModule::enable_trading_pair(RuntimeOrigin::signed(ListingOrigin::get()), SEU, SEUSD),
			Error::<Runtime>::AlreadyEnabled
		);
	});
}

#[test]
fn enable_provisioning_without_provision_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(ALICE),
			SEUSD,
			WBTC,
			1_000_000_000_000u128,
			1_000_000_000_000u128
		));

		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 10,
			})
		);
		assert_ok!(SwapLegacyModule::enable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Enabled
		);
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::EnableTradingPair {
			trading_pair: SEUSEUSDPair::get(),
		}));

		assert_noop!(
			SwapLegacyModule::enable_trading_pair(RuntimeOrigin::signed(ListingOrigin::get()), SEUSD, WBTC),
			Error::<Runtime>::StillProvisioning
		);
	});
}

#[test]
fn end_provisioning_trading_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 10,
			})
		);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(ALICE),
			SEUSD,
			WBTC,
			1_000_000_000_000u128,
			2_000_000_000_000u128
		));

		assert_noop!(
			SwapLegacyModule::end_provisioning(RuntimeOrigin::signed(ListingOrigin::get()), SEUSD, WBTC),
			Error::<Runtime>::UnqualifiedProvision
		);
		System::set_block_number(10);

		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSDWBTCPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (1_000_000_000_000u128, 2_000_000_000_000u128),
				not_before: 10,
			})
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSDWBTCPair::get()),
			Default::default()
		);
		assert_eq!(SwapLegacyModule::liquidity_pool(SEUSDWBTCPair::get()), (0, 0));
		assert_eq!(Tokens::total_issuance(SEUSDWBTCPair::get().dex_share_currency_id()), 0);
		assert_eq!(
			Tokens::free_balance(SEUSDWBTCPair::get().dex_share_currency_id(), &SwapLegacyModule::account_id()),
			0
		);

		assert_ok!(SwapLegacyModule::end_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC
		));
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::ProvisioningToEnabled {
			trading_pair: SEUSDWBTCPair::get(),
			pool_0: 1_000_000_000_000u128,
			pool_1: 2_000_000_000_000u128,
			share_amount: 2_000_000_000_000u128,
		}));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSDWBTCPair::get()),
			TradingPairStatus::<_, _>::Enabled
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSDWBTCPair::get()),
			(ExchangeRate::one(), ExchangeRate::checked_from_rational(1, 2).unwrap())
		);
		assert_eq!(
			SwapLegacyModule::liquidity_pool(SEUSDWBTCPair::get()),
			(1_000_000_000_000u128, 2_000_000_000_000u128)
		);
		assert_eq!(
			Tokens::total_issuance(SEUSDWBTCPair::get().dex_share_currency_id()),
			2_000_000_000_000u128
		);
		assert_eq!(
			Tokens::free_balance(SEUSDWBTCPair::get().dex_share_currency_id(), &SwapLegacyModule::account_id()),
			2_000_000_000_000u128
		);
	});
}

#[test]
fn abort_provisioning_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_noop!(
			SwapLegacyModule::abort_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, SEU),
			Error::<Runtime>::MustBeProvisioning
		);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			1000,
		));
		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			1000,
		));

		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(ALICE),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128
		));
		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(BOB),
			SEUSD,
			WBTC,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
		));

// not expired, nothing happened.
		System::set_block_number(2000);
		assert_ok!(SwapLegacyModule::abort_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, SEU));
		assert_ok!(SwapLegacyModule::abort_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, WBTC));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (1_000_000_000_000u128, 1_000_000_000_000u128),
				not_before: 1000,
			})
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSEUSDPair::get()),
			Default::default()
		);
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSDWBTCPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				not_before: 1000,
			})
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSDWBTCPair::get()),
			Default::default()
		);

// both expired, the provision for SEUSD-SEU could be aborted, the provision for SEUSD-WBTC
// couldn't be aborted because it's already met the target.
		System::set_block_number(3001);
		assert_ok!(SwapLegacyModule::abort_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, SEU));
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::ProvisioningAborted {
			trading_pair: SEUSEUSDPair::get(),
			accumulated_provision_0: 1_000_000_000_000u128,
			accumulated_provision_1: 1_000_000_000_000u128,
		}));

		assert_ok!(SwapLegacyModule::abort_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, WBTC));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSEUSDPair::get()),
			Default::default()
		);
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSDWBTCPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				not_before: 1000,
			})
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSDWBTCPair::get()),
			Default::default()
		);
	});
}

#[test]
fn refund_provision_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000_000u128,
			1_000_000_000_000_000u128,
			5_000_000_000_000_000_000u128,
			4_000_000_000_000_000_000u128,
			1000,
		));
		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC,
			1_000_000_000_000_000u128,
			1_000_000_000_000_000u128,
			100_000_000_000_000_000u128,
			100_000_000_000_000_000u128,
			1000,
		));

		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(ALICE),
			SEUSD,
			SEU,
			1_000_000_000_000_000_000u128,
			1_000_000_000_000_000_000u128
		));
		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(BOB),
			SEUSD,
			SEU,
			0,
			600_000_000_000_000_000u128,
		));
		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(BOB),
			SEUSD,
			WBTC,
			100_000_000_000_000_000u128,
			100_000_000_000_000_000u128,
		));

		assert_noop!(
			SwapLegacyModule::refund_provision(RuntimeOrigin::signed(ALICE), ALICE, SEUSD, SEU),
			Error::<Runtime>::MustBeDisabled
		);

// abort provisioning of SEUSD-SEU
		System::set_block_number(3001);
		assert_ok!(SwapLegacyModule::abort_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, SEU));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSEUSDPair::get()),
			Default::default()
		);

		assert_eq!(
			SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), ALICE),
			(1_000_000_000_000_000_000u128, 1_000_000_000_000_000_000u128)
		);
		assert_eq!(
			SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), BOB),
			(0, 600_000_000_000_000_000u128)
		);
		assert_eq!(
			Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
			1_100_000_000_000_000_000u128
		);
		assert_eq!(
			Tokens::free_balance(SEU, &SwapLegacyModule::account_id()),
			1_600_000_000_000_000_000u128
		);
		assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 0);
		assert_eq!(Tokens::free_balance(SEU, &ALICE), 0);
		assert_eq!(Tokens::free_balance(SEUSD, &BOB), 900_000_000_000_000_000u128);
		assert_eq!(Tokens::free_balance(SEU, &BOB), 400_000_000_000_000_000u128);

		let alice_ref_count_0 = System::consumers(&ALICE);
		let bob_ref_count_0 = System::consumers(&BOB);

		assert_ok!(SwapLegacyModule::refund_provision(
			RuntimeOrigin::signed(ALICE),
			ALICE,
			SEUSD,
			SEU
		));
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::RefundProvision {
			who: ALICE,
			currency_0: SEUSD,
			contribution_0: 1_000_000_000_000_000_000u128,
			currency_1: SEU,
			contribution_1: 1_000_000_000_000_000_000u128,
		}));

		assert_eq!(SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), ALICE), (0, 0));
		assert_eq!(
			Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
			100_000_000_000_000_000u128
		);
		assert_eq!(
			Tokens::free_balance(SEU, &SwapLegacyModule::account_id()),
			600_000_000_000_000_000u128
		);
		assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 1_000_000_000_000_000_000u128);
		assert_eq!(Tokens::free_balance(SEU, &ALICE), 1_000_000_000_000_000_000u128);
		assert_eq!(System::consumers(&ALICE), alice_ref_count_0 - 1);

		assert_ok!(SwapLegacyModule::refund_provision(
			RuntimeOrigin::signed(ALICE),
			BOB,
			SEUSD,
			SEU
		));
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::RefundProvision {
			who: BOB,
			currency_0: SEUSD,
			contribution_0: 0,
			currency_1: SEU,
			contribution_1: 600_000_000_000_000_000u128,
		}));

		assert_eq!(SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), BOB), (0, 0));
		assert_eq!(
			Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
			100_000_000_000_000_000u128
		);
		assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 0);
		assert_eq!(Tokens::free_balance(SEUSD, &BOB), 900_000_000_000_000_000u128);
		assert_eq!(Tokens::free_balance(SEU, &BOB), 1_000_000_000_000_000_000u128);
		assert_eq!(System::consumers(&BOB), bob_ref_count_0 - 1);

// not allow refund if the provisioning has been ended before.
		assert_ok!(SwapLegacyModule::end_provisioning(RuntimeOrigin::signed(ALICE), SEUSD, WBTC));
		assert_ok!(SwapLegacyModule::disable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSDWBTCPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		assert_eq!(
			SwapLegacyModule::provisioning_pool(SEUSDWBTCPair::get(), BOB),
			(100_000_000_000_000_000u128, 100_000_000_000_000_000u128)
		);
		assert_noop!(
			SwapLegacyModule::refund_provision(RuntimeOrigin::signed(BOB), BOB, SEUSD, WBTC),
			Error::<Runtime>::NotAllowedRefund
		);
	});
}

#[test]
fn disable_trading_pair_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_ok!(SwapLegacyModule::enable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Enabled
		);

		assert_noop!(
			SwapLegacyModule::disable_trading_pair(RuntimeOrigin::signed(ALICE), SEUSD, SEU),
			BadOrigin
		);

		assert_ok!(SwapLegacyModule::disable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::DisableTradingPair {
			trading_pair: SEUSEUSDPair::get(),
		}));

		assert_noop!(
			SwapLegacyModule::disable_trading_pair(RuntimeOrigin::signed(ListingOrigin::get()), SEUSD, SEU),
			Error::<Runtime>::MustBeEnabled
		);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			WBTC,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_noop!(
			SwapLegacyModule::disable_trading_pair(RuntimeOrigin::signed(ListingOrigin::get()), SEUSD, WBTC),
			Error::<Runtime>::MustBeEnabled
		);
	});
}

#[test]
fn on_liquidity_pool_updated_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				WBTC,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				false,
			));
			assert_eq!(SEUSD_SEU_POOL_RECORD.with(|v| *v.borrow()), (0, 0));

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				false,
			));
			assert_eq!(
				SEUSD_SEU_POOL_RECORD.with(|v| *v.borrow()),
				(5000000000000, 1000000000000)
			);
		});
}

#[test]
fn add_provision_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_noop!(
			SwapLegacyModule::add_provision(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				5_000_000_000_000u128,
				1_000_000_000_000u128,
			),
			Error::<Runtime>::MustBeProvisioning
		);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			5_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000_000u128,
			1_000_000_000_000_000u128,
			10,
		));

		assert_noop!(
			SwapLegacyModule::add_provision(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				4_999_999_999_999u128,
				999_999_999_999u128,
			),
			Error::<Runtime>::InvalidContributionIncrement
		);

		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (5_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000_000u128, 1_000_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 10,
			})
		);
		assert_eq!(SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), ALICE), (0, 0));
		assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 1_000_000_000_000_000_000u128);
		assert_eq!(Tokens::free_balance(SEU, &ALICE), 1_000_000_000_000_000_000u128);
		assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 0);
		assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 0);
		let alice_ref_count_0 = System::consumers(&ALICE);

		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(ALICE),
			SEUSD,
			SEU,
			5_000_000_000_000u128,
			0,
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (5_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000_000u128, 1_000_000_000_000_000u128),
				accumulated_provision: (5_000_000_000_000u128, 0),
				not_before: 10,
			})
		);
		assert_eq!(
			SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), ALICE),
			(5_000_000_000_000u128, 0)
		);
		assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 999_995_000_000_000_000u128);
		assert_eq!(Tokens::free_balance(SEU, &ALICE), 1_000_000_000_000_000_000u128);
		assert_eq!(
			Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
			5_000_000_000_000u128
		);
		assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 0);
		let alice_ref_count_1 = System::consumers(&ALICE);
		assert_eq!(alice_ref_count_1, alice_ref_count_0 + 1);
		System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::AddProvision {
			who: ALICE,
			currency_0: SEUSD,
			contribution_0: 5_000_000_000_000u128,
			currency_1: SEU,
			contribution_1: 0,
		}));
	});
}

#[test]
fn claim_dex_share_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			5_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000_000u128,
			1_000_000_000_000_000u128,
			0,
		));

		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(ALICE),
			SEUSD,
			SEU,
			1_000_000_000_000_000u128,
			200_000_000_000_000u128,
		));
		assert_ok!(SwapLegacyModule::add_provision(
			RuntimeOrigin::signed(BOB),
			SEUSD,
			SEU,
			4_000_000_000_000_000u128,
			800_000_000_000_000u128,
		));

		assert_noop!(
			SwapLegacyModule::claim_dex_share(RuntimeOrigin::signed(ALICE), ALICE, SEUSD, SEU),
			Error::<Runtime>::StillProvisioning
		);

		assert_ok!(SwapLegacyModule::end_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));

		let lp_currency_id = SEUSEUSDPair::get().dex_share_currency_id();

		assert!(InitialShareExchangeRates::<Runtime>::contains_key(SEUSEUSDPair::get()),);
		assert_eq!(
			SwapLegacyModule::initial_share_exchange_rates(SEUSEUSDPair::get()),
			(ExchangeRate::one(), ExchangeRate::saturating_from_rational(5, 1))
		);
		assert_eq!(
			Tokens::free_balance(lp_currency_id, &SwapLegacyModule::account_id()),
			10_000_000_000_000_000u128
		);
		assert_eq!(
			SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), ALICE),
			(1_000_000_000_000_000u128, 200_000_000_000_000u128)
		);
		assert_eq!(
			SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), BOB),
			(4_000_000_000_000_000u128, 800_000_000_000_000u128)
		);
		assert_eq!(Tokens::free_balance(lp_currency_id, &ALICE), 0);
		assert_eq!(Tokens::free_balance(lp_currency_id, &BOB), 0);

		let alice_ref_count_0 = System::consumers(&ALICE);
		let bob_ref_count_0 = System::consumers(&BOB);

		assert_ok!(SwapLegacyModule::claim_dex_share(
			RuntimeOrigin::signed(ALICE),
			ALICE,
			SEUSD,
			SEU
		));
		assert_eq!(
			Tokens::free_balance(lp_currency_id, &SwapLegacyModule::account_id()),
			8_000_000_000_000_000u128
		);
		assert_eq!(SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), ALICE), (0, 0));
		assert_eq!(Tokens::free_balance(lp_currency_id, &ALICE), 2_000_000_000_000_000u128);
		assert_eq!(System::consumers(&ALICE), alice_ref_count_0 - 1);
		assert!(InitialShareExchangeRates::<Runtime>::contains_key(SEUSEUSDPair::get()),);

		assert_ok!(SwapLegacyModule::disable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));
		assert_ok!(SwapLegacyModule::claim_dex_share(RuntimeOrigin::signed(BOB), BOB, SEUSD, SEU));
		assert_eq!(Tokens::free_balance(lp_currency_id, &SwapLegacyModule::account_id()), 0);
		assert_eq!(SwapLegacyModule::provisioning_pool(SEUSEUSDPair::get(), BOB), (0, 0));
		assert_eq!(Tokens::free_balance(lp_currency_id, &BOB), 8_000_000_000_000_000u128);
		assert_eq!(System::consumers(&BOB), bob_ref_count_0 - 1);
		assert!(!InitialShareExchangeRates::<Runtime>::contains_key(SEUSEUSDPair::get()),);
	});
}

#[test]
fn get_liquidity_work() {
	ExtBuilder::default().build().execute_with(|| {
		LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (1000, 20));
		assert_eq!(SwapLegacyModule::liquidity_pool(SEUSEUSDPair::get()), (1000, 20));
		assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (1000, 20));
		assert_eq!(SwapLegacyModule::get_liquidity(SEU, SEUSD), (20, 1000));
	});
}

#[test]
fn get_target_amount_work() {
	ExtBuilder::default().build().execute_with(|| {
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 0, 1000), 0);
		assert_eq!(SwapLegacyModule::get_target_amount(0, 20000, 1000), 0);
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 20000, 0), 0);
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 1, 1000000), 0);
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 20000, 10000), 9949);
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 20000, 1000), 1801);
	});
}

#[test]
fn get_supply_amount_work() {
	ExtBuilder::default().build().execute_with(|| {
		assert_eq!(SwapLegacyModule::get_supply_amount(10000, 0, 1000), 0);
		assert_eq!(SwapLegacyModule::get_supply_amount(0, 20000, 1000), 0);
		assert_eq!(SwapLegacyModule::get_supply_amount(10000, 20000, 0), 0);
		assert_eq!(SwapLegacyModule::get_supply_amount(10000, 1, 1), 0);
		assert_eq!(SwapLegacyModule::get_supply_amount(10000, 20000, 9949), 9999);
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 20000, 9999), 9949);
		assert_eq!(SwapLegacyModule::get_supply_amount(10000, 20000, 1801), 1000);
		assert_eq!(SwapLegacyModule::get_target_amount(10000, 20000, 1000), 1801);
	});
}

#[test]
fn get_target_amounts_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (50000, 10000));
			LiquidityPool::<Runtime>::insert(SEUSDWBTCPair::get(), (100000, 10));
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU], 10000),
				Error::<Runtime>::InvalidTradingPathLength,
			);
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEUSD, WBTC, SEU], 10000),
				Error::<Runtime>::InvalidTradingPathLength,
			);
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEU], 10000),
				Error::<Runtime>::InvalidTradingPath,
			);
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEUSD, SEU], 10000),
				Error::<Runtime>::InvalidTradingPath,
			);
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEUSD, SEE], 10000),
				Error::<Runtime>::MustBeEnabled,
			);
			assert_eq!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEUSD], 10000),
				Ok(vec![10000, 24874])
			);
			assert_eq!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEUSD, WBTC], 10000),
				Ok(vec![10000, 24874, 1])
			);
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU, SEUSD, WBTC], 100),
				Error::<Runtime>::ZeroTargetAmount,
			);
			assert_noop!(
				SwapLegacyModule::get_target_amounts(&[SEU, WBTC], 100),
				Error::<Runtime>::InsufficientLiquidity,
			);
		});
}

#[test]
fn calculate_amount_for_big_number_work() {
	ExtBuilder::default().build().execute_with(|| {
		LiquidityPool::<Runtime>::insert(
			SEUSEUSDPair::get(),
			(171_000_000_000_000_000_000_000, 56_000_000_000_000_000_000_000),
		);
		assert_eq!(
			SwapLegacyModule::get_supply_amount(
				171_000_000_000_000_000_000_000,
				56_000_000_000_000_000_000_000,
				1_000_000_000_000_000_000_000
			),
			3_140_495_867_768_595_041_323
		);
		assert_eq!(
			SwapLegacyModule::get_target_amount(
				171_000_000_000_000_000_000_000,
				56_000_000_000_000_000_000_000,
				3_140_495_867_768_595_041_323
			),
			1_000_000_000_000_000_000_000
		);
	});
}

#[test]
fn get_supply_amounts_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (50000, 10000));
			LiquidityPool::<Runtime>::insert(SEUSDWBTCPair::get(), (100000, 10));
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU], 10000),
				Error::<Runtime>::InvalidTradingPathLength,
			);
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEUSD, WBTC, SEU], 10000),
				Error::<Runtime>::InvalidTradingPathLength,
			);
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEU], 10000),
				Error::<Runtime>::InvalidTradingPath,
			);
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEUSD, SEU], 10000),
				Error::<Runtime>::InvalidTradingPath,
			);
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEUSD, SEE], 10000),
				Error::<Runtime>::MustBeEnabled,
			);
			assert_eq!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEUSD], 24874),
				Ok(vec![10000, 24874])
			);
			assert_eq!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEUSD], 25000),
				Ok(vec![10102, 25000])
			);
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU, SEUSD, WBTC], 10000),
				Error::<Runtime>::ZeroSupplyAmount,
			);
			assert_noop!(
				SwapLegacyModule::get_supply_amounts(&[SEU, WBTC], 10000),
				Error::<Runtime>::InsufficientLiquidity,
			);
		});
}

#[test]
fn _swap_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (50000, 10000));

			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (50000, 10000));
			assert_noop!(
				SwapLegacyModule::_swap(SEUSD, SEU, 50000, 5001),
				Error::<Runtime>::InvariantCheckFailed
			);
			assert_ok!(SwapLegacyModule::_swap(SEUSD, SEU, 50000, 5000));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (100000, 5000));
			assert_ok!(SwapLegacyModule::_swap(SEU, SEUSD, 100, 800));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (99200, 5100));
		});
}

#[test]
fn _swap_by_path_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (50000, 10000));
			LiquidityPool::<Runtime>::insert(SEUSDWBTCPair::get(), (100000, 10));

			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (50000, 10000));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, WBTC), (100000, 10));
			assert_ok!(SwapLegacyModule::_swap_by_path(&[SEU, SEUSD], &[10000, 25000]));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (25000, 20000));
			assert_ok!(SwapLegacyModule::_swap_by_path(&[SEU, SEUSD, WBTC], &[100000, 20000, 1]));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (5000, 120000));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, WBTC), (120000, 9));
		});
}

#[test]
fn add_liquidity_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			System::set_block_number(1);

			assert_noop!(
				SwapLegacyModule::add_liquidity(
					RuntimeOrigin::signed(ALICE),
					SEE,
					SEUSD,
					100_000_000,
					100_000_000,
					0,
					false
				),
				Error::<Runtime>::MustBeEnabled
			);
			assert_noop!(
				SwapLegacyModule::add_liquidity(RuntimeOrigin::signed(ALICE), SEUSD, SEU, 0, 100_000_000, 0, false),
				Error::<Runtime>::InvalidLiquidityIncrement
			);

			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (0, 0));
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 0);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 0);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				0
			);
			assert_eq!(
				Tokens::reserved_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				0
			);
			assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &ALICE), 1_000_000_000_000_000_000);

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				false,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::AddLiquidity {
				who: ALICE,
				currency_0: SEUSD,
				pool_0: 5_000_000_000_000,
				currency_1: SEU,
				pool_1: 1_000_000_000_000,
				share_increment: 10_000_000_000_000,
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(5_000_000_000_000, 1_000_000_000_000)
			);
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 5_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 1_000_000_000_000);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				10_000_000_000_000
			);
			assert_eq!(
				Tokens::reserved_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				0
			);
			assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 999_995_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &ALICE), 999_999_000_000_000_000);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				0
			);
			assert_eq!(
				Tokens::reserved_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				0
			);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 1_000_000_000_000_000_000);

			assert_noop!(
				SwapLegacyModule::add_liquidity(RuntimeOrigin::signed(BOB), SEUSD, SEU, 4, 1, 0, true,),
				Error::<Runtime>::InvalidLiquidityIncrement,
			);

			assert_noop!(
				SwapLegacyModule::add_liquidity(
					RuntimeOrigin::signed(BOB),
					SEUSD,
					SEU,
					50_000_000_000_000,
					8_000_000_000_000,
					80_000_000_000_001,
					true,
				),
				Error::<Runtime>::UnacceptableShareIncrement
			);

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(BOB),
				SEUSD,
				SEU,
				50_000_000_000_000,
				8_000_000_000_000,
				80_000_000_000_000,
				true,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::AddLiquidity {
				who: BOB,
				currency_0: SEUSD,
				pool_0: 40_000_000_000_000,
				currency_1: SEU,
				pool_1: 8_000_000_000_000,
				share_increment: 80_000_000_000_000,
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(45_000_000_000_000, 9_000_000_000_000)
			);
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 45_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 9_000_000_000_000);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				0
			);
			assert_eq!(
				Tokens::reserved_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				80_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 999_960_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 999_992_000_000_000_000);
		});
}

#[test]
fn remove_liquidity_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			System::set_block_number(1);

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				false
			));
			assert_noop!(
				SwapLegacyModule::remove_liquidity(
					RuntimeOrigin::signed(ALICE),
					SEUSEUSDPair::get().dex_share_currency_id(),
					SEU,
					100_000_000,
					0,
					0,
					false,
				),
				Error::<Runtime>::InvalidCurrencyId
			);

			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(5_000_000_000_000, 1_000_000_000_000)
			);
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 5_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 1_000_000_000_000);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				10_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 999_995_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &ALICE), 999_999_000_000_000_000);

			assert_noop!(
				SwapLegacyModule::remove_liquidity(
					RuntimeOrigin::signed(ALICE),
					SEUSD,
					SEU,
					8_000_000_000_000,
					4_000_000_000_001,
					800_000_000_000,
					false,
				),
				Error::<Runtime>::UnacceptableLiquidityWithdrawn
			);
			assert_noop!(
				SwapLegacyModule::remove_liquidity(
					RuntimeOrigin::signed(ALICE),
					SEUSD,
					SEU,
					8_000_000_000_000,
					4_000_000_000_000,
					800_000_000_001,
					false,
				),
				Error::<Runtime>::UnacceptableLiquidityWithdrawn
			);
			assert_ok!(SwapLegacyModule::remove_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				8_000_000_000_000,
				4_000_000_000_000,
				800_000_000_000,
				false,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::RemoveLiquidity {
				who: ALICE,
				currency_0: SEUSD,
				pool_0: 4_000_000_000_000,
				currency_1: SEU,
				pool_1: 800_000_000_000,
				share_decrement: 8_000_000_000_000,
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(1_000_000_000_000, 200_000_000_000)
			);
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 1_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 200_000_000_000);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				2_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 999_999_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &ALICE), 999_999_800_000_000_000);

			assert_ok!(SwapLegacyModule::remove_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				2_000_000_000_000,
				0,
				0,
				false,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::RemoveLiquidity {
				who: ALICE,
				currency_0: SEUSD,
				pool_0: 1_000_000_000_000,
				currency_1: SEU,
				pool_1: 200_000_000_000,
				share_decrement: 2_000_000_000_000,
			}));
			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (0, 0));
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 0);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 0);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				0
			);
			assert_eq!(Tokens::free_balance(SEUSD, &ALICE), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &ALICE), 1_000_000_000_000_000_000);

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(BOB),
				SEUSD,
				SEU,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				true
			));
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				0
			);
			assert_eq!(
				Tokens::reserved_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				10_000_000_000_000
			);
			assert_ok!(SwapLegacyModule::remove_liquidity(
				RuntimeOrigin::signed(BOB),
				SEUSD,
				SEU,
				2_000_000_000_000,
				0,
				0,
				true,
			));
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				0
			);
			assert_eq!(
				Tokens::reserved_balance(SEUSEUSDPair::get().dex_share_currency_id(), &BOB),
				8_000_000_000_000
			);
		});
}

#[test]
fn do_swap_with_exact_supply_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			System::set_block_number(1);

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				500_000_000_000_000,
				100_000_000_000_000,
				0,
				false,
			));
			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				WBTC,
				100_000_000_000_000,
				10_000_000_000,
				0,
				false,
			));

			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(500_000_000_000_000, 100_000_000_000_000)
			);
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, WBTC),
				(100_000_000_000_000, 10_000_000_000)
			);
			assert_eq!(
				Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
				600_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 100_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &SwapLegacyModule::account_id()), 10_000_000_000);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &BOB), 1_000_000_000_000_000_000);

			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_supply(&BOB, &[SEU, SEUSD], 100_000_000_000_000, 250_000_000_000_000,),
				Error::<Runtime>::InsufficientTargetAmount
			);
			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_supply(&BOB, &[SEU, SEUSD, WBTC, SEU], 100_000_000_000_000, 0),
				Error::<Runtime>::InvalidTradingPathLength,
			);
			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_supply(&BOB, &[SEU, SEUSD, SEU], 100_000_000_000_000, 0),
				Error::<Runtime>::InvalidTradingPath,
			);
			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_supply(&BOB, &[SEU, SEE], 100_000_000_000_000, 0),
				Error::<Runtime>::MustBeEnabled,
			);

			assert_ok!(SwapLegacyModule::do_swap_with_exact_supply(
				&BOB,
				&[SEU, SEUSD],
				100_000_000_000_000,
				200_000_000_000_000,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::Swap {
				trader: BOB,
				path: vec![SEU, SEUSD],
				liquidity_changes: vec![100_000_000_000_000, 248_743_718_592_964],
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(251_256_281_407_036, 200_000_000_000_000)
			);
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, WBTC),
				(100_000_000_000_000, 10_000_000_000)
			);
			assert_eq!(
				Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
				351_256_281_407_036
			);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 200_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &SwapLegacyModule::account_id()), 10_000_000_000);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_248_743_718_592_964);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 999_900_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &BOB), 1_000_000_000_000_000_000);

			assert_ok!(SwapLegacyModule::do_swap_with_exact_supply(
				&BOB,
				&[SEU, SEUSD, WBTC],
				200_000_000_000_000,
				1,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::Swap {
				trader: BOB,
				path: vec![SEU, SEUSD, WBTC],
				liquidity_changes: vec![200_000_000_000_000, 124_996_843_514_053, 5_530_663_837],
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(126_259_437_892_983, 400_000_000_000_000)
			);
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, WBTC),
				(224_996_843_514_053, 4_469_336_163)
			);
			assert_eq!(
				Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
				351_256_281_407_036
			);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 400_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &SwapLegacyModule::account_id()), 4_469_336_163);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_248_743_718_592_964);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 999_700_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &BOB), 1_000_000_005_530_663_837);
		});
}

#[test]
fn do_swap_with_exact_target_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			System::set_block_number(1);

			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				500_000_000_000_000,
				100_000_000_000_000,
				0,
				false,
			));
			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				WBTC,
				100_000_000_000_000,
				10_000_000_000,
				0,
				false,
			));

			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(500_000_000_000_000, 100_000_000_000_000)
			);
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, WBTC),
				(100_000_000_000_000, 10_000_000_000)
			);
			assert_eq!(
				Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
				600_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 100_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &SwapLegacyModule::account_id()), 10_000_000_000);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 1_000_000_000_000_000_000);
			assert_eq!(Tokens::free_balance(WBTC, &BOB), 1_000_000_000_000_000_000);

			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_target(&BOB, &[SEU, SEUSD], 250_000_000_000_000, 100_000_000_000_000,),
				Error::<Runtime>::ExcessiveSupplyAmount
			);
			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_target(
					&BOB,
					&[SEU, SEUSD, WBTC, SEU],
					250_000_000_000_000,
					200_000_000_000_000,
				),
				Error::<Runtime>::InvalidTradingPathLength,
			);
			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_target(&BOB, &[SEU, SEUSD, SEU], 250_000_000_000_000, 200_000_000_000_000,),
				Error::<Runtime>::InvalidTradingPath,
			);
			assert_noop!(
				SwapLegacyModule::do_swap_with_exact_target(&BOB, &[SEU, SEE], 250_000_000_000_000, 200_000_000_000_000),
				Error::<Runtime>::MustBeEnabled,
			);

			assert_ok!(SwapLegacyModule::do_swap_with_exact_target(
				&BOB,
				&[SEU, SEUSD],
				250_000_000_000_000,
				200_000_000_000_000,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::Swap {
				trader: BOB,
				path: vec![SEU, SEUSD],
				liquidity_changes: vec![101_010_101_010_102, 250_000_000_000_000],
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(250_000_000_000_000, 201_010_101_010_102)
			);
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, WBTC),
				(100_000_000_000_000, 10_000_000_000)
			);
			assert_eq!(
				Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
				350_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 201_010_101_010_102);
			assert_eq!(Tokens::free_balance(WBTC, &SwapLegacyModule::account_id()), 10_000_000_000);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_250_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 999_898_989_898_989_898);
			assert_eq!(Tokens::free_balance(WBTC, &BOB), 1_000_000_000_000_000_000);

			assert_ok!(SwapLegacyModule::do_swap_with_exact_target(
				&BOB,
				&[SEU, SEUSD, WBTC],
				5_000_000_000,
				2_000_000_000_000_000,
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::Swap {
				trader: BOB,
				path: vec![SEU, SEUSD, WBTC],
				liquidity_changes: vec![137_654_580_386_993, 101_010_101_010_102, 5_000_000_000],
			}));
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, SEU),
				(148_989_898_989_898, 338_664_681_397_095)
			);
			assert_eq!(
				SwapLegacyModule::get_liquidity(SEUSD, WBTC),
				(201_010_101_010_102, 5_000_000_000)
			);
			assert_eq!(
				Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()),
				350_000_000_000_000
			);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 338_664_681_397_095);
			assert_eq!(Tokens::free_balance(WBTC, &SwapLegacyModule::account_id()), 5_000_000_000);
			assert_eq!(Tokens::free_balance(SEUSD, &BOB), 1_000_250_000_000_000_000);
			assert_eq!(Tokens::free_balance(SEU, &BOB), 999_761_335_318_602_905);
			assert_eq!(Tokens::free_balance(WBTC, &BOB), 1_000_000_005_000_000_000);
		});
}

#[test]
fn initialize_added_liquidity_pools_genesis_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.initialize_added_liquidity_pools(ALICE)
		.build()
		.execute_with(|| {
			System::set_block_number(1);

			assert_eq!(SwapLegacyModule::get_liquidity(SEUSD, SEU), (1000000, 2000000));
			assert_eq!(Tokens::free_balance(SEUSD, &SwapLegacyModule::account_id()), 2000000);
			assert_eq!(Tokens::free_balance(SEU, &SwapLegacyModule::account_id()), 3000000);
			assert_eq!(
				Tokens::free_balance(SEUSEUSDPair::get().dex_share_currency_id(), &ALICE),
				2000000
			);
		});
}

#[test]
fn get_swap_amount_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (50000, 10000));
			assert_eq!(
				SwapLegacyModule::get_swap_amount(&[SEU, SEUSD], SwapLimit::ExactSupply(10000, 0)),
				Some((10000, 24874))
			);
			assert_eq!(
				SwapLegacyModule::get_swap_amount(&[SEU, SEUSD], SwapLimit::ExactSupply(10000, 24875)),
				None
			);
			assert_eq!(
				SwapLegacyModule::get_swap_amount(&[SEU, SEUSD], SwapLimit::ExactTarget(Balance::max_value(), 24874)),
				Some((10000, 24874))
			);
			assert_eq!(
				SwapLegacyModule::get_swap_amount(&[SEU, SEUSD], SwapLimit::ExactTarget(9999, 24874)),
				None
			);
		});
}

#[test]
fn get_best_price_swap_path_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			LiquidityPool::<Runtime>::insert(SEUSEUSDPair::get(), (300000, 100000));
			LiquidityPool::<Runtime>::insert(SEUSDWBTCPair::get(), (50000, 10000));
			LiquidityPool::<Runtime>::insert(SEUWBTCPair::get(), (10000, 10000));

			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10, 0), vec![]),
				Some((vec![SEU, SEUSD], 10, 29))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10, 30), vec![]),
				None
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(0, 0), vec![]),
				None
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10, 0), vec![vec![SEE]]),
				Some((vec![SEU, SEUSD], 10, 29))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10, 0), vec![vec![SEU]]),
				Some((vec![SEU, SEUSD], 10, 29))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10, 0), vec![vec![SEUSD]]),
				Some((vec![SEU, SEUSD], 10, 29))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10, 0), vec![vec![WBTC]]),
				Some((vec![SEU, WBTC, SEUSD], 10, 44))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactSupply(10000, 0), vec![vec![WBTC]]),
				Some((vec![SEU, SEUSD], 10000, 27024))
			);

			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(20, 30), vec![]),
				Some((vec![SEU, SEUSD], 11, 30))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(10, 30), vec![]),
				None
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(0, 0), vec![]),
				None
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(20, 30), vec![vec![SEE]]),
				Some((vec![SEU, SEUSD], 11, 30))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(20, 30), vec![vec![SEU]]),
				Some((vec![SEU, SEUSD], 11, 30))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(20, 30), vec![vec![SEUSD]]),
				Some((vec![SEU, SEUSD], 11, 30))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(20, 30), vec![vec![WBTC]]),
				Some((vec![SEU, WBTC, SEUSD], 8, 30))
			);
			assert_eq!(
				SwapLegacyModule::get_best_price_swap_path(SEU, SEUSD, SwapLimit::ExactTarget(100000, 20000), vec![vec![WBTC]]),
				Some((vec![SEU, SEUSD], 7216, 20000))
			);
		});
}

#[test]
fn swap_with_specific_path_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			System::set_block_number(1);
			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				500_000_000_000_000,
				100_000_000_000_000,
				0,
				false,
			));

			assert_noop!(
				SwapLegacyModule::swap_with_specific_path(
					&BOB,
					&[SEU, SEUSD],
					SwapLimit::ExactSupply(100_000_000_000_000, 248_743_718_592_965)
				),
				Error::<Runtime>::InsufficientTargetAmount
			);

			assert_ok!(SwapLegacyModule::swap_with_specific_path(
				&BOB,
				&[SEU, SEUSD],
				SwapLimit::ExactSupply(100_000_000_000_000, 200_000_000_000_000)
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::Swap {
				trader: BOB,
				path: vec![SEU, SEUSD],
				liquidity_changes: vec![100_000_000_000_000, 248_743_718_592_964],
			}));

			assert_noop!(
				SwapLegacyModule::swap_with_specific_path(
					&BOB,
					&[SEUSD, SEU],
					SwapLimit::ExactTarget(253_794_223_643_470, 100_000_000_000_000)
				),
				Error::<Runtime>::ExcessiveSupplyAmount
			);

			assert_ok!(SwapLegacyModule::swap_with_specific_path(
				&BOB,
				&[SEUSD, SEU],
				SwapLimit::ExactTarget(300_000_000_000_000, 100_000_000_000_000)
			));
			System::assert_last_event(RuntimeEvent::SwapLegacyModule(crate::Event::Swap {
				trader: BOB,
				path: vec![SEUSD, SEU],
				liquidity_changes: vec![253_794_223_643_471, 100_000_000_000_000],
			}));
		});
}

#[test]
fn get_liquidity_token_address_work() {
	ExtBuilder::default().build().execute_with(|| {
		System::set_block_number(1);

		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Disabled
		);
		assert_eq!(SwapLegacyModule::get_liquidity_token_address(SEUSD, SEU), None);

		assert_ok!(SwapLegacyModule::list_provisioning(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU,
			1_000_000_000_000u128,
			1_000_000_000_000u128,
			5_000_000_000_000u128,
			2_000_000_000_000u128,
			10,
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Provisioning(ProvisioningParameters {
				min_contribution: (1_000_000_000_000u128, 1_000_000_000_000u128),
				target_provision: (5_000_000_000_000u128, 2_000_000_000_000u128),
				accumulated_provision: (0, 0),
				not_before: 10,
			})
		);
		assert_eq!(
			SwapLegacyModule::get_liquidity_token_address(SEUSD, SEU),
			Some(H160::from_str("0x0000000000000000000200000000010000000002").unwrap())
		);

		assert_ok!(SwapLegacyModule::enable_trading_pair(
			RuntimeOrigin::signed(ListingOrigin::get()),
			SEUSD,
			SEU
		));
		assert_eq!(
			SwapLegacyModule::trading_pair_statuses(SEUSEUSDPair::get()),
			TradingPairStatus::<_, _>::Enabled
		);
		assert_eq!(
			SwapLegacyModule::get_liquidity_token_address(SEUSD, SEU),
			Some(H160::from_str("0x0000000000000000000200000000010000000002").unwrap())
		);
	});
}

#[test]
fn specific_joint_swap_work() {
	ExtBuilder::default()
		.initialize_enabled_trading_pairs()
		.build()
		.execute_with(|| {
			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				SEU,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				false,
			));
			assert_ok!(SwapLegacyModule::add_liquidity(
				RuntimeOrigin::signed(ALICE),
				SEUSD,
				WBTC,
				5_000_000_000_000,
				1_000_000_000_000,
				0,
				false,
			));

			assert_eq!(
				SEUSDJointSwap::get_swap_amount(WBTC, SEU, SwapLimit::ExactSupply(10000, 0)),
				Some((10000, 9800))
			);
			assert_eq!(
				SEEJointSwap::get_swap_amount(WBTC, SEU, SwapLimit::ExactSupply(10000, 0)),
				None
			);

			assert_noop!(
				SEUSDJointSwap::swap(&CAROL, WBTC, SEU, SwapLimit::ExactSupply(10000, 0)),
				module_tokens::Error::<Runtime>::BalanceTooLow,
			);
			assert_noop!(
				SEUSDJointSwap::swap(&BOB, WBTC, SEU, SwapLimit::ExactSupply(10000, 9801)),
				SwapError::CannotSwap,
			);
			assert_noop!(
				SEEJointSwap::swap(&BOB, WBTC, SEU, SwapLimit::ExactSupply(10000, 0)),
				SwapError::CannotSwap,
			);

			assert_eq!(
				SEUSDJointSwap::swap(&BOB, WBTC, SEU, SwapLimit::ExactSupply(10000, 0)),
				Ok((10000, 9800)),
			);

			assert_eq!(
				SEUSDJointSwap::swap(&BOB, SEU, WBTC, SwapLimit::ExactTarget(20000, 10000)),
				Ok((10204, 10000)),
			);
		});
}
