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
use frame_support::{assert_noop, assert_ok, dispatch::GetDispatchInfo, traits::WithdrawReasons};
use mock::{
	alice, bob, eva, AccountId, AdaptedBasicCurrency, Balances, CouncilAccount, Currencies, DustAccount, ExtBuilder,
	NativeCurrency, PalletBalances, Runtime, RuntimeEvent, RuntimeOrigin, System, Tokens, CHARLIE, DAVE, EVE, FERDIE,
	ID_1, NATIVE_CURRENCY_ID, X_TOKEN_ID,
};
use sp_runtime::{
	traits::{BadOrigin, Bounded},
	ModuleError, TokenError,
};

// this test displays the ED and provider/consumer behavior of current pallet-balances
#[test]
fn test_balances_provider() {
	ExtBuilder::default().build().execute_with(|| {
// inc_providers to initialize a account directly (it occurs create contract)
		assert_eq!(System::account_exists(&DAVE), false);
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (0, 0));
		assert_eq!(System::inc_providers(&DAVE), frame_system::IncRefStatus::Created);
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (1, 0));
		assert_eq!(System::account_exists(&DAVE), true);
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (1, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&DAVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&DAVE)
			),
			(0, 0)
		);

// creat CHARLIE by creating
		let _ = <Balances as PalletCurrency<_>>::deposit_creating(&CHARLIE, 10000);
		assert_eq!((System::providers(&CHARLIE), System::consumers(&CHARLIE)), (1, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&CHARLIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&CHARLIE)
			),
			(10000, 0)
		);

// transfer to already existed DAVE but receive amount + free_balance < ED
		assert_noop!(
			<Balances as PalletCurrency<_>>::transfer(&CHARLIE, &DAVE, 1, ExistenceRequirement::AllowDeath),
			TokenError::BelowMinimum
		);

// transfer to already existed DAVE but receive amount + free_balance >= ED
		assert_ok!(<Balances as PalletCurrency<_>>::transfer(
			&CHARLIE,
			&DAVE,
			100,
			ExistenceRequirement::AllowDeath
		));
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (2, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&DAVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&DAVE)
			),
			(100, 0)
		);

// reserve and after reserved_amount below ED for CHARLIE
		assert_ok!(<Balances as PalletReservableCurrency<_>>::reserve(&CHARLIE, 1));
		assert_eq!((System::providers(&CHARLIE), System::consumers(&CHARLIE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&CHARLIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&CHARLIE)
			),
			(9899, 1)
		);
		assert_ok!(<Balances as PalletReservableCurrency<_>>::reserve(&CHARLIE, 899));
		assert_eq!((System::providers(&CHARLIE), System::consumers(&CHARLIE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&CHARLIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&CHARLIE)
			),
			(9000, 900)
		);

// reserve and after free_balance below ED for CHARLIE
		assert_noop!(
			<Balances as PalletReservableCurrency<_>>::reserve(&CHARLIE, 8999),
			DispatchError::ConsumerRemaining
		);

// reserve and after reserved_amount below ED for DAVE
		assert_ok!(<Balances as PalletReservableCurrency<_>>::reserve(&DAVE, 1));
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (2, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&DAVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&DAVE)
			),
			(99, 1)
		);

// reserve and after free_balance is below ED for DAVE, will dec provider
// but not dust.
		assert_ok!(<Balances as PalletReservableCurrency<_>>::reserve(&DAVE, 98));
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&DAVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&DAVE)
			),
			(1, 99)
		);

// reserve and after free_balance is zero for DAVE
		assert_ok!(<Balances as PalletReservableCurrency<_>>::reserve(&DAVE, 1));
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&DAVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&DAVE)
			),
			(0, 100)
		);

// transfer to DAVE but receive amount + free_balance < ED
		assert_noop!(
			<Balances as PalletCurrency<_>>::transfer(&CHARLIE, &DAVE, 1, ExistenceRequirement::AllowDeath),
			TokenError::BelowMinimum
		);

// can use repatriate_reserved to transfer reserved balance to receiver's free´╝î even if
// free_balance + repatriate amount < ED, it will succeed!
		assert_eq!(
			<Balances as PalletReservableCurrency<_>>::repatriate_reserved(&CHARLIE, &DAVE, 1, BalanceStatus::Free),
			Ok(0)
		);
		assert_eq!((System::providers(&DAVE), System::consumers(&DAVE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&DAVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&DAVE)
			),
			(1, 100)
		);
		assert_eq!((System::providers(&CHARLIE), System::consumers(&CHARLIE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&CHARLIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&CHARLIE)
			),
			(9000, 899)
		);

		assert_eq!(System::account_exists(&EVE), false);
		assert_eq!((System::providers(&EVE), System::consumers(&EVE)), (0, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&EVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&EVE)
			),
			(0, 0)
		);

// inc_provider to initialize EVE
		assert_eq!(System::inc_providers(&EVE), frame_system::IncRefStatus::Created);
		assert_eq!(System::account_exists(&EVE), true);
		assert_eq!((System::providers(&EVE), System::consumers(&EVE)), (1, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&EVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&EVE)
			),
			(0, 0)
		);

