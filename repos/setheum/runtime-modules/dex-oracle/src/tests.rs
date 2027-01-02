// Ï¿┘ÉÏ│┘Æ┘à┘É Ïº┘ä┘ä┘Ä┘æ┘ç┘É Ïº┘äÏ▒┘Ä┘æÏ¡┘Æ┘à┘Ä┘å┘É Ïº┘äÏ▒┘Ä┘æÏ¡┘É┘è┘à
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
use frame_support::{assert_noop, assert_ok};
use mock::*;
use sp_runtime::{traits::BadOrigin, FixedPointNumber};

#[test]
fn enable_average_price_work() {
	ExtBuilder::default().build().execute_with(|| {
		Timestamp::set_timestamp(1000);
		assert_noop!(
			DexOracle::enable_average_price(RuntimeOrigin::signed(0), SEU, SEUSD, 0),
			BadOrigin
		);
		assert_noop!(
			DexOracle::enable_average_price(RuntimeOrigin::signed(1), SEU, LP_SEU_SEUSD, 0),
			Error::<Runtime>::InvalidCurrencyId
		);
		assert_noop!(
			DexOracle::enable_average_price(RuntimeOrigin::signed(1), SEU, SEUSD, 0),
			Error::<Runtime>::IntervalIsZero
		);
		assert_noop!(
			DexOracle::enable_average_price(RuntimeOrigin::signed(1), SEU, SEUSD, 12000),
			Error::<Runtime>::InvalidPool
		);

		set_pool(&SEUSEUSDPair::get(), 1_000, 100);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(DexOracle::average_prices(SEUSEUSDPair::get()), None);

		assert_ok!(DexOracle::enable_average_price(
			RuntimeOrigin::signed(1),
			SEU,
			SEUSD,
			12000
		));
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 1000)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(100, 1000),
				ExchangeRate::saturating_from_rational(1000, 100),
				U256::from(0),
				U256::from(0),
				1000,
				12000,
			))
		);

		assert_noop!(
			DexOracle::enable_average_price(RuntimeOrigin::signed(1), SEU, SEUSD, 12000),
			Error::<Runtime>::AveragePriceAlreadyEnabled
		);
	});
}

#[test]
fn disable_average_price_work() {
	ExtBuilder::default().build().execute_with(|| {
		set_pool(&SEUSEUSDPair::get(), 1_000, 100);
		Timestamp::set_timestamp(100);
		assert_ok!(DexOracle::enable_average_price(
			RuntimeOrigin::signed(1),
			SEU,
			SEUSD,
			1000
		));
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 100)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(100, 1000),
				ExchangeRate::saturating_from_rational(1000, 100),
				U256::from(0),
				U256::from(0),
				100,
				1000,
			))
		);

		assert_noop!(
			DexOracle::disable_average_price(RuntimeOrigin::signed(0), SEU, SEUSD),
			BadOrigin
		);
		assert_noop!(
			DexOracle::disable_average_price(RuntimeOrigin::signed(1), SEU, LP_SEU_SEUSD),
			Error::<Runtime>::InvalidCurrencyId
		);
		assert_noop!(
			DexOracle::disable_average_price(RuntimeOrigin::signed(1), FA, SEUSD),
			Error::<Runtime>::AveragePriceMustBeEnabled
		);

		assert_ok!(DexOracle::disable_average_price(RuntimeOrigin::signed(1), SEU, SEUSD));
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(DexOracle::average_prices(SEUSEUSDPair::get()), None);
	});
}

#[test]
fn update_average_price_interval_work() {
	ExtBuilder::default().build().execute_with(|| {
		set_pool(&SEUSEUSDPair::get(), 1_000, 100);
		assert_ok!(DexOracle::enable_average_price(
			RuntimeOrigin::signed(1),
			SEU,
			SEUSD,
			1000
		));
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(100, 1000),
				ExchangeRate::saturating_from_rational(1000, 100),
				U256::from(0),
				U256::from(0),
				0,
				1000,
			))
		);

		assert_noop!(
			DexOracle::update_average_price_interval(RuntimeOrigin::signed(0), SEU, SEUSD, 0),
			BadOrigin
		);
		assert_noop!(
			DexOracle::update_average_price_interval(RuntimeOrigin::signed(1), SEU, LP_SEU_SEUSD, 0),
			Error::<Runtime>::InvalidCurrencyId
		);
		assert_noop!(
			DexOracle::update_average_price_interval(RuntimeOrigin::signed(1), FA, SEUSD, 0),
			Error::<Runtime>::AveragePriceMustBeEnabled
		);
		assert_noop!(
			DexOracle::update_average_price_interval(RuntimeOrigin::signed(1), SEU, SEUSD, 0),
			Error::<Runtime>::IntervalIsZero
		);

		assert_ok!(DexOracle::update_average_price_interval(
			RuntimeOrigin::signed(1),
			SEU,
			SEUSD,
			2000
		));
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(100, 1000),
				ExchangeRate::saturating_from_rational(1000, 100),
				U256::from(0),
				U256::from(0),
				0,
				2000,
			))
		);
	});
}

