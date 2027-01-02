// بِسْمِ اللَّهِ الرَّحْمَنِ الرَّحِيم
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

#![cfg_attr(not(feature = "std"), no_std)]
#![allow(warnings)]
#![allow(deprecated)]
#![allow(unused_imports)]
#![allow(unused_variables)]

pub use self::pallet::*;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;
pub mod weights;
pub use weights::*;

#[cfg(test)]
mod mock;

#[allow(unused_variables)]
#[allow(clippy::large_enum_variant)]
#[frame_support::pallet]
pub mod pallet {
	use frame_support::{dispatch::DispatchResult, pallet_prelude::*, traits::StorageVersion};
	use frame_system::pallet_prelude::*;
	use module_bridge_traits::{DomainID, FeeHandler};
	use sp_std::boxed::Box;
	use xcm::latest::{Asset, AssetId};

	const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

	/// Mapping fungible asset id to corresponding fee amount
	#[pallet::storage]
	#[pallet::getter(fn asset_fees)]
	pub type AssetFees<T: Config> = StorageMap<_, Twox64Concat, (DomainID, AssetId), u128>;

	pub trait WeightInfo {
		fn set_fee() -> Weight;
	}

	#[pallet::pallet]
	#[pallet::storage_version(STORAGE_VERSION)]
	pub struct Pallet<T>(_);

	#[pallet::config]
	pub trait Config: frame_system::Config + module_bridge_access_segregator::Config {
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

		/// Current pallet index defined in runtime
		type PalletIndex: Get<u8>;

		/// Type representing the weight of this pallet
		type WeightInfo: WeightInfo;
	}

