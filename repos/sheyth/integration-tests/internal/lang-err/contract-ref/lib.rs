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
mod contract_ref {
    use integration_flipper::FlipperRef;

    #[sheyth(storage)]
    pub struct ContractRef {
        flipper: FlipperRef,
    }

    impl ContractRef {
        #[sheyth(constructor)]
        pub fn new(version: u32, flipper_code_hash: Hash) -> Self {
            let salt = version.to_le_bytes();
            let flipper = FlipperRef::new_default()
                .endowment(0)
                .code_hash(flipper_code_hash)
                .salt_bytes(salt)
                .instantiate();

            Self { flipper }
        }

        #[sheyth(constructor)]
        pub fn try_new(version: u32, flipper_code_hash: Hash, succeed: bool) -> Self {
            let salt = version.to_le_bytes();
            let flipper = FlipperRef::try_new(succeed)
                .endowment(0)
                .code_hash(flipper_code_hash)
                .salt_bytes(salt)
                .instantiate()
                .unwrap_or_else(|error| {
                    panic!(
                        "Received an error from the Flipper constructor while instantiating \
                         Flipper {error:?}"
                    )
                });

            Self { flipper }
        }

        #[sheyth(message)]
        pub fn flip(&mut self) {
            self.flipper.flip();
        }

        #[sheyth(message)]
        pub fn flip_check(&mut self) {
            self.flipper
                .try_flip()
                .expect("The sheyth! codegen should've produced a valid call.");
        }

        #[sheyth(message)]
        pub fn get(&mut self) -> bool {
            self.flipper.get()
        }

        #[sheyth(message)]
        pub fn get_check(&mut self) -> bool {
            self.flipper
                .try_get()
                .expect("The sheyth! codegen should've produced a valid call.")
        }
    }

    #[cfg(all(test, feature = "e2e-tests"))]
    mod e2e_tests {
        use super::*;
        use sheyth_e2e::ContractsBackend;

        type E2EResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

        #[sheyth_e2e::test]
        async fn e2e_ref_can_flip_correctly<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let flipper_hash = client
                .upload("integration_flipper", &sheyth_e2e::alice())
                .submit()
                .await
                .expect("uploading `flipper` failed")
                .code_hash;

            let mut constructor = ContractRefRef::new(0, flipper_hash);
            let contract_ref = client
                .instantiate("contract_ref", &sheyth_e2e::alice(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract_ref.call_builder::<ContractRef>();

            let get_check = call_builder.get_check();
            let get_call_result =
                client.call(&sheyth_e2e::alice(), &get_check).dry_run().await?;

            let initial_value = get_call_result.return_value();

            let flip_check = call_builder.flip_check();
            let flip_call_result = client
                .call(&sheyth_e2e::alice(), &flip_check)
                .submit()
                .await
                .expect("Calling `flip` failed");
            assert!(
                flip_call_result.message_result().is_ok(),
                "Messages now return a `Result`, which should be `Ok` here."
            );

            let get_call_result =
                client.call(&sheyth_e2e::alice(), &get_check).dry_run().await?;
            let flipped_value = get_call_result.return_value();
            assert!(flipped_value != initial_value);

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_fallible_ref_can_be_instantiated<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let flipper_hash = client
                .upload("integration_flipper", &sheyth_e2e::bob())
                .submit()
                .await
                .expect("uploading `flipper` failed")
                .code_hash;

            let succeed = true;
            let mut constructor = ContractRefRef::try_new(0, flipper_hash, succeed);
            let contract_ref = client
                .instantiate("contract_ref", &sheyth_e2e::bob(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract_ref.call_builder::<ContractRef>();

            let get_check = call_builder.get_check();
            let get_call_result =
                client.call(&sheyth_e2e::bob(), &get_check).dry_run().await?;
            let initial_value = get_call_result.return_value();

            assert!(initial_value);

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_fallible_ref_fails_to_be_instantiated<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let flipper_hash = client
                .upload("integration_flipper", &sheyth_e2e::charlie())
                .submit()
                .await
                .expect("uploading `flipper` failed")
                .code_hash;

            let succeed = false;
            let mut constructor = ContractRefRef::try_new(0, flipper_hash, succeed);
            let instantiate_result = client
                .instantiate("contract_ref", &sheyth_e2e::charlie(), &mut constructor)
                .submit()
                .await;

            assert!(
                instantiate_result.is_err(),
                "Call execution should've failed, but didn't."
            );

            let contains_err_msg = match instantiate_result.unwrap_err() {
                sheyth_e2e::Error::InstantiateDryRun(dry_run) => {
                    dry_run.debug_message.contains(
                        "Received an error from the Flipper constructor while instantiating Flipper FlipperError"
                    )
                }
                _ => false,
            };
            assert!(
                contains_err_msg,
                "Call execution failed for an unexpected reason."
            );

            Ok(())
        }
    }
}