#[test]
fn try_update_cumulative_work() {
	ExtBuilder::default().build().execute_with(|| {
// initialize cumulative price
		set_pool(&SEUSEUSDPair::get(), 1_000, 100);
		assert_ok!(DexOracle::enable_average_price(
			RuntimeOrigin::signed(1),
			SEU,
			SEUSD,
			1000
		));
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);

// will not cumulative if now is not gt than the last update cumulative timestamp.
		assert_eq!(Timestamp::now(), 0);
		DexOracle::try_update_cumulative(&SEUSEUSDPair::get(), 500, 200);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);

		Timestamp::set_timestamp(100);
		assert_eq!(Timestamp::now(), 100);
		DexOracle::try_update_cumulative(&SEUSEUSDPair::get(), 500, 200);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(40_000_000_000_000_000_000u128),
				U256::from(250_000_000_000_000_000_000u128),
				100
			)
		);

		Timestamp::set_timestamp(200);
		assert_eq!(Timestamp::now(), 200);
		DexOracle::try_update_cumulative(&SEUSEUSDPair::get(), 1_000, 100);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(50_000_000_000_000_000_000u128),
				U256::from(1_250_000_000_000_000_000_000u128),
				200
			)
		);

// will not cumulative if TradingPair is not enabled as cumulative price.
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		DexOracle::try_update_cumulative(&FASEUSDPair::get(), 500, 200);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
	});
}

#[test]
fn on_initialize_work() {
	ExtBuilder::default().build().execute_with(|| {
// initialize average prices
		assert_eq!(Timestamp::now(), 0);
		set_pool(&SEUSEUSDPair::get(), 1000, 100);
		assert_ok!(DexOracle::enable_average_price(
			RuntimeOrigin::signed(1),
			SEU,
			SEUSD,
			1000
		));
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 10),
				ExchangeRate::saturating_from_rational(10, 1),
				U256::from(0),
				U256::from(0),
				0,
				1000
			))
		);
		set_pool(&FASEUSDPair::get(), 1000, 1000);
		assert_ok!(DexOracle::enable_average_price(
			RuntimeOrigin::signed(1),
			FA,
			SEUSD,
			2000
		));
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 1),
				ExchangeRate::saturating_from_rational(1, 1),
				U256::from(0),
				U256::from(0),
				0,
				2000
			))
		);

// elapsed time is lt all update interval of trading pairs, no trading pairs will not update average
// price.
		Timestamp::set_timestamp(999);
		DexOracle::on_initialize(1);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 10),
				ExchangeRate::saturating_from_rational(10, 1),
				U256::from(0),
				U256::from(0),
				0,
				1000,
			))
		);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 1),
				ExchangeRate::saturating_from_rational(1, 1),
				U256::from(0),
				U256::from(0),
				0,
				2000,
			))
		);

// elapsed time is lt the update interval of SEU/SEUSD, update average price of SEU/SEUSD after try
// update cumulatives.
		Timestamp::set_timestamp(1200);
		DexOracle::on_initialize(2);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(120_000_000_000_000_000_000u128),
				U256::from(12_000_000_000_000_000_000_000u128),
				1200
			)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 10),
				ExchangeRate::saturating_from_rational(10, 1),
				U256::from(120_000_000_000_000_000_000u128),
				U256::from(12_000_000_000_000_000_000_000u128),
				1200,
				1000,
			))
		);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(U256::from(0), U256::from(0), 0)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 1),
				ExchangeRate::saturating_from_rational(1, 1),
				U256::from(0),
				U256::from(0),
				0,
				2000,
			))
		);

// elapsed time is lt the update interval of FA/SEUSD, update average price of FA/SEUSD after try
// update cumulatives.
		set_pool(&FASEUSDPair::get(), 1000, 2000);
		Timestamp::set_timestamp(2100);
		DexOracle::on_initialize(3);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(120_000_000_000_000_000_000u128),
				U256::from(12_000_000_000_000_000_000_000u128),
				1200
			)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(1, 10),
				ExchangeRate::saturating_from_rational(10, 1),
				U256::from(120_000_000_000_000_000_000u128),
				U256::from(12_000_000_000_000_000_000_000u128),
				1200,
				1000,
			))
		);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(
				U256::from(4_200_000_000_000_000_000_000u128),
				U256::from(1_050_000_000_000_000_000_000u128),
				2100
			)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(2000, 1000),
				ExchangeRate::saturating_from_rational(1000, 2000),
				U256::from(4_200_000_000_000_000_000_000u128),
				U256::from(1_050_000_000_000_000_000_000u128),
				2100,
				2000,
			))
		);

		set_pool(&SEUSEUSDPair::get(), 2000, 100);
		set_pool(&FASEUSDPair::get(), 1000, 4000);
		Timestamp::set_timestamp(5000);
		DexOracle::on_initialize(4);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(310_000_000_000_000_000_000u128),
				U256::from(88_000_000_000_000_000_000_000u128),
				5000
			)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(100, 2000),
				ExchangeRate::saturating_from_rational(2000, 100),
				U256::from(310_000_000_000_000_000_000u128),
				U256::from(88_000_000_000_000_000_000_000u128),
				5000,
				1000,
			))
		);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(
				U256::from(15_800_000_000_000_000_000_000u128),
				U256::from(1_775_000_000_000_000_000_000u128),
				5000
			)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(4000, 1000),
				ExchangeRate::saturating_from_rational(1000, 4000),
				U256::from(15_800_000_000_000_000_000_000u128),
				U256::from(1_775_000_000_000_000_000_000u128),
				5000,
				2000,
			))
		);