// repatriate_reserved try to transfer amount reserved balance to EVE's reserved balance
// will succeed, even if reserved_balance + amount < ED. the benificiary will not be dust
// for its non-zero reserved balance
		assert_eq!(
			<Balances as PalletReservableCurrency<_>>::repatriate_reserved(&CHARLIE, &EVE, 1, BalanceStatus::Reserved),
			Ok(0)
		);
		assert_eq!((System::providers(&EVE), System::consumers(&EVE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&EVE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&EVE)
			),
			(0, 1)
		);
		assert_eq!((System::providers(&CHARLIE), System::consumers(&CHARLIE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&CHARLIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&CHARLIE)
			),
			(9000, 898)
		);

		assert_eq!(System::inc_providers(&FERDIE), frame_system::IncRefStatus::Created);
		assert_eq!(System::account_exists(&FERDIE), true);
		assert_eq!((System::providers(&FERDIE), System::consumers(&FERDIE)), (1, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&FERDIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&FERDIE)
			),
			(0, 0)
		);

// repatriate_reserved try to transfer amount reserved balance to FERDIE's free balance
// will succeed, but if free_balance + amount < ED. the benificiary will be act as dust.
		assert_eq!(
			<Balances as PalletReservableCurrency<_>>::repatriate_reserved(&CHARLIE, &FERDIE, 1, BalanceStatus::Free),
			Ok(0)
		);
		assert_eq!((System::providers(&FERDIE), System::consumers(&FERDIE)), (1, 0));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&FERDIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&FERDIE)
			),
			(0, 0)
		);
		assert_eq!((System::providers(&CHARLIE), System::consumers(&CHARLIE)), (1, 1));
		assert_eq!(
			(
				<Balances as PalletCurrency<_>>::free_balance(&CHARLIE),
				<Balances as PalletReservableCurrency<_>>::reserved_balance(&CHARLIE)
			),
			(9000, 897)
		);
	});
}

#[test]
fn force_set_lock_and_force_remove_lock_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_noop!(
				Currencies::force_set_lock(Some(bob()).into(), alice(), X_TOKEN_ID, 100, ID_1,),
				BadOrigin
			);

			assert_eq!(Tokens::locks(&alice(), X_TOKEN_ID).len(), 0);
			assert_eq!(PalletBalances::locks(&alice()).len(), 0);

			assert_ok!(Currencies::force_set_lock(
				RuntimeOrigin::root(),
				alice(),
				X_TOKEN_ID,
				100,
				ID_1,
			));
			assert_ok!(Currencies::force_set_lock(
				RuntimeOrigin::root(),
				alice(),
				NATIVE_CURRENCY_ID,
				1000,
				ID_1,
			));

			assert_eq!(
				Tokens::locks(&alice(), X_TOKEN_ID)[0],
				module_tokens::BalanceLock { id: ID_1, amount: 100 }
			);
			assert_eq!(
				PalletBalances::locks(&alice())[0],
				pallet_balances::BalanceLock {
					id: ID_1,
					amount: 1000,
					reasons: WithdrawReasons::all().into(),
				}
			);

			assert_ok!(Currencies::force_set_lock(
				RuntimeOrigin::root(),
				alice(),
				X_TOKEN_ID,
				10,
				ID_1,
			));
			assert_ok!(Currencies::force_set_lock(
				RuntimeOrigin::root(),
				alice(),
				NATIVE_CURRENCY_ID,
				100,
				ID_1,
			));
			assert_eq!(
				Tokens::locks(&alice(), X_TOKEN_ID)[0],
				module_tokens::BalanceLock { id: ID_1, amount: 10 }
			);
			assert_eq!(
				PalletBalances::locks(&alice())[0],
				pallet_balances::BalanceLock {
					id: ID_1,
					amount: 100,
					reasons: WithdrawReasons::all().into(),
				}
			);

// do nothing
			assert_ok!(Currencies::force_set_lock(RuntimeOrigin::root(), alice(), X_TOKEN_ID, 0, ID_1,));
			assert_eq!(
				Tokens::locks(&alice(), X_TOKEN_ID)[0],
				module_tokens::BalanceLock { id: ID_1, amount: 10 }
			);

// remove lock
			assert_noop!(
				Currencies::force_remove_lock(Some(bob()).into(), alice(), X_TOKEN_ID, ID_1,),
				BadOrigin
			);

			assert_ok!(Currencies::force_remove_lock(RuntimeOrigin::root(), alice(), X_TOKEN_ID, ID_1,));
			assert_ok!(Currencies::force_remove_lock(
				RuntimeOrigin::root(),
				alice(),
				NATIVE_CURRENCY_ID,
				ID_1,
			));
			assert_eq!(Tokens::locks(&alice(), X_TOKEN_ID).len(), 0);
			assert_eq!(PalletBalances::locks(&alice()).len(), 0);
		});
}

#[test]
fn multi_lockable_currency_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(Currencies::set_lock(ID_1, X_TOKEN_ID, &alice(), 50));
			assert_eq!(Tokens::locks(&alice(), X_TOKEN_ID).len(), 1);
			assert_ok!(Currencies::set_lock(ID_1, NATIVE_CURRENCY_ID, &alice(), 50));
			assert_eq!(PalletBalances::locks(&alice()).len(), 1);
		});
}

#[test]
fn multi_reservable_currency_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_eq!(Currencies::total_issuance(NATIVE_CURRENCY_ID), 200);
			assert_eq!(Currencies::total_issuance(X_TOKEN_ID), 200);
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 100);
			assert_eq!(NativeCurrency::free_balance(&alice()), 100);

			assert_ok!(Currencies::reserve(X_TOKEN_ID, &alice(), 30));
			assert_ok!(Currencies::reserve(NATIVE_CURRENCY_ID, &alice(), 40));
			assert_eq!(Currencies::reserved_balance(X_TOKEN_ID, &alice()), 30);
			assert_eq!(Currencies::reserved_balance(NATIVE_CURRENCY_ID, &alice()), 40);
		});
}

