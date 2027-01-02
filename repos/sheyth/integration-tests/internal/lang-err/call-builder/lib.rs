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
mod call_builder {
    use constructors_return_value::ConstructorsReturnValueRef;
    use sheyth::env::{
        call::{
            build_call,
            ExecutionInput,
            Selector,
        },
        DefaultEnvironment,
    };

    #[sheyth(storage)]
    #[derive(Default)]
    pub struct CallBuilderTest {}

    impl CallBuilderTest {
        #[sheyth(constructor)]
        pub fn new() -> Self {
            Default::default()
        }

        /// Call a contract using the `CallBuilder`.
        ///
        /// Since we can't use the `CallBuilder` in a test environment directly we need
        /// this wrapper to test things like crafting calls with invalid
        /// selectors.
        ///
        /// We also wrap the output in an `Option` since we can't return a `Result`
        /// directly from a contract message without erroring out ourselves.
        #[sheyth(message)]
        pub fn call(
            &mut self,
            address: AccountId,
            selector: [u8; 4],
        ) -> Option<sheyth::LangError> {
            let result = build_call::<DefaultEnvironment>()
                .call(address)
                .exec_input(ExecutionInput::new(Selector::new(selector)))
                .returns::<()>()
                .try_invoke()
                .expect("Error from the Contracts pallet.");

            match result {
                Ok(_) => None,
                Err(e @ sheyth::LangError::CouldNotReadInput) => Some(e),
                Err(_) => {
                    unimplemented!("No other `LangError` variants exist at the moment.")
                }
            }
        }

        /// Call a contract using the `CallBuilder`.
        ///
        /// Since we can't use the `CallBuilder` in a test environment directly we need
        /// this wrapper to test things like crafting calls with invalid
        /// selectors.
        ///
        /// This message does not allow the caller to handle any `LangErrors`, for that
        /// use the `call` message instead.
        #[sheyth(message)]
        pub fn invoke(&mut self, address: AccountId, selector: [u8; 4]) {
            use sheyth::env::call::build_call;

            build_call::<DefaultEnvironment>()
                .call(address)
                .exec_input(ExecutionInput::new(Selector::new(selector)))
                .returns::<()>()
                .invoke()
        }

        /// Instantiate a contract using the `CreateBuilder`.
        ///
        /// Since we can't use the `CreateBuilder` in a test environment directly we need
        /// this wrapper to test things like crafting calls with invalid
        /// selectors.
        ///
        /// We also wrap the output in an `Option` since we can't return a `Result`
        /// directly from a contract message without erroring out ourselves.
        #[sheyth(message)]
        pub fn call_instantiate(
            &mut self,
            code_hash: Hash,
            selector: [u8; 4],
            init_value: bool,
        ) -> Option<sheyth::LangError> {
            let mut params = ConstructorsReturnValueRef::new(init_value)
                .code_hash(code_hash)
                .endowment(0)
                .salt_bytes(&[0xDE, 0xAD, 0xBE, 0xEF])
                .params();

            params.update_selector(Selector::new(selector));

            let result = params
                .try_instantiate()
                .expect("Error from the Contracts pallet.");

            match result {
                Ok(_) => None,
                Err(e @ sheyth::LangError::CouldNotReadInput) => Some(e),
                Err(_) => {
                    unimplemented!("No other `LangError` variants exist at the moment.")
                }
            }
        }

        /// Attempt to instantiate a contract using the `CreateBuilder`.
        ///
        /// Since we can't use the `CreateBuilder` in a test environment directly we need
        /// this wrapper to test things like crafting calls with invalid
        /// selectors.
        ///
        /// We also wrap the output in an `Option` since we can't return a `Result`
        /// directly from a contract message without erroring out ourselves.
        #[sheyth(message)]
        pub fn call_instantiate_fallible(
            &mut self,
            code_hash: Hash,
            selector: [u8; 4],
            init_value: bool,
        ) -> Option<
            Result<
                Result<AccountId, constructors_return_value::ConstructorError>,
                sheyth::LangError,
            >,
        > {
            let mut params = ConstructorsReturnValueRef::try_new(init_value)
                .code_hash(code_hash)
                .endowment(0)
                .salt_bytes(&[0xDE, 0xAD, 0xBE, 0xEF])
                .params();

            params.update_selector(Selector::new(selector));

            let lang_result = params
                .try_instantiate()
                .expect("Error from the Contracts pallet.");

            Some(lang_result.map(|contract_result| {
                contract_result.map(|inner| sheyth::ToAccountId::to_account_id(&inner))
            }))
        }
    }

    #[cfg(all(test, feature = "e2e-tests"))]
    mod e2e_tests {
        use super::*;
        use sheyth_e2e::{
            ChainBackend,
            ContractsBackend,
        };
        use integration_flipper::{
            Flipper,
            FlipperRef,
        };

        type E2EResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