// mock update cumulatives, the average prices are not updated.
		Timestamp::set_timestamp(5500);
		DexOracle::on_initialize(5);
		DexOracle::try_update_cumulative(&SEUSEUSDPair::get(), 100, 100);
		DexOracle::try_update_cumulative(&FASEUSDPair::get(), 2000, 200);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(810_000_000_000_000_000_000u128),
				U256::from(88_500_000_000_000_000_000_000u128),
				5500
			)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(100, 2000),
				ExchangeRate::saturating_from_rational(2000, 100),
				U256::from(310_000_000_000_000_000_000u128),
				U256::from(88_000_000_000_000_000_000_000u128),
				5000,
				1000,
			))
		);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(
				U256::from(15_850_000_000_000_000_000_000u128),
				U256::from(6_775_000_000_000_000_000_000u128),
				5500
			)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(4000, 1000),
				ExchangeRate::saturating_from_rational(1000, 4000),
				U256::from(15_800_000_000_000_000_000_000u128),
				U256::from(1_775_000_000_000_000_000_000u128),
				5000,
				2000,
			))
		);

// update average prices of SEU/SEUSD and FA/SEUSD
		set_pool(&SEUSEUSDPair::get(), 1000, 100);
		set_pool(&FASEUSDPair::get(), 1000, 1000);
		Timestamp::set_timestamp(7000);
		DexOracle::on_initialize(6);
		assert_eq!(
			DexOracle::cumulatives(SEUSEUSDPair::get()),
			(
				U256::from(960_000_000_000_000_000_000u128),
				U256::from(103_500_000_000_000_000_000_000u128),
				7000
			)
		);
		assert_eq!(
			DexOracle::average_prices(SEUSEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(325, 1000),
				ExchangeRate::saturating_from_rational(775, 100),
				U256::from(960_000_000_000_000_000_000u128),
				U256::from(103_500_000_000_000_000_000_000u128),
				7000,
				1000,
			))
		);
		assert_eq!(
			DexOracle::cumulatives(FASEUSDPair::get()),
			(
				U256::from(17_350_000_000_000_000_000_000u128),
				U256::from(8_275_000_000_000_000_000_000u128),
				7000
			)
		);
		assert_eq!(
			DexOracle::average_prices(FASEUSDPair::get()),
			Some((
				ExchangeRate::saturating_from_rational(775, 1000),
				ExchangeRate::saturating_from_rational(325, 100),
				U256::from(17_350_000_000_000_000_000_000u128),
				U256::from(8_275_000_000_000_000_000_000u128),
				7000,
				2000,
			))
		);
	});
}

#[test]
fn dex_price_providers_work() {
	ExtBuilder::default().build().execute_with(|| {
		assert_eq!(CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD), None);
		assert_eq!(CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU), None);
		assert_eq!(AverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD), None);
		assert_eq!(AverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU), None);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			None
		);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			None
		);

		set_pool(&SEUSEUSDPair::get(), 1_000, 100);
		assert_eq!(
			CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(1, 10))
		);
		assert_eq!(
			CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 1))
		);
		assert_eq!(AverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD), None);
		assert_eq!(AverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU), None);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(1, 10))
		);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 1))
		);

		AveragePrices::<Runtime>::insert(
			&SEUSEUSDPair::get(),
			(
				ExchangeRate::saturating_from_rational(2, 10),
				ExchangeRate::saturating_from_rational(10, 2),
				U256::from(0),
				U256::from(0),
				0,
				1000,
			),
		);
		assert_eq!(
			CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(1, 10))
		);
		assert_eq!(
			CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 1))
		);
		assert_eq!(
			AverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(2, 10))
		);
		assert_eq!(
			AverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 2))
		);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(2, 10))
		);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 2))
		);

		set_pool(&SEUSEUSDPair::get(), 300, 100);
		assert_eq!(
			CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(100, 300))
		);
		assert_eq!(
			CurrentSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(300, 100))
		);
		assert_eq!(
			AverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(2, 10))
		);
		assert_eq!(
			AverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 2))
		);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEU, SEUSD),
			Some(ExchangeRate::saturating_from_rational(2, 10))
		);
		assert_eq!(
			PriorityAverageSwapPriceProvider::<Runtime>::get_relative_price(SEUSD, SEU),
			Some(ExchangeRate::saturating_from_rational(10, 2))
		);
	});
}