#[test]
fn native_currency_lockable_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(NativeCurrency::set_lock(ID_1, &alice(), 10));
			assert_eq!(PalletBalances::locks(&alice()).len(), 1);
			assert_ok!(NativeCurrency::remove_lock(ID_1, &alice()));
			assert_eq!(PalletBalances::locks(&alice()).len(), 0);
		});
}

#[test]
fn native_currency_reservable_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(NativeCurrency::reserve(&alice(), 50));
			assert_eq!(NativeCurrency::reserved_balance(&alice()), 50);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_lockable() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(AdaptedBasicCurrency::set_lock(ID_1, &alice(), 10));
			assert_eq!(PalletBalances::locks(&alice()).len(), 1);
			assert_ok!(AdaptedBasicCurrency::remove_lock(ID_1, &alice()));
			assert_eq!(PalletBalances::locks(&alice()).len(), 0);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_reservable() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(AdaptedBasicCurrency::reserve(&alice(), 50));
			assert_eq!(AdaptedBasicCurrency::reserved_balance(&alice()), 50);
		});
}

#[test]
fn multi_currency_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(Currencies::transfer(Some(alice()).into(), bob(), X_TOKEN_ID, 50));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 50);
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &bob()), 150);
		});
}

#[test]
fn multi_currency_extended_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(<Currencies as MultiCurrencyExtended<AccountId>>::update_balance(
				X_TOKEN_ID,
				&alice(),
				50
			));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 150);
		});
}

#[test]
fn native_currency_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(Currencies::transfer_native_currency(Some(alice()).into(), bob(), 50));
			assert_eq!(NativeCurrency::free_balance(&alice()), 50);
			assert_eq!(NativeCurrency::free_balance(&bob()), 150);

			assert_ok!(NativeCurrency::transfer(&alice(), &bob(), 10, ExistenceRequirement::KeepAlive));
			assert_eq!(NativeCurrency::free_balance(&alice()), 40);
			assert_eq!(NativeCurrency::free_balance(&bob()), 160);

			assert_eq!(Currencies::slash(NATIVE_CURRENCY_ID, &alice(), 10), 0);
			assert_eq!(NativeCurrency::free_balance(&alice()), 30);
			assert_eq!(NativeCurrency::total_issuance(), 190);
		});
}

#[test]
fn native_currency_extended_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(NativeCurrency::update_balance(&alice(), 10));
			assert_eq!(NativeCurrency::free_balance(&alice()), 110);

			assert_ok!(<Currencies as MultiCurrencyExtended<AccountId>>::update_balance(
				NATIVE_CURRENCY_ID,
				&alice(),
				10
			));
			assert_eq!(NativeCurrency::free_balance(&alice()), 120);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_transfer() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(AdaptedBasicCurrency::transfer(&alice(), &bob(), 50, ExistenceRequirement::KeepAlive));
			assert_eq!(PalletBalances::total_balance(&alice()), 50);
			assert_eq!(PalletBalances::total_balance(&bob()), 150);

// creation fee
			assert_ok!(AdaptedBasicCurrency::transfer(&alice(), &eva(), 10, ExistenceRequirement::KeepAlive));
			assert_eq!(PalletBalances::total_balance(&alice()), 40);
			assert_eq!(PalletBalances::total_balance(&eva()), 10);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_deposit() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(AdaptedBasicCurrency::deposit(&eva(), 50));
			assert_eq!(PalletBalances::total_balance(&eva()), 50);
			assert_eq!(PalletBalances::total_issuance(), 250);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_deposit_throw_error_when_actual_deposit_is_not_expected() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_eq!(PalletBalances::total_balance(&eva()), 0);
			assert_eq!(PalletBalances::total_issuance(), 200);
			assert_noop!(
				AdaptedBasicCurrency::deposit(&eva(), 1),
				Error::<Runtime>::DepositFailed
			);
			assert_eq!(PalletBalances::total_balance(&eva()), 0);
			assert_eq!(PalletBalances::total_issuance(), 200);
			assert_ok!(AdaptedBasicCurrency::deposit(&eva(), 2));
			assert_eq!(PalletBalances::total_balance(&eva()), 2);
			assert_eq!(PalletBalances::total_issuance(), 202);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_withdraw() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(AdaptedBasicCurrency::withdraw(&alice(), 100, ExistenceRequirement::AllowDeath));
			assert_eq!(PalletBalances::total_balance(&alice()), 0);
			assert_eq!(PalletBalances::total_issuance(), 100);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_slash() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_eq!(AdaptedBasicCurrency::slash(&alice(), 101), 1);
			assert_eq!(PalletBalances::total_balance(&alice()), 0);
			assert_eq!(PalletBalances::total_issuance(), 100);
		});
}

#[test]
fn basic_currency_adapting_pallet_balances_update_balance() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(AdaptedBasicCurrency::update_balance(&alice(), -10));
			assert_eq!(PalletBalances::total_balance(&alice()), 90);
			assert_eq!(PalletBalances::total_issuance(), 190);
		});
}

#[test]
fn update_balance_call_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(Currencies::update_balance(
				RuntimeOrigin::root(),
				alice(),
				NATIVE_CURRENCY_ID,
				-10
			));
			assert_eq!(NativeCurrency::free_balance(&alice()), 90);
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 100);
			assert_ok!(Currencies::update_balance(
				RuntimeOrigin::root(),
				alice(),
				X_TOKEN_ID,
				10
			));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 110);
		});
}