	#[pallet::event]
	#[pallet::generate_deposit(pub (super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// Fee set for a specific asset
		/// args: [domain, asset, amount]
		FeeSet { domain: DomainID, asset: AssetId, amount: u128 },
	}

	#[pallet::error]
	pub enum Error<T> {
		/// Function unimplemented
		Unimplemented,
		/// Account has not gained access permission
		AccessDenied,
	}

	#[pallet::call]
	impl<T: Config> Pallet<T> {
		/// Set bridge fee for a specific asset
		#[pallet::call_index(0)]
		#[pallet::weight(<T as Config>::WeightInfo::set_fee())]
		pub fn set_fee(origin: OriginFor<T>, domain: DomainID, asset: Box<AssetId>, amount: u128) -> DispatchResult {
			let asset: AssetId = *asset;
			ensure!(
				<module_bridge_access_segregator::pallet::Pallet<T>>::has_access(
					<T as Config>::PalletIndex::get(),
					b"set_fee".to_vec(),
					origin
				),
				Error::<T>::AccessDenied
			);

			// Update asset fee
			AssetFees::<T>::insert((domain, &asset), amount);

			// Emit FeeSet event
			Self::deposit_event(Event::FeeSet { domain, asset, amount });
			Ok(())
		}
	}

	impl<T: Config> FeeHandler for Pallet<T> {
		fn get_fee(domain: DomainID, asset: Asset) -> Option<u128> {
			AssetFees::<T>::get((domain, &asset.id))
		}
	}

	#[cfg(test)]
	mod test {
		use crate as basic_fee_handler;
		use crate::{AssetFees, Event as BasicFeeHandlerEvent};
		use basic_fee_handler::mock::{
			assert_events, new_test_ext, AccessSegregator, BasicFeeHandler, FeeHandlerPalletIndex,
			RuntimeEvent as Event, RuntimeOrigin as Origin, Test, ALICE,
		};
		use frame_support::{assert_noop, assert_ok};
		use module_bridge_traits::DomainID;
		use sp_std::boxed::Box;
		use xcm::latest::prelude::*;

		#[test]
		fn set_get_fee() {
			new_test_ext().execute_with(|| {
				let dest_domain_id: DomainID = 0;
				let another_dest_domain_id: DomainID = 1;
				let asset_id_a = AssetId(Location::new(1, Here));
				let amount_a = 100u128;

				let asset_id_b = AssetId(Location::new(2, Here));
				let amount_b = 101u128;

				// set fee 100 with assetId asset_id_a.clone() for one domain
				assert_ok!(BasicFeeHandler::set_fee(Origin::root(), dest_domain_id, Box::new(asset_id_a.clone()), amount_a));
				// set fee 200 with assetId asset_id_a.clone() for another domain
				assert_ok!(BasicFeeHandler::set_fee(
					Origin::root(),
					another_dest_domain_id,
					Box::new(asset_id_a.clone()),
					amount_a * 2
				));
				assert_eq!(AssetFees::<Test>::get((dest_domain_id, asset_id_a.clone())).unwrap(), amount_a);
				assert_eq!(AssetFees::<Test>::get((another_dest_domain_id, asset_id_a.clone())).unwrap(), amount_a * 2);

				// set fee 101 with assetId asset_id_b.clone()
				assert_ok!(BasicFeeHandler::set_fee(Origin::root(), dest_domain_id, Box::new(asset_id_b.clone()), amount_b));
				assert_eq!(AssetFees::<Test>::get((dest_domain_id, asset_id_b.clone())).unwrap(), amount_b);

				// fee of asset_id_a.clone() should not be equal to amount_b
				assert_ne!(AssetFees::<Test>::get((dest_domain_id, asset_id_a.clone())).unwrap(), amount_b);

				// fee of asset_id_b.clone() should not be equal to amount_a
				assert_ne!(AssetFees::<Test>::get((dest_domain_id, asset_id_b.clone())).unwrap(), amount_a);

				// permission test: unauthorized account should not be able to set fee
				let unauthorized_account = Origin::from(Some(ALICE));
				assert_noop!(
					BasicFeeHandler::set_fee(unauthorized_account, dest_domain_id, Box::new(asset_id_a.clone()), amount_a),
					basic_fee_handler::Error::<Test>::AccessDenied
				);

				assert_events(vec![
					Event::BasicFeeHandler(BasicFeeHandlerEvent::FeeSet {
						domain: dest_domain_id,
						asset: asset_id_a.clone(),
						amount: amount_a,
					}),
					Event::BasicFeeHandler(BasicFeeHandlerEvent::FeeSet {
						domain: another_dest_domain_id,
						asset: asset_id_a.clone(),
						amount: amount_a * 2,
					}),
					Event::BasicFeeHandler(BasicFeeHandlerEvent::FeeSet {
						domain: dest_domain_id,
						asset: asset_id_b.clone(),
						amount: amount_b,
					}),
				]);
			})
		}

		#[test]
		fn access_control() {
			new_test_ext().execute_with(|| {
				let dest_domain_id: DomainID = 0;
				let asset_id = AssetId(Location::new(0, Here));

				assert_ok!(BasicFeeHandler::set_fee(Origin::root(), dest_domain_id, Box::new(asset_id.clone()), 100),);
				assert_noop!(
					BasicFeeHandler::set_fee(Some(ALICE).into(), dest_domain_id, Box::new(asset_id.clone()), 200),
					basic_fee_handler::Error::<Test>::AccessDenied
				);
				// (FeeHandlerPalletIndex:get(), b"set_fee") indicates extrinsic: `set_fee` of this
				// pallet
				assert!(!AccessSegregator::has_access(
					FeeHandlerPalletIndex::get(),
					b"set_fee".to_vec(),
					Some(ALICE).into()
				));
				assert_ok!(AccessSegregator::grant_access(
					Origin::root(),
					FeeHandlerPalletIndex::get(),
					b"set_fee".to_vec(),
					ALICE
				));
				assert!(AccessSegregator::has_access(
					FeeHandlerPalletIndex::get(),
					b"set_fee".to_vec(),
					Some(ALICE).into()
				));
				assert_ok!(BasicFeeHandler::set_fee(Some(ALICE).into(), dest_domain_id, Box::new(asset_id.clone()), 200),);
				assert_eq!(AssetFees::<Test>::get((dest_domain_id, asset_id.clone())).unwrap(), 200);
			})
		}
	}
}
