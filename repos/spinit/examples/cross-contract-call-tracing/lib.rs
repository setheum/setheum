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

#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[sheyth::contract]
mod contract {
    use sheyth::{
        env::{
            call::{build_call, ExecutionInput, Selector},
            DefaultEnvironment,
        },
        H160, U256,
    };

    #[sheyth(storage)]
    pub struct CrossCallingContract;

    impl CrossCallingContract {
        #[sheyth(constructor)]
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self {}
        }

        #[sheyth(message)]
        pub fn outer_call(&self, next_callee: H160, next_next_callee: H160, arg: u32) -> u32 {
            build_call::<DefaultEnvironment>()
                .call(next_callee)
                .transferred_value(U256::zero())
                .exec_input(
                    ExecutionInput::new(Selector::new(sheyth::selector_bytes!("middle_call")))
                        .push_arg(next_next_callee)
                        .push_arg(arg),
                )
                .returns::<u32>()
                .invoke()
        }

        #[sheyth(message)]
        pub fn middle_call(&self, next_callee: H160, arg: u32) -> u32 {
            build_call::<DefaultEnvironment>()
                .call(next_callee)
                .transferred_value(U256::zero())
                .exec_input(
                    ExecutionInput::new(Selector::new(sheyth::selector_bytes!("inner_call")))
                        .push_arg(arg),
                )
                .returns::<u32>()
                .invoke()
        }

        #[sheyth(message)]
        pub fn inner_call(&self, arg: u32) -> u32 {
            match arg % 2 {
                0 => arg.checked_div(2).unwrap(),
                _ => 3_u32.saturating_mul(arg).saturating_add(1),
            }
        }
    }
}

// TODO: Deprecated due to `pallet-revive`. There is no `debug_message`.
//
// #[cfg(test)]
// mod tests {
//     use std::{cell::RefCell, error::Error};

//     use spinit::{
//         pallet_revive_debugging::{TracingExt, TracingExtT},
//         session::{contract_transcode::Value, Session, NO_ARGS, NO_ENDOWMENT},
//     };
//     use sheyth::{storage::traits::Storable, H160};

//     #[spinit::contract_bundle_provider]
//     enum BundleProvider {}

//     thread_local! {
//         static OUTER_ADDRESS:  RefCell<Option<H160>> = RefCell::new(None);
//         static MIDDLE_ADDRESS:  RefCell<Option<H160>> = RefCell::new(None);
//         static INNER_ADDRESS:  RefCell<Option<H160>> = RefCell::new(None);
//     }

//     struct TestDebugger;
//     impl TracingExtT for TestDebugger {
//         fn after_call(
//             &self,
//             contract_address: Vec<u8>,
//             is_call: bool,
//             input_data: Vec<u8>,
//             result: Vec<u8>,
//         ) {
//             let contract_address = H160::decode(&mut contract_address.as_slice())
//                 .expect("Failed to decode contract address");
//             let transcoder = BundleProvider::local().unwrap().transcoder;

//             let data_decoded = if is_call {
//                 transcoder.decode_contract_message(&mut input_data.as_slice())
//             } else {
//                 transcoder.decode_contract_constructor(&mut input_data.as_slice())
//             }
//             .unwrap();

//             let return_decoded = if is_call {
//                 let call_name = if contract_address
//                     == OUTER_ADDRESS.with(|a| a.borrow().clone().unwrap())
//                 {
//                     "outer_call"
//                 } else if contract_address == MIDDLE_ADDRESS.with(|a| a.borrow().clone().unwrap()) {
//                     "middle_call"
//                 } else if contract_address == INNER_ADDRESS.with(|a| a.borrow().clone().unwrap()) {
//                     "inner_call"
//                 } else {
//                     panic!("Unexpected contract address")
//                 };

//                 transcoder
//                     .decode_message_return(call_name, &mut result.as_slice())
//                     .unwrap()
//             } else {
//                 Value::Unit
//             };

//             println!(
//                 "Contract at address `{contract_address}` has been called with data: \
//                     \n    {data_decoded}\nand returned:\n    {return_decoded}\n"
//             )
//         }
//     }

//     #[spinit::test]
//     fn test(mut session: Session) -> Result<(), Box<dyn Error>> {
//         session.set_storage_deposit_limit(1_000_000);

//         let outer_address = session.deploy_bundle(
//             BundleProvider::local()?,
//             "new",
//             NO_ARGS,
//             Some([1; 32]),
//             NO_ENDOWMENT,
//         )?;
//         OUTER_ADDRESS.with(|a| *a.borrow_mut() = Some(outer_address.clone()));
//         let middle_address = session.deploy_bundle(
//             BundleProvider::local()?,
//             "new",
//             NO_ARGS,
//             Some([2; 32]),
//             NO_ENDOWMENT,
//         )?;
//         MIDDLE_ADDRESS.with(|a| *a.borrow_mut() = Some(middle_address.clone()));
//         let inner_address = session.deploy_bundle(
//             BundleProvider::local()?,
//             "new",
//             NO_ARGS,
//             Some([3; 32]),
//             NO_ENDOWMENT,
//         )?;
//         INNER_ADDRESS.with(|a| *a.borrow_mut() = Some(inner_address.clone()));

//         let value: u32 = session.call_with_address(
//             outer_address,
//             "outer_call",
//             &[
//                 format!("{:?}", middle_address),
//                 format!("{:?}", inner_address),
//                 "7".to_string(),
//             ],
//             NO_ENDOWMENT,
//         )??;

//         assert_eq!(value, 22);

//         Ok(())
//     }
// }