#[test]
fn update_balance_call_fails_if_not_root_origin() {
	ExtBuilder::default().build().execute_with(|| {
		assert_noop!(
			Currencies::update_balance(Some(alice()).into(), alice(), X_TOKEN_ID, 100),
			BadOrigin
		);
	});
}

#[test]
fn call_event_should_work() {
	ExtBuilder::default()
		.one_hundred_for_alice_n_bob()
		.build()
		.execute_with(|| {
			assert_ok!(Currencies::transfer(Some(alice()).into(), bob(), X_TOKEN_ID, 50));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 50);
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &bob()), 150);
			System::assert_has_event(RuntimeEvent::Tokens(module_tokens::Event::Transfer {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 50,
			}));
			System::assert_has_event(RuntimeEvent::Currencies(crate::Event::Transferred {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 50,
			}));

			System::reset_events();
			assert_ok!(<Currencies as MultiCurrency<AccountId>>::transfer(
				X_TOKEN_ID,
				&alice(),
				&bob(),
				10,
				ExistenceRequirement::KeepAlive,
			));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 40);
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &bob()), 160);
			System::assert_has_event(RuntimeEvent::Tokens(module_tokens::Event::Transfer {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 10,
			}));
			System::assert_has_event(RuntimeEvent::Currencies(crate::Event::Transferred {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 10,
			}));

			assert_ok!(<Currencies as MultiCurrency<AccountId>>::deposit(
				X_TOKEN_ID,
				&alice(),
				100
			));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 140);
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::Deposited {
				currency_id: X_TOKEN_ID,
				who: alice(),
				amount: 100,
			}));

			assert_ok!(<Currencies as MultiCurrency<AccountId>>::withdraw(
				X_TOKEN_ID,
				&alice(),
				20,
				ExistenceRequirement::KeepAlive,
			));
			assert_eq!(Currencies::free_balance(X_TOKEN_ID, &alice()), 120);
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::Withdrawn {
				currency_id: X_TOKEN_ID,
				who: alice(),
				amount: 20,
			}));
		});
}

#[test]
fn fungible_inspect_trait_should_work() {
	ExtBuilder::default()
		.balances(vec![
			(alice(), NATIVE_CURRENCY_ID, 200000),
			(alice(), X_TOKEN_ID, 200000),
		])
		.build()
		.execute_with(|| {

// Test for Inspect::total_issuance
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				200000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				200000
			);
			assert_eq!(<NativeCurrency as fungible::Inspect<_>>::total_issuance(), 200000);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 200000);

// Test for Inspect::minimum_balance
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::minimum_balance(NATIVE_CURRENCY_ID),
				2
			);
			assert_eq!(<Currencies as fungibles::Inspect<_>>::minimum_balance(X_TOKEN_ID), 0);
			assert_eq!(<NativeCurrency as fungible::Inspect<_>>::minimum_balance(), 2);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::minimum_balance(), 2);

// Test for Inspect::balance and Inspect::total_balance
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				148690
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_balance(NATIVE_CURRENCY_ID, &alice()),
				148690
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				200000
			);
			assert_eq!(<NativeCurrency as fungible::Inspect<_>>::balance(&alice()), 148690);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				148690
			);

// Test for Inspect::reducible_balance. No locks or reserves
// With Keep alive
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					NATIVE_CURRENCY_ID,
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				148688
			);
			assert_eq!(
				<NativeCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				148688
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				148688
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					X_TOKEN_ID,
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				200000
			);

// Test for Inspect::reducible_balance. No locks or reserves
// without Keep alive.
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					NATIVE_CURRENCY_ID,
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				148690
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					X_TOKEN_ID,
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				200000
			);
			assert_eq!(
				<NativeCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				148690
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				148690
			);

// Set some locks
			assert_ok!(Currencies::set_lock(ID_1, NATIVE_CURRENCY_ID, &alice(), 1000));
			assert_ok!(Currencies::set_lock(ID_1, X_TOKEN_ID, &alice(), 1000));

// Test Inspect::reducible_balance with locks
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					NATIVE_CURRENCY_ID,
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				147690
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					X_TOKEN_ID,
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				199000
			);
			assert_eq!(
				<NativeCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				147690
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Preserve,
					Fortitude::Polite
				),
				147690
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					NATIVE_CURRENCY_ID,
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				147690
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::reducible_balance(
					X_TOKEN_ID,
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				199000
			);
			assert_eq!(
				<NativeCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				147690
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::reducible_balance(
					&alice(),
					Preservation::Expendable,
					Fortitude::Polite
				),
				147690
			);

// Test for Inspect::can_deposit
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(
					NATIVE_CURRENCY_ID,
					&alice(),
					Bounded::max_value(),
					Provenance::Minted
				),
				DepositConsequence::Overflow
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_deposit(
					&alice(),
					Bounded::max_value(),
					Provenance::Minted
				),
				DepositConsequence::Overflow
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(NATIVE_CURRENCY_ID, &bob(), 1, Provenance::Minted),
				DepositConsequence::BelowMinimum
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_deposit(&bob(), 1, Provenance::Minted),
				DepositConsequence::BelowMinimum
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(
					NATIVE_CURRENCY_ID,
					&alice(),
					100,
					Provenance::Minted
				),
				DepositConsequence::Success
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_deposit(&alice(), 100, Provenance::Minted),
				DepositConsequence::Success
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(NATIVE_CURRENCY_ID, &alice(), 0, Provenance::Minted),
				DepositConsequence::Success
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_deposit(&alice(), 0, Provenance::Minted),
				DepositConsequence::Success
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(
					X_TOKEN_ID,
					&alice(),
					Bounded::max_value(),
					Provenance::Minted
				),
				DepositConsequence::Overflow
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_deposit(
					X_TOKEN_ID,
					&alice(),
					Bounded::max_value(),
					Provenance::Minted
				),
				DepositConsequence::Overflow
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(X_TOKEN_ID, &alice(), 100, Provenance::Minted),
				DepositConsequence::Success
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_deposit(X_TOKEN_ID, &alice(), 100, Provenance::Minted),
				DepositConsequence::Success
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_deposit(X_TOKEN_ID, &alice(), 0, Provenance::Minted),
				DepositConsequence::Success
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_deposit(X_TOKEN_ID, &alice(), 0, Provenance::Minted),
				DepositConsequence::Success
			);