        #[sheyth_e2e::test]
        async fn e2e_invalid_message_selector_can_be_handled<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::alice(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let mut flipper_constructor = FlipperRef::new_default();
            let flipper = client
                .instantiate("integration_flipper", &origin, &mut flipper_constructor)
                .submit()
                .await
                .expect("instantiate `flipper` failed");
            let flipper_call = flipper.call_builder::<Flipper>();

            let flipper_get = flipper_call.get();
            let get_call_result = client.call(&origin, &flipper_get).dry_run().await?;
            let initial_value = get_call_result.return_value();

            let selector = sheyth::selector_bytes!("invalid_selector");
            let call = call_builder.call(flipper.account_id, selector);
            let call_result = client
                .call(&origin, &call)
                .submit()
                .await
                .expect("Calling `call_builder::call` failed");

            let flipper_result = call_result.return_value();

            assert!(matches!(
                flipper_result,
                Some(sheyth::LangError::CouldNotReadInput)
            ));

            let flipper_get = flipper_call.get();
            let get_call_result = client.call(&origin, &flipper_get).dry_run().await?;
            let flipped_value = get_call_result.return_value();
            assert!(flipped_value == initial_value);

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_invalid_message_selector_panics_on_invoke<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let mut flipper_constructor = FlipperRef::new_default();
            let flipper = client
                .instantiate("integration_flipper", &origin, &mut flipper_constructor)
                .submit()
                .await
                .expect("instantiate `flipper` failed");

            // Since `LangError`s can't be handled by the `CallBuilder::invoke()` method
            // we expect this to panic.
            let invalid_selector = [0x00, 0x00, 0x00, 0x00];
            let call = call_builder.invoke(flipper.account_id, invalid_selector);
            let call_result = client.call(&origin, &call).dry_run().await;

            if let Err(sheyth_e2e::Error::CallDryRun(dry_run)) = call_result {
                assert!(
                    dry_run
                        .debug_message
                        .contains("Cross-contract call failed with CouldNotReadInput"),
                    "Call execution failed for an unexpected reason."
                );
            } else {
                panic!("Call execution should've failed, but didn't.");
            }

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_works_with_valid_selector<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("new");
            let init_value = true;
            let call = call_builder.call_instantiate(code_hash, selector, init_value);
            let call_result = client
                .call(&origin, &call)
                .submit()
                .await
                .expect("Client failed to call `call_builder::call_instantiate`.")
                .return_value();

            assert!(
                call_result.is_none(),
                "Call using valid selector failed, when it should've succeeded."
            );

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_fails_with_invalid_selector<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("invalid_selector");
            let init_value = true;
            let call = call_builder.call_instantiate(code_hash, selector, init_value);
            let call_result = client
                .call(&origin, &call)
                .submit()
                .await
                .expect("Client failed to call `call_builder::call_instantiate`.")
                .return_value();

            assert!(
                matches!(call_result, Some(sheyth::LangError::CouldNotReadInput)),
                "Call using invalid selector succeeded, when it should've failed."
            );

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_with_infallible_revert_constructor_encodes_ok<
            Client: E2EBackend,
        >(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("revert_new");
            let init_value = false;
            let call = call_builder.call_instantiate(code_hash, selector, init_value);

            let call_result = client.call(&origin, &call).dry_run().await;

            if let Err(sheyth_e2e::Error::CallDryRun(dry_run)) = call_result {
                assert!(dry_run
                            .debug_message
                            .contains("The callee reverted, but did not encode an error in the output buffer."),
                        "Call execution failed for an unexpected reason.");
            } else {
                panic!("Call execution should've failed, but didn't.");
            }

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_can_handle_fallible_constructor_success<
            Client: E2EBackend,
        >(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("try_new");
            let init_value = true;
            let call =
                call_builder.call_instantiate_fallible(code_hash, selector, init_value);
            let call_result = client
                .call(&origin, &call)
                .submit()
                .await
                .expect("Calling `call_builder::call_instantiate_fallible` failed")
                .return_value();

            assert!(
                matches!(call_result, Some(Ok(_))),
                "Call to falliable constructor failed, when it should have succeeded."
            );

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_can_handle_fallible_constructor_error<
            Client: E2EBackend,
        >(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("try_new");
            let init_value = false;
            let call =
                call_builder.call_instantiate_fallible(code_hash, selector, init_value);
            let call_result = client
                .call(&origin, &call)
                .submit()
                .await
                .expect("Calling `call_builder::call_instantiate_fallible` failed")
                .return_value();

            let contract_result = call_result
                .unwrap()
                .expect("Dispatching `constructors_return_value::try_new` failed.");

            assert!(
                matches!(
                    contract_result,
                    Err(constructors_return_value::ConstructorError)
                ),
                "Got an unexpected error from the contract."
            );

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_with_fallible_revert_constructor_encodes_ok<
            Client: E2EBackend,
        >(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("try_revert_new");
            let init_value = true;
            let call =
                call_builder.call_instantiate_fallible(code_hash, selector, init_value);
            let call_result = client.call(&origin, &call).dry_run().await;

            if let Err(sheyth_e2e::Error::CallDryRun(dry_run)) = call_result {
                assert!(dry_run
                    .debug_message
                    .contains("The callee reverted, but did not encode an error in the output buffer."),
                        "Call execution failed for an unexpected reason.");
            } else {
                panic!("Call execution should've failed, but didn't.");
            }

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_create_builder_with_fallible_revert_constructor_encodes_err<
            Client: E2EBackend,
        >(
            mut client: Client,
        ) -> E2EResult<()> {
            let origin = client
                .create_and_fund_account(&sheyth_e2e::bob(), 10_000_000_000_000)
                .await;

            let mut constructor = CallBuilderTestRef::new();
            let contract = client
                .instantiate("call_builder", &origin, &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<CallBuilderTest>();

            let code_hash = client
                .upload("constructors_return_value", &origin)
                .submit()
                .await
                .expect("upload `constructors_return_value` failed")
                .code_hash;

            let selector = sheyth::selector_bytes!("try_revert_new");
            let init_value = false;
            let call =
                call_builder.call_instantiate_fallible(code_hash, selector, init_value);
            let call_result = client
                .call(&origin, &call)
                .submit()
                .await
                .expect(
                    "Client failed to call `call_builder::call_instantiate_fallible`.",
                )
                .return_value();

            assert!(
                matches!(call_result, Some(Err(sheyth::LangError::CouldNotReadInput))),
                "The callee manually encoded `CouldNotReadInput` to the output buffer, we should've
                 gotten that back."
            );

            Ok(())
        }
    }
}