// Test Inspect::can_withdraw
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(NATIVE_CURRENCY_ID, &alice(), Bounded::max_value()),
				WithdrawConsequence::Underflow
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_withdraw(&alice(), Bounded::max_value()),
				WithdrawConsequence::Underflow
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(NATIVE_CURRENCY_ID, &alice(), 147690 + 1),
				WithdrawConsequence::Frozen
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_withdraw(&alice(), 147690 + 1),
				WithdrawConsequence::Frozen
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(NATIVE_CURRENCY_ID, &alice(), 100),
				WithdrawConsequence::Success
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_withdraw(&alice(), 100),
				WithdrawConsequence::Success
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(NATIVE_CURRENCY_ID, &alice(), 0),
				WithdrawConsequence::Success
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::can_withdraw(&alice(), 0),
				WithdrawConsequence::Success
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), Bounded::max_value()),
				WithdrawConsequence::Underflow
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), Bounded::max_value()),
				WithdrawConsequence::Underflow
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), 200001),
				WithdrawConsequence::Underflow
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), 200001),
				WithdrawConsequence::Underflow
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), 100),
				WithdrawConsequence::Success
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), 100),
				WithdrawConsequence::Success
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), 0),
				WithdrawConsequence::Success
			);
			assert_eq!(
				<Tokens as fungibles::Inspect<_>>::can_withdraw(X_TOKEN_ID, &alice(), 0),
				WithdrawConsequence::Success
			);

// Test Inspect::asset_exists
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::asset_exists(NATIVE_CURRENCY_ID),
				true
			);
			assert_eq!(<Currencies as fungibles::Inspect<_>>::asset_exists(X_TOKEN_ID), true);
			assert_eq!(<Currencies as fungibles::Inspect<_>>::asset_exists(CurrencyId::ForeignAsset(0)), false);
		});
}

#[test]
fn fungible_mutate_trait_should_work() {
	ExtBuilder::default()
		.balances(vec![
			(alice(), NATIVE_CURRENCY_ID, 100000),
			(alice(), X_TOKEN_ID, 200000),
		])
		.build()
		.execute_with(|| {
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				100000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				100000
			);
			assert_ok!(<Currencies as fungibles::Mutate<_>>::mint_into(
				NATIVE_CURRENCY_ID,
				&alice(),
				1000
			));
			System::assert_last_event(RuntimeEvent::Balances(pallet_balances::Event::Minted {
				who: alice(),
				amount: 1000,
			}));
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				101000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				101000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				200000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				200000
			);
			assert_ok!(<Currencies as fungibles::Mutate<_>>::mint_into(
				X_TOKEN_ID,
				&alice(),
				1000
			));
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::Deposited {
				currency_id: X_TOKEN_ID,
				who: alice(),
				amount: 1000,
			}));
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				201000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				201000
			);

			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 101000);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				101000
			);
			assert_ok!(<AdaptedBasicCurrency as fungible::Mutate<_>>::mint_into(&alice(), 1000));
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 102000);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				102000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				102000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				102000
			);
			assert_ok!(<Currencies as fungibles::Mutate<_>>::burn_from(
				NATIVE_CURRENCY_ID,
				&alice(),
				1000,
				Preservation::Expendable,
				Precision::Exact,
				Fortitude::Force,
			));
			System::assert_last_event(RuntimeEvent::Balances(pallet_balances::Event::Burned {
				who: alice(),
				amount: 1000,
			}));
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				101000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				101000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				201000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				201000
			);
			assert_ok!(<Currencies as fungibles::Mutate<_>>::burn_from(
				X_TOKEN_ID,
				&alice(),
				1000,
				Preservation::Expendable,
				Precision::Exact,
				Fortitude::Force,
			));
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::Withdrawn {
				currency_id: X_TOKEN_ID,
				who: alice(),
				amount: 1000,
			}));
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				200000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				200000
			);


			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 101000);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				101000
			);
			assert_ok!(<AdaptedBasicCurrency as fungible::Mutate<_>>::burn_from(
				&alice(),
				1000,
				Preservation::Expendable,
				Precision::Exact,
				Fortitude::Force,
			));
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 100000);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				100000
			);

// Burn dust if remaining is less than ED.
			assert_eq!(
				<Currencies as fungibles::Mutate<_>>::burn_from(
					NATIVE_CURRENCY_ID,
					&alice(),
					99_999,
					Preservation::Expendable,
				Precision::Exact,
					Fortitude::Force,
				),
				Ok(99_999)
			);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 0);
		});
}

#[test]
fn fungible_mutate_trait_transfer_should_work() {
	ExtBuilder::default()
		.balances(vec![
			(alice(), NATIVE_CURRENCY_ID, 500000),
			(alice(), X_TOKEN_ID, 200000),
		])
		.build()
		.execute_with(|| {
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				500000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &bob()),
				0
			);

			System::reset_events();
			assert_ok!(<Currencies as fungibles::Mutate<_>>::transfer(
				NATIVE_CURRENCY_ID,
				&alice(),
				&bob(),
				10000,
				Preservation::Preserve,
			));
			System::assert_has_event(RuntimeEvent::Balances(pallet_balances::Event::Transfer {
				from: alice(),
				to: bob(),
				amount: 10000,
			}));
			System::assert_has_event(RuntimeEvent::Currencies(crate::Event::Transferred {
				currency_id: NATIVE_CURRENCY_ID,
				from: alice(),
				to: bob(),
				amount: 10000,
			}));

			assert_noop!(
				<Currencies as fungibles::Mutate<_>>::transfer(
					NATIVE_CURRENCY_ID,
					&alice(),
					&bob(),
					489_999,
					Preservation::Preserve,
				),
				TokenError::NotExpendable,
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				490000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &bob()),
				10000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				200000
			);
			assert_eq!(<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &bob()), 0);
			System::reset_events();
			assert_ok!(<Currencies as fungibles::Mutate<_>>::transfer(
				X_TOKEN_ID,
				&alice(),
				&bob(),
				10000,
				Preservation::Preserve,
			));
			System::assert_has_event(RuntimeEvent::Tokens(module_tokens::Event::Transfer {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 10000,
			}));
			System::assert_has_event(RuntimeEvent::Currencies(crate::Event::Transferred {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 10000,
			}));
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				190000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &bob()),
				10000
			);

			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				490000
			);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&bob()), 10000);
			assert_ok!(<AdaptedBasicCurrency as fungible::Mutate<_>>::transfer(
				&alice(),
				&bob(),
				10000,
				Preservation::Preserve,
			));
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				480000
			);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&bob()), 20000);

		});
}

#[test]
fn fungible_unbalanced_trait_should_work() {
	ExtBuilder::default()
		.balances(vec![
			(alice(), NATIVE_CURRENCY_ID, 100000),
			(alice(), X_TOKEN_ID, 200000),
		])
		.build()
		.execute_with(|| {
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				100000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				100000
			);
			assert_ok!(<Currencies as fungibles::Unbalanced<_>>::write_balance(
				NATIVE_CURRENCY_ID,
				&alice(),
				80000
			));

// now, fungible::Unbalanced::write_balance as low-level function, does not use BalanceSet event

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				100000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				80000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				200000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				200000
			);
			assert_ok!(<Currencies as fungibles::Unbalanced<_>>::write_balance(
				X_TOKEN_ID,
				&alice(),
				80000
			));
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::BalanceSet {
				currency_id: X_TOKEN_ID,
				who: alice(),
				free: 80000,
				reserved: 0,
			}));

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				200000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				80000
			);

			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 100000);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()), 80000);
			assert_ok!(<AdaptedBasicCurrency as fungible::Unbalanced<_>>::write_balance(
				&alice(),
				60000
			));
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 100000);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()), 60000);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				100000
			);
			<Currencies as fungibles::Unbalanced<_>>::set_total_issuance(NATIVE_CURRENCY_ID, 60000);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(NATIVE_CURRENCY_ID),
				60000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID),
				200000
			);
			<Currencies as fungibles::Unbalanced<_>>::set_total_issuance(X_TOKEN_ID, 80000);
			assert_eq!(<Currencies as fungibles::Inspect<_>>::total_issuance(X_TOKEN_ID), 80000);
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::TotalIssuanceSet {
				currency_id: X_TOKEN_ID,
				amount: 80000,
			}));

			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 60000);
			<AdaptedBasicCurrency as fungible::Unbalanced<_>>::set_total_issuance(0);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::total_issuance(), 0);

		});
}

#[test]
fn fungible_inspect_hold_and_hold_trait_should_work() {
	ExtBuilder::default()
		.balances(vec![
			(alice(), NATIVE_CURRENCY_ID, 500000),
			(alice(), X_TOKEN_ID, 200000),
			(bob(), NATIVE_CURRENCY_ID, 10000),
			(bob(), X_TOKEN_ID, 10000),
		])
		.build()
		.execute_with(|| {
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				500000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				0
			);

			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::can_hold(NATIVE_CURRENCY_ID, &(), &alice(), 499998),
				true,
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::can_hold(NATIVE_CURRENCY_ID, &(), &alice(), 500001),
				false
			);

			assert_ok!(<Currencies as fungibles::MutateHold<_>>::hold(
				NATIVE_CURRENCY_ID,
				&(),
				&alice(),
				20000
			));
			assert_noop!(
				<Currencies as fungibles::MutateHold<_>>::hold(NATIVE_CURRENCY_ID, &(), &alice(), 500000),
				TokenError::FundsUnavailable,
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				480000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				20000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				200000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &alice()),
				0
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::can_hold(X_TOKEN_ID, &(), &alice(), 200000),
				true
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::can_hold(X_TOKEN_ID, &(), &alice(), 200001),
				false
			);
			assert_ok!(<Currencies as fungibles::MutateHold<_>>::hold(
				X_TOKEN_ID,
				&(),
				&alice(),
				20000
			));
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::Reserved {
				currency_id: X_TOKEN_ID,
				who: alice(),
				amount: 20000,
			}));

			assert_noop!(
				<Currencies as fungibles::MutateHold<_>>::hold(X_TOKEN_ID, &(), &alice(), 200000),
				DispatchError::Module(ModuleError {
					index: 2,
					error: [0, 0, 0, 0],
					message: Some("BalanceTooLow",),
				},)
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				180000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &alice()),
				20000
			);

			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				480000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &alice()),
				20000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::can_hold(&(), &alice(), 20000),
				true
			);
			assert_ok!(<AdaptedBasicCurrency as fungible::MutateHold<_>>::hold(
				&(),
				&alice(),
				20000
			));
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				460000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &alice()),
				40000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				460000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				40000
			);
			assert_eq!(
				<Currencies as fungibles::MutateHold<_>>::release(
					NATIVE_CURRENCY_ID,
					&(),
					&alice(),
					10000,
					Precision::BestEffort,
				),
				Ok(10000)
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				470000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				30000
			);
			assert_noop!(
				<Currencies as fungibles::MutateHold<_>>::release(
					NATIVE_CURRENCY_ID,
					&(),
					&alice(),
					50000,
					Precision::Exact,
				),
				TokenError::FundsUnavailable,
			);
			assert_eq!(
				<Currencies as fungibles::MutateHold<_>>::release(
					NATIVE_CURRENCY_ID,
					&(),
					&alice(),
					50000,
					Precision::BestEffort,
				),
				Ok(30000)
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				0
			);
			assert_ok!(<Currencies as fungibles::MutateHold<_>>::hold(
				NATIVE_CURRENCY_ID,
				&(),
				&alice(),
				30000
			));

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				180000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &alice()),
				20000
			);
			assert_eq!(
				<Currencies as fungibles::MutateHold<_>>::release(
					X_TOKEN_ID,
					&(),
					&alice(),
					10000,
					Precision::BestEffort,
				),
				Ok(10000)
			);
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::Unreserved {
				currency_id: X_TOKEN_ID,
				who: alice(),
				amount: 10000,
			}));

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				190000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &alice()),
				10000
			);
			assert_noop!(
				<Currencies as fungibles::MutateHold<_>>::release(X_TOKEN_ID, &(), &alice(), 100000, Precision::Exact,),
				DispatchError::Module(ModuleError {
					index: 2,
					error: [0, 0, 0, 0],
					message: Some("BalanceTooLow")
				})
			);
			assert_eq!(
				<Currencies as fungibles::MutateHold<_>>::release(
					X_TOKEN_ID,
					&(),
					&alice(),
					100000,
					Precision::BestEffort,
				),
				Ok(10000)
			);
			assert_ok!(<Currencies as fungibles::MutateHold<_>>::hold(
				X_TOKEN_ID,
				&(),
				&alice(),
				10000
			));

			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				470000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &alice()),
				30000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::MutateHold<_>>::release(&(), &alice(), 10000, Precision::BestEffort,),
				Ok(10000)
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				480000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &alice()),
				20000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				480000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				20000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &bob()),
				10000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &bob()),
				0
			);
			assert_eq!(
				<Currencies as fungibles::MutateHold<_>>::transfer_on_hold(
					NATIVE_CURRENCY_ID,
					&(),
					&alice(),
					&bob(),
					2000,
					Precision::Exact,
					Restriction::OnHold,
					Fortitude::Polite,
				),
				Ok(2000)
			);
			assert_noop!(
				<Currencies as fungibles::MutateHold<_>>::transfer_on_hold(
					NATIVE_CURRENCY_ID,
					&(),
					&alice(),
					&bob(),
					200000,
					Precision::Exact,
					Restriction::OnHold,
					Fortitude::Polite,
				),
				TokenError::Frozen,
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &alice()),
				480000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &alice()),
				18000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(NATIVE_CURRENCY_ID, &bob()),
				10000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(NATIVE_CURRENCY_ID, &(), &bob()),
				2000
			);

			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				190000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &alice()),
				10000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &bob()),
				10000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &bob()),
				0
			);
			assert_eq!(
				<Currencies as fungibles::MutateHold<_>>::transfer_on_hold(
					X_TOKEN_ID,
					&(),
					&alice(),
					&bob(),
					2000,
					Precision::Exact,
					Restriction::OnHold,
					Fortitude::Polite,
				),
				Ok(2000)
			);
			System::assert_last_event(RuntimeEvent::Tokens(module_tokens::Event::ReserveRepatriated {
				currency_id: X_TOKEN_ID,
				from: alice(),
				to: bob(),
				amount: 2000,
				status: BalanceStatus::Reserved,
			}));

			assert_noop!(
				<Currencies as fungibles::MutateHold<_>>::transfer_on_hold(
					X_TOKEN_ID,
					&(),
					&alice(),
					&bob(),
					200000,
					Precision::Exact,
					Restriction::OnHold,
					Fortitude::Polite,
				),
				DispatchError::Module(ModuleError {
					index: 2,
					error: [0, 0, 0, 0],
					message: Some("BalanceTooLow")
				})
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &alice()),
				190000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &alice()),
				8000
			);
			assert_eq!(
				<Currencies as fungibles::Inspect<_>>::balance(X_TOKEN_ID, &bob()),
				10000
			);
			assert_eq!(
				<Currencies as fungibles::InspectHold<_>>::balance_on_hold(X_TOKEN_ID, &(), &bob()),
				2000
			);

			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				480000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &alice()),
				18000
			);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&bob()), 10000);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &bob()),
				2000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::MutateHold<_>>::transfer_on_hold(
					&(),
					&alice(),
					&bob(),
					2000,
					Precision::Exact,
					Restriction::OnHold,
					Fortitude::Polite,
				),
				Ok(2000)
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&alice()),
				480000
			);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &alice()),
				16000
			);
			assert_eq!(<AdaptedBasicCurrency as fungible::Inspect<_>>::balance(&bob()), 10000);
			assert_eq!(
				<AdaptedBasicCurrency as fungible::InspectHold<_>>::balance_on_hold(&(), &bob()),
				4000
			);







		});
}

#[test]
fn sweep_dust_tokens_works() {
	ExtBuilder::default().build().execute_with(|| {
		module_tokens::Accounts::<Runtime>::insert(
			bob(),
			X_TOKEN_ID,
			module_tokens::AccountData {
				free: 1,
				frozen: 0,
				reserved: 0,
			},
		);
		module_tokens::Accounts::<Runtime>::insert(
			eva(),
			X_TOKEN_ID,
			module_tokens::AccountData {
				free: 2,
				frozen: 0,
				reserved: 0,
			},
		);
		module_tokens::Accounts::<Runtime>::insert(
			alice(),
			X_TOKEN_ID,
			module_tokens::AccountData {
				free: 0,
				frozen: 1,
				reserved: 0,
			},
		);
		module_tokens::Accounts::<Runtime>::insert(
			DustAccount::get(),
			X_TOKEN_ID,
			module_tokens::AccountData {
				free: 100,
				frozen: 0,
				reserved: 0,
			},
		);
		module_tokens::TotalIssuance::<Runtime>::insert(X_TOKEN_ID, 104);

		let accounts = vec![bob(), eva(), alice()];

		assert_noop!(
			Currencies::sweep_dust(RuntimeOrigin::signed(bob()), X_TOKEN_ID, accounts.clone()),
			DispatchError::BadOrigin
		);

		assert_ok!(Currencies::sweep_dust(
			RuntimeOrigin::signed(CouncilAccount::get()),
			X_TOKEN_ID,
			accounts
		));
		System::assert_last_event(RuntimeEvent::Currencies(crate::Event::DustSwept {
			currency_id: X_TOKEN_ID,
			who: bob(),
			amount: 1,
		}));

// bob's account is gone
		assert_eq!(module_tokens::Accounts::<Runtime>::contains_key(bob(), X_TOKEN_ID), false);
		assert_eq!(Currencies::free_balance(X_TOKEN_ID, &bob()), 0);

// eva's account remains, not below ED
		assert_eq!(Currencies::free_balance(X_TOKEN_ID, &eva()), 2);

// Dust transferred to dust receiver
		assert_eq!(Currencies::free_balance(X_TOKEN_ID, &DustAccount::get()), 101);
// Total issuance remains the same
		assert_eq!(Currencies::total_issuance(X_TOKEN_ID), 104);
	});
}

#[test]
fn sweep_dust_native_currency_works() {
	use frame_support::traits::StoredMap;
	ExtBuilder::default().build().execute_with(|| {
		assert_ok!(<Runtime as pallet_balances::Config>::AccountStore::insert(
			&bob(),
			pallet_balances::AccountData {
				free: 1,
				reserved: 0,
				frozen: 0,
				flags: Default::default(),
			},
		));

// TODO: seems the insert directly does not work now, it's probably because of the new machanism of
// provider and consumer: https://github.com/paritytech/substrate/blob/569aae5341ea0c1d10426fa1ec13a36c0b64393b/frame/system/src/lib.rs#L1692
// consider deposit_creating alive account, then decrease the ED to fix this test!
		assert_eq!(
			<Runtime as pallet_balances::Config>::AccountStore::get(&bob()),
			Default::default()
		);

// assert_ok!(<Runtime as pallet_balances::Config>::AccountStore::insert(
// 	&eva(),
// 	pallet_balances::AccountData {
// 		free: 2,
// 		reserved: 0,
// 		frozen: 0,
// 		flags: Default::default(),
// 	},
// ));
// assert_ok!(<Runtime as pallet_balances::Config>::AccountStore::insert(
// 	&alice(),
// 	pallet_balances::AccountData {
// 		free: 0,
// 		reserved: 0,
// 		frozen: 2,
// 		flags: Default::default(),
// 	},
// ));
// assert_ok!(<Runtime as pallet_balances::Config>::AccountStore::insert(
// 	&DustAccount::get(),
// 	pallet_balances::AccountData {
// 		free: 100,
// 		reserved: 0,
// 		frozen: 0,
// 		flags: Default::default(),
// 	},
// ));
// pallet_balances::TotalIssuance::<Runtime>::put(104);

// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &bob()), 1);
// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &eva()), 2);
// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &alice()), 0);
// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &DustAccount::get()), 100);

// let accounts = vec![bob(), eva(), alice()];

// assert_noop!(
// 	Currencies::sweep_dust(RuntimeOrigin::signed(bob()), NATIVE_CURRENCY_ID,
// accounts.clone()), 	DispatchError::BadOrigin
// );

// assert_ok!(Currencies::sweep_dust(
// 	RuntimeOrigin::signed(CouncilAccount::get()),
// 	NATIVE_CURRENCY_ID,
// 	accounts
// ));
// System::assert_last_event(RuntimeEvent::Currencies(crate::Event::DustSwept {
// 	currency_id: NATIVE_CURRENCY_ID,
// 	who: bob(),
// 	amount: 1,
// }));

// // bob's account is gone
// assert_eq!(System::account_exists(&bob()), false);
// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &bob()), 0);

// // eva's account remains, not below ED
// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &eva()), 2);

// // Dust transferred to dust receiver
// assert_eq!(Currencies::free_balance(NATIVE_CURRENCY_ID, &DustAccount::get()), 101);
// // Total issuance remains the same
// assert_eq!(Currencies::total_issuance(NATIVE_CURRENCY_ID), 104);
	});
}
