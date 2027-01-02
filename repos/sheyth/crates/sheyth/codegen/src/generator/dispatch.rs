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

use core::iter;

use crate::{
    generator,
    GenerateCode,
};
use derive_more::From;
use ir::{
    Callable,
    CallableWithSelector,
    Constructor,
    HexLiteral as _,
    Message,
};
use proc_macro2::TokenStream as TokenStream2;
use quote::{
    format_ident,
    quote,
    quote_spanned,
};
use syn::{
    spanned::Spanned as _,
    LitInt,
};

/// A message to be dispatched.
/// Contains its callable and calculated unique id
pub struct MessageDispatchable<'a> {
    message: CallableWithSelector<'a, Message>,
    id: TokenStream2,
}

/// A constructor to be dispatched.
/// Contains its callable and calculated unique id
pub struct ConstructorDispatchable<'a> {
    constructor: CallableWithSelector<'a, Constructor>,
    id: LitInt,
}

/// Generates code for the message and constructor dispatcher.
///
/// This code efficiently selects the dispatched sheyth! constructor or message
/// by inspecting the first four bytes (selector) of the given input bytes.
///
/// As this happens on every contract execution this code must be highly optimized.
/// For that purpose a so-called dispatch enum is being generated that has a
/// specialized `scale::Decode` implementation taking the first four bytes of
/// the input stream in order to identify the enum variant that it is going to
/// produce out of the rest of the input buffer.
///
/// The rest of the input buffer is then automatically decoded directly into the
/// expected input types of the respective sheyth! constructor or message.
#[derive(From)]
pub struct Dispatch<'a> {
    contract: &'a ir::Contract,
}
impl_as_ref_for_generator!(Dispatch);

impl GenerateCode for Dispatch<'_> {
    fn generate_code(&self) -> TokenStream2 {
        let messages = self.compose_messages_with_ids();
        let constructors = self.compose_constructors_with_ids();

        let contract_dispatchable_constructor_infos =
            self.generate_dispatchable_constructor_infos();
        let contract_dispatchable_messages_infos =
            self.generate_dispatchable_message_infos();
        let constructor_decoder_type =
            self.generate_constructor_decoder_type(&constructors);
        let message_decoder_type = self.generate_message_decoder_type(&messages);
        let entry_points = self.generate_entry_points(&constructors, &messages);
        quote! {
            #contract_dispatchable_constructor_infos
            #contract_dispatchable_messages_infos
            #constructor_decoder_type
            #message_decoder_type

            #[cfg(not(any(test, feature = "std", feature = "sheyth-as-dependency")))]
            const _: () = {
                #entry_points
            };
        }
    }
}

impl Dispatch<'_> {
    /// Returns the index of the sheyth! message which has a wildcard selector, if existent.
    fn query_wildcard_message(&self) -> Option<usize> {
        self.contract
            .module()
            .impls()
            .flat_map(|item_impl| item_impl.iter_messages())
            .position(|item| item.has_wildcard_selector())
    }

    /// Returns the index of the sheyth! constructor which has a wildcard selector, if
    /// existent.
    fn query_wildcard_constructor(&self) -> Option<usize> {
        self.contract
            .module()
            .impls()
            .flat_map(|item_impl| item_impl.iter_constructors())
            .position(|item| item.has_wildcard_selector())
    }

    /// Puts messages and their calculated selector ids in a single data structure
    ///
    /// See [`MessageDispatchable`]
    fn compose_messages_with_ids(&self) -> Vec<MessageDispatchable> {
        let storage_ident = self.contract.module().storage().ident();
        self.contract
            .module()
            .impls()
            .flat_map(|item_impl| {
                iter::repeat(item_impl.trait_path()).zip(item_impl.iter_messages())
            })
            .map(|(trait_path, message)| {
                let span = message.span();
                let id = if let Some(trait_path) = trait_path {
                    let local_id = message.local_id().hex_padded_suffixed();
                    quote_spanned!(span=>
                        {
                            ::core::primitive::u32::from_be_bytes(
                                <<::sheyth::reflect::TraitDefinitionRegistry<<#storage_ident as ::sheyth::env::ContractEnv>::Env>
                                    as #trait_path>::__sheyth_TraitInfo
                                    as ::sheyth::reflect::TraitMessageInfo<#local_id>>::SELECTOR
                            )
                        }
                    )
                } else {
                    let id = message
                        .composed_selector()
                        .into_be_u32()
                        .hex_padded_suffixed();
                    quote_spanned!(span=>
                        #id
                    )
                };
                MessageDispatchable { message, id }
            })
            .collect::<Vec<_>>()
    }

    /// Puts constructors and their calculated selector ids in a single data structure
    ///
    /// See [`ConstructorDispatchable`]
    fn compose_constructors_with_ids(&self) -> Vec<ConstructorDispatchable> {
        self.contract
            .module()
            .impls()
            .flat_map(|item_impl| item_impl.iter_constructors())
            .map(|constructor| {
                let id = constructor
                    .composed_selector()
                    .into_be_u32()
                    .hex_padded_suffixed();
                ConstructorDispatchable { constructor, id }
            })
            .collect::<Vec<_>>()
    }

    /// Generate code for the [`sheyth::DispatchableConstructorInfo`] trait implementations.
    ///
    /// These trait implementations store relevant dispatch information for every
    /// dispatchable sheyth! constructor of the sheyth! smart contract.
    fn generate_dispatchable_constructor_infos(&self) -> TokenStream2 {
        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let constructor_infos = self
            .contract
            .module()
            .impls()
            .flat_map(|item_impl| item_impl.iter_constructors())
            .map(|constructor| {
                let constructor_span = constructor.span();
                let constructor_ident = constructor.ident();
                let payable = constructor.is_payable();
                let selector_id = constructor.composed_selector().into_be_u32().hex_padded_suffixed();
                let selector_bytes = constructor.composed_selector().hex_lits();
                let cfg_attrs = constructor.get_cfg_attrs(constructor_span);
                let output_type = constructor.output().map(quote::ToTokens::to_token_stream)
                    .unwrap_or_else(|| quote! { () });
                let input_bindings = generator::input_bindings(constructor.inputs());
                let input_tuple_type = generator::input_types_tuple(constructor.inputs());
                let input_tuple_bindings = generator::input_bindings_tuple(constructor.inputs());
                let constructor_return_type = quote_spanned!(constructor_span=>
                    <::sheyth::reflect::ConstructorOutputValue<#output_type>
                        as ::sheyth::reflect::ConstructorOutput<#storage_ident>>
                );
                quote_spanned!(constructor_span=>
                    #( #cfg_attrs )*
                    impl ::sheyth::reflect::DispatchableConstructorInfo<#selector_id> for #storage_ident {
                        type Input = #input_tuple_type;
                        type Output = #output_type;
                        type Storage = #storage_ident;
                        type Error = #constructor_return_type::Error;
                        const IS_RESULT: ::core::primitive::bool = #constructor_return_type::IS_RESULT;

                        const CALLABLE: fn(Self::Input) -> Self::Output = |#input_tuple_bindings| {
                            #storage_ident::#constructor_ident(#( #input_bindings ),* )
                        };
                        const PAYABLE: ::core::primitive::bool = #payable;
                        const SELECTOR: [::core::primitive::u8; 4usize] = [ #( #selector_bytes ),* ];
                        const LABEL: &'static ::core::primitive::str = ::core::stringify!(#constructor_ident);
                    }
                )
            });
        quote_spanned!(span=>
            #( #constructor_infos )*
        )
    }

    /// Generate code for the [`sheyth::DispatchableMessageInfo`] trait implementations.
    ///
    /// These trait implementations store relevant dispatch information for every
    /// dispatchable sheyth! constructor of the sheyth! smart contract.
    fn generate_dispatchable_message_infos(&self) -> TokenStream2 {
        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let inherent_message_infos = self
            .contract
            .module()
            .impls()
            .filter(|item_impl| item_impl.trait_path().is_none())
            .flat_map(|item_impl| item_impl.iter_messages())
            .map(|message| {
                let message_span = message.span();
                let message_ident = message.ident();
                let payable = message.is_payable();
                let mutates = message.receiver().is_ref_mut();
                let selector_id = message.composed_selector().into_be_u32().hex_padded_suffixed();
                let selector_bytes = message.composed_selector().hex_lits();
                let cfg_attrs = message.get_cfg_attrs(message_span);
                let output_tuple_type = message
                    .output()
                    .map(quote::ToTokens::to_token_stream)
                    .unwrap_or_else(|| quote! { () });
                let input_bindings = generator::input_bindings(message.inputs());
                let input_tuple_type = generator::input_types_tuple(message.inputs());
                let input_tuple_bindings = generator::input_bindings_tuple(message.inputs());
                quote_spanned!(message_span=>
                    #( #cfg_attrs )*
                    impl ::sheyth::reflect::DispatchableMessageInfo<#selector_id> for #storage_ident {
                        type Input = #input_tuple_type;
                        type Output = #output_tuple_type;
                        type Storage = #storage_ident;

                        const CALLABLE: fn(&mut Self::Storage, Self::Input) -> Self::Output =
                            |storage, #input_tuple_bindings| {
                                #storage_ident::#message_ident( storage #( , #input_bindings )* )
                            };
                        const SELECTOR: [::core::primitive::u8; 4usize] = [ #( #selector_bytes ),* ];
                        const PAYABLE: ::core::primitive::bool = #payable;
                        const MUTATES: ::core::primitive::bool = #mutates;
                        const LABEL: &'static ::core::primitive::str = ::core::stringify!(#message_ident);
                    }
                )
            });
        let trait_message_infos = self
            .contract
            .module()
            .impls()
            .filter_map(|item_impl| {
                item_impl
                    .trait_path()
                    .map(|trait_path| {
                        let trait_ident = item_impl.trait_ident().expect(
                            "must have an sheyth! trait identifier if it is an sheyth! trait implementation"
                        );
                        iter::repeat((trait_ident, trait_path)).zip(item_impl.iter_messages())
                    })
            })
            .flatten()
            .map(|((trait_ident, trait_path), message)| {
                let message_span = message.span();
                let message_ident = message.ident();
                let mutates = message.receiver().is_ref_mut();
                let local_id = message.local_id().hex_padded_suffixed();
                let payable = quote! {{
                    <<::sheyth::reflect::TraitDefinitionRegistry<<#storage_ident as ::sheyth::env::ContractEnv>::Env>
                        as #trait_path>::__sheyth_TraitInfo
                        as ::sheyth::reflect::TraitMessageInfo<#local_id>>::PAYABLE
                }};
                let selector = quote! {{
                    <<::sheyth::reflect::TraitDefinitionRegistry<<#storage_ident as ::sheyth::env::ContractEnv>::Env>
                        as #trait_path>::__sheyth_TraitInfo
                        as ::sheyth::reflect::TraitMessageInfo<#local_id>>::SELECTOR
                }};
                let selector_id = quote! {{
                    ::core::primitive::u32::from_be_bytes(#selector)
                }};
                let output_tuple_type = message
                    .output()
                    .map(quote::ToTokens::to_token_stream)
                    .unwrap_or_else(|| quote! { () });
                let input_bindings = generator::input_bindings(message.inputs());
                let input_tuple_type = generator::input_types_tuple(message.inputs());
                let input_tuple_bindings = generator::input_bindings_tuple(message.inputs());
                let label = format!("{trait_ident}::{message_ident}");
                let cfg_attrs = message.get_cfg_attrs(message_span);
                quote_spanned!(message_span=>
                    #( #cfg_attrs )*
                    impl ::sheyth::reflect::DispatchableMessageInfo<#selector_id> for #storage_ident {
                        type Input = #input_tuple_type;
                        type Output = #output_tuple_type;
                        type Storage = #storage_ident;

                        const CALLABLE: fn(&mut Self::Storage, Self::Input) -> Self::Output =
                            |storage, #input_tuple_bindings| {
                                <#storage_ident as #trait_path>::#message_ident( storage #( , #input_bindings )* )
                            };
                        const SELECTOR: [::core::primitive::u8; 4usize] = #selector;
                        const PAYABLE: ::core::primitive::bool = #payable;
                        const MUTATES: ::core::primitive::bool = #mutates;
                        const LABEL: &'static ::core::primitive::str = #label;
                    }
                )
            });
        quote_spanned!(span=>
            #( #inherent_message_infos )*
            #( #trait_message_infos )*
        )
    }

    /// Generates code for the entry points of the root sheyth! smart contract.
    ///
    /// This generates the `deploy` and `call` functions with which the smart
    /// contract runtime mainly interacts with the sheyth! smart contract.
    fn generate_entry_points(
        &self,
        constructors: &[ConstructorDispatchable],
        messages: &[MessageDispatchable],
    ) -> TokenStream2 {
        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let any_constructor_accept_payment =
            self.any_constructor_accepts_payment(constructors);
        let any_message_accepts_payment = self.any_message_accepts_payment(messages);
        quote_spanned!(span=>
            #[allow(clippy::nonminimal_bool)]
            fn internal_deploy() {
                if !#any_constructor_accept_payment {
                    ::sheyth::codegen::deny_payment::<<#storage_ident as ::sheyth::env::ContractEnv>::Env>()
                        .unwrap_or_else(|error| ::core::panic!("{}", error))
                }

                let dispatchable = match ::sheyth::env::decode_input::<
                    <#storage_ident as ::sheyth::reflect::ContractConstructorDecoder>::Type,
                >() {
                    ::core::result::Result::Ok(decoded_dispatchable) => {
                        decoded_dispatchable
                    }
                    ::core::result::Result::Err(_decoding_error) => {
                        let error = ::sheyth::ConstructorResult::Err(::sheyth::LangError::CouldNotReadInput);

                        // At this point we're unable to set the `Ok` variant to be the any "real"
                        // constructor output since we were unable to figure out what the caller wanted
                        // to dispatch in the first place, so we set it to `()`.
                        //
                        // This is okay since we're going to only be encoding the `Err` variant
                        // into the output buffer anyways.
                        ::sheyth::env::return_value::<::sheyth::ConstructorResult<()>>(
                            ::sheyth::env::ReturnFlags::REVERT,
                            &error,
                        );
                    }
                };

                <<#storage_ident as ::sheyth::reflect::ContractConstructorDecoder>::Type
                    as ::sheyth::reflect::ExecuteDispatchable>::execute_dispatchable(dispatchable)
                .unwrap_or_else(|error| {
                    ::core::panic!("dispatching sheyth! message failed: {}", error)
                })
            }

            #[allow(clippy::nonminimal_bool)]
            fn internal_call() {
                if !#any_message_accepts_payment {
                    ::sheyth::codegen::deny_payment::<<#storage_ident as ::sheyth::env::ContractEnv>::Env>()
                        .unwrap_or_else(|error| ::core::panic!("{}", error))
                }

                let dispatchable = match ::sheyth::env::decode_input::<
                    <#storage_ident as ::sheyth::reflect::ContractMessageDecoder>::Type,
                >() {
                    ::core::result::Result::Ok(decoded_dispatchable) => {
                        decoded_dispatchable
                    }
                    ::core::result::Result::Err(_decoding_error) => {
                        let error = ::sheyth::MessageResult::Err(::sheyth::LangError::CouldNotReadInput);

                        // At this point we're unable to set the `Ok` variant to be the any "real"
                        // message output since we were unable to figure out what the caller wanted
                        // to dispatch in the first place, so we set it to `()`.
                        //
                        // This is okay since we're going to only be encoding the `Err` variant
                        // into the output buffer anyways.
                        ::sheyth::env::return_value::<::sheyth::MessageResult<()>>(
                            ::sheyth::env::ReturnFlags::REVERT,
                            &error,
                        );
                    }
                };

                <<#storage_ident as ::sheyth::reflect::ContractMessageDecoder>::Type
                    as ::sheyth::reflect::ExecuteDispatchable>::execute_dispatchable(dispatchable)
                .unwrap_or_else(|error| {
                    ::core::panic!("dispatching sheyth! message failed: {}", error)
                })
            }

            #[cfg(target_arch = "wasm32")]
            #[no_mangle]
            pub extern "C" fn call() {
                internal_call()
            }

            #[cfg(target_arch = "wasm32")]
            #[no_mangle]
            pub extern "C" fn deploy() {
                internal_deploy()
            }

            #[cfg(target_arch = "riscv32")]
            #[no_mangle]
            pub extern "C" fn _start(call_flags: u32) {
                let is_deploy = (call_flags & 0x0000_0001) == 1;
                if is_deploy {
                    internal_deploy()
                } else {
                    internal_call()
                }
            }
        )
    }

    /// Generates code for the sheyth! constructor decoder type of the sheyth! smart contract.
    ///
    /// This type can be used in order to decode the input bytes received by a call to
    /// `deploy` into one of the available dispatchable sheyth! constructors and their
    /// arguments.
    fn generate_constructor_decoder_type(
        &self,
        constructors: &[ConstructorDispatchable],
    ) -> TokenStream2 {
        /// Expands into the token sequence to represent the
        /// input type of the sheyth! constructor at the given index.
        fn expand_constructor_input(
            span: proc_macro2::Span,
            storage_ident: &syn::Ident,
            constructor_id: LitInt,
        ) -> TokenStream2 {
            quote_spanned!(span=>
                <#storage_ident as ::sheyth::reflect::DispatchableConstructorInfo< #constructor_id >>::Input
            )
        }

        /// Returns the n-th sheyth! constructor identifier for the decoder type.
        fn constructor_variant_ident(n: usize) -> syn::Ident {
            quote::format_ident!("Constructor{}", n)
        }

        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let constructors_variants =
            constructors.iter().enumerate().map(|(index, item)| {
                let constructor_span = item.constructor.span();
                let constructor_ident = constructor_variant_ident(index);
                let cfg_attrs = item.constructor.get_cfg_attrs(constructor_span);
                let constructor_input = expand_constructor_input(
                    constructor_span,
                    storage_ident,
                    item.id.clone(),
                );
                quote_spanned!(constructor_span=>
                    #( #cfg_attrs )*
                    #constructor_ident(#constructor_input)
                )
            });

        let constructor_selector=
            constructors.iter().enumerate().map(|(index, item)| {
            let constructor_span = item.constructor.span();
            let const_ident = format_ident!("CONSTRUCTOR_{}", index);
            let id = item.id.clone();
            let cfg_attrs = item.constructor.get_cfg_attrs(constructor_span);
            quote_spanned!(span=>
                #( #cfg_attrs )*
                const #const_ident: [::core::primitive::u8; 4usize] = <#storage_ident as ::sheyth::reflect::DispatchableConstructorInfo< #id >>::SELECTOR;
            )
        });

        let constructor_match = constructors.iter().enumerate().map(|(index, item)| {
            let constructor_span = item.constructor.span();
            let constructor_ident = constructor_variant_ident(index);
            let const_ident = format_ident!("CONSTRUCTOR_{}", index);
            let constructor_input = expand_constructor_input(constructor_span, storage_ident, item.id.clone());
            let cfg_attrs = item.constructor.get_cfg_attrs(constructor_span);
            quote_spanned!(constructor_span=>
                #( #cfg_attrs )*
                #const_ident => {
                    ::core::result::Result::Ok(Self::#constructor_ident(
                        <#constructor_input as ::sheyth::scale::Decode>::decode(input)
                            .map_err(|_| ::sheyth::reflect::DispatchError::InvalidParameters)?
                    ))
                }
            )
        });
        let possibly_wildcard_selector_constructor = match self
            .query_wildcard_constructor()
        {
            Some(wildcard_index) => {
                let item = &constructors[wildcard_index];
                let constructor_span = item.constructor.span();
                let constructor_ident = constructor_variant_ident(wildcard_index);
                let constructor_input = expand_constructor_input(
                    constructor_span,
                    storage_ident,
                    item.id.clone(),
                );
                quote! {
                    ::core::result::Result::Ok(Self::#constructor_ident(
                        <#constructor_input as ::sheyth::scale::Decode>::decode(input)
                            .map_err(|_| ::sheyth::reflect::DispatchError::InvalidParameters)?
                    ))
                }
            }
            None => {
                quote! {
                    ::core::result::Result::Err(::sheyth::reflect::DispatchError::UnknownSelector)
                }
            }
        };

        let constructor_execute = constructors.iter().enumerate().map(|(index, item)| {
            let constructor_span = item.constructor.span();
            let constructor_ident = constructor_variant_ident(index);
            let id = item.id.clone();
            let cfg_attrs = item.constructor.get_cfg_attrs(constructor_span);
            let constructor_callable = quote_spanned!(constructor_span=>
                <#storage_ident as ::sheyth::reflect::DispatchableConstructorInfo< #id >>::CALLABLE
            );
            let constructor_output = quote_spanned!(constructor_span=>
                <#storage_ident as ::sheyth::reflect::DispatchableConstructorInfo< #id >>::Output
            );
            let deny_payment = quote_spanned!(constructor_span=>
                !<#storage_ident as ::sheyth::reflect::DispatchableConstructorInfo< #id >>::PAYABLE
            );
            let constructor_value = quote_spanned!(constructor_span=>
                <::sheyth::reflect::ConstructorOutputValue<#constructor_output>
                    as ::sheyth::reflect::ConstructorOutput::<#storage_ident>>
            );

            let constructor_accept_payment_assignment =
                self.any_constructor_accepts_payment(constructors);

            quote_spanned!(constructor_span=>
                #( #cfg_attrs )*
                Self::#constructor_ident(input) => {

                    if #constructor_accept_payment_assignment && #deny_payment {
                        ::sheyth::codegen::deny_payment::<
                            <#storage_ident as ::sheyth::env::ContractEnv>::Env>()?;
                    }

                    let result: #constructor_output = #constructor_callable(input);
                    let output_value = ::sheyth::reflect::ConstructorOutputValue::new(result);
                    let output_result = #constructor_value::as_result(&output_value);

                    if let ::core::result::Result::Ok(contract) = output_result.as_ref() {
                        ::sheyth::env::set_contract_storage::<::sheyth::primitives::Key, #storage_ident>(
                            &<#storage_ident as ::sheyth::storage::traits::StorageKey>::KEY,
                            contract,
                        );
                    }

                    // NOTE: we can't use an if/else expression here
                    // It fails inside quote_spanned! macro.
                    // See https://github.com/rust-lang/rust-clippy/issues/6249
                    let mut flag = ::sheyth::env::ReturnFlags::empty();
                    if output_result.is_err() {
                        flag = ::sheyth::env::ReturnFlags::REVERT;
                    }

                    ::sheyth::env::return_value::<
                        ::sheyth::ConstructorResult<
                            ::core::result::Result<(), &#constructor_value::Error>
                        >,
                    >(
                        flag,
                        // Currently no `LangError`s are raised at this level of the
                        // dispatch logic so `Ok` is always returned to the caller.
                        &::sheyth::ConstructorResult::Ok(output_result.map(|_| ())),
                    );
                }
            )
        });
        quote_spanned!(span=>
            const _: () = {
                #[allow(non_camel_case_types)]
                pub enum __sheyth_ConstructorDecoder {
                    #( #constructors_variants ),*
                }

                impl ::sheyth::reflect::DecodeDispatch for __sheyth_ConstructorDecoder {
                    fn decode_dispatch<I>(input: &mut I)
                        -> ::core::result::Result<Self, ::sheyth::reflect::DispatchError>
                    where
                        I: ::sheyth::scale::Input,
                    {
                        #(
                            #constructor_selector
                        )*
                        match <[::core::primitive::u8; 4usize] as ::sheyth::scale::Decode>::decode(input)
                            .map_err(|_| ::sheyth::reflect::DispatchError::InvalidSelector)?
                        {
                            #( #constructor_match , )*
                            _invalid => #possibly_wildcard_selector_constructor
                        }
                    }
                }

                impl ::sheyth::scale::Decode for __sheyth_ConstructorDecoder {
                    fn decode<I>(input: &mut I) -> ::core::result::Result<Self, ::sheyth::scale::Error>
                    where
                        I: ::sheyth::scale::Input,
                    {
                        <Self as ::sheyth::reflect::DecodeDispatch>::decode_dispatch(input)
                            .map_err(::core::convert::Into::into)
                    }
                }

                impl ::sheyth::reflect::ExecuteDispatchable for __sheyth_ConstructorDecoder {
                    #[allow(clippy::nonminimal_bool)]
                    fn execute_dispatchable(self) -> ::core::result::Result<(), ::sheyth::reflect::DispatchError> {
                        match self {
                            #( #constructor_execute ),*
                        }
                    }
                }

                impl ::sheyth::reflect::ContractConstructorDecoder for #storage_ident {
                    type Type = __sheyth_ConstructorDecoder;
                }
            };
        )
    }

    /// Generates code for the sheyth! message decoder type of the sheyth! smart contract.
    ///
    /// This type can be used in order to decode the input bytes received by a call to
    /// `call` into one of the available dispatchable sheyth! messages and their
    /// arguments.
    fn generate_message_decoder_type(
        &self,
        messages: &[MessageDispatchable],
    ) -> TokenStream2 {
        /// Expands into the token sequence to represent the
        /// input type of the sheyth! message at the given index.
        fn expand_message_input(
            span: proc_macro2::Span,
            storage_ident: &syn::Ident,
            message_id: TokenStream2,
        ) -> TokenStream2 {
            quote_spanned!(span=>
                <#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #message_id >>::Input
            )
        }

        /// Returns the n-th sheyth! message identifier for the decoder type.
        fn message_variant_ident(n: usize) -> syn::Ident {
            quote::format_ident!("Message{}", n)
        }

        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let message_variants = messages.iter().enumerate().map(|(index, item)| {
            let message_span = item.message.span();
            let message_ident = message_variant_ident(index);
            let cfg_attrs = item.message.get_cfg_attrs(message_span);
            let message_input =
                expand_message_input(message_span, storage_ident, item.id.clone());
            quote_spanned!(message_span=>
                #( #cfg_attrs )*
                #message_ident(#message_input)
            )
        });

        let message_selector = messages
            .iter()
            .enumerate()
            .map(|(index, item)|  {
                let message_span = item.message.span();
                let const_ident = format_ident!("MESSAGE_{}", index);
                let cfg_attrs = item.message.get_cfg_attrs(message_span);
                let id = item.id.clone();
                quote_spanned!(span=>
                    #( #cfg_attrs )*
                    const #const_ident: [::core::primitive::u8; 4usize] = <#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #id >>::SELECTOR;
                )
        });

        let message_match =  messages
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let message_ident = message_variant_ident(index);
                let const_ident = format_ident!("MESSAGE_{}", index);
                let message_span = item.message.span();
                let cfg_attrs = item.message.get_cfg_attrs(message_span);
                let message_input = expand_message_input(message_span, storage_ident, item.id.clone());
                quote_spanned!(message_span=>
                   #( #cfg_attrs )*
                    #const_ident => {
                        ::core::result::Result::Ok(Self::#message_ident(
                            <#message_input as ::sheyth::scale::Decode>::decode(input)
                                .map_err(|_| ::sheyth::reflect::DispatchError::InvalidParameters)?
                        ))
                    }
                )
        });
        let possibly_wildcard_selector_message = match self.query_wildcard_message() {
            Some(wildcard_index) => {
                let item = messages.get(wildcard_index).unwrap();
                let message_span = item.message.span();
                let message_ident = message_variant_ident(wildcard_index);
                let message_input =
                    expand_message_input(message_span, storage_ident, item.id.clone());
                quote! {
                    ::core::result::Result::Ok(Self::#message_ident(
                        <#message_input as ::sheyth::scale::Decode>::decode(input)
                            .map_err(|_| ::sheyth::reflect::DispatchError::InvalidParameters)?
                    ))
                }
            }
            None => {
                quote! {
                    ::core::result::Result::Err(::sheyth::reflect::DispatchError::UnknownSelector)
                }
            }
        };

        let message_execute = messages
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let message_span = item.message.span();
                let message_ident = message_variant_ident(index);
                let id = item.id.clone();
                let cfg_attrs = item.message.get_cfg_attrs(message_span);
                let message_callable = quote_spanned!(message_span=>
                    <#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #id >>::CALLABLE
                );
                let message_output = quote_spanned!(message_span=>
                    <#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #id >>::Output
                );
                let deny_payment = quote_spanned!(message_span=>
                    !<#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #id >>::PAYABLE
                );
                let mutates_storage = quote_spanned!(message_span=>
                    <#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #id >>::MUTATES
                );

                let any_message_accepts_payment =
                    self.any_message_accepts_payment(messages);

                quote_spanned!(message_span=>
                    #( #cfg_attrs )*
                    Self::#message_ident(input) => {
                        if #any_message_accepts_payment && #deny_payment {
                            ::sheyth::codegen::deny_payment::<
                                <#storage_ident as ::sheyth::env::ContractEnv>::Env>()?;
                        }

                        let result: #message_output = #message_callable(&mut contract, input);
                        let is_reverted = ::sheyth::is_result_type!(#message_output)
                            && ::sheyth::is_result_err!(result);

                        // NOTE: we can't use an if/else expression here
                        // It fails inside quote_spanned! macro.
                        // See https://github.com/rust-lang/rust-clippy/issues/6249
                        let mut flag = ::sheyth::env::ReturnFlags::REVERT;

                        // no need to push back results: transaction gets reverted anyways
                        if !is_reverted {
                            flag = ::sheyth::env::ReturnFlags::empty();
                            push_contract(contract, #mutates_storage);
                        }

                        ::sheyth::env::return_value::<::sheyth::MessageResult::<#message_output>>(
                            flag,
                            // Currently no `LangError`s are raised at this level of the
                            // dispatch logic so `Ok` is always returned to the caller.
                            &::sheyth::MessageResult::Ok(result),
                        )
                    }
                )
        });

        quote_spanned!(span=>
            const _: () = {
                #[allow(non_camel_case_types)]
                pub enum __sheyth_MessageDecoder {
                    #( #message_variants ),*
                }

                impl ::sheyth::reflect::DecodeDispatch for __sheyth_MessageDecoder {
                    fn decode_dispatch<I>(input: &mut I)
                        -> ::core::result::Result<Self, ::sheyth::reflect::DispatchError>
                    where
                        I: ::sheyth::scale::Input,
                    {
                        #(
                            #message_selector
                        )*
                        match <[::core::primitive::u8; 4usize] as ::sheyth::scale::Decode>::decode(input)
                            .map_err(|_| ::sheyth::reflect::DispatchError::InvalidSelector)?
                        {
                            #( #message_match , )*
                            _invalid => #possibly_wildcard_selector_message
                        }
                    }
                }

                impl ::sheyth::scale::Decode for __sheyth_MessageDecoder {
                    fn decode<I>(input: &mut I) -> ::core::result::Result<Self, ::sheyth::scale::Error>
                    where
                        I: ::sheyth::scale::Input,
                    {
                        <Self as ::sheyth::reflect::DecodeDispatch>::decode_dispatch(input)
                            .map_err(::core::convert::Into::into)
                    }
                }

                fn push_contract(contract: ::core::mem::ManuallyDrop<#storage_ident>, mutates: bool) {
                    if mutates {
                        ::sheyth::env::set_contract_storage::<::sheyth::primitives::Key, #storage_ident>(
                            &<#storage_ident as ::sheyth::storage::traits::StorageKey>::KEY,
                            &contract,
                        );
                    }
                }

                impl ::sheyth::reflect::ExecuteDispatchable for __sheyth_MessageDecoder {
                    #[allow(clippy::nonminimal_bool, clippy::let_unit_value)]
                    fn execute_dispatchable(
                        self
                    ) -> ::core::result::Result<(), ::sheyth::reflect::DispatchError> {
                        let key = <#storage_ident as ::sheyth::storage::traits::StorageKey>::KEY;
                        let mut contract: ::core::mem::ManuallyDrop<#storage_ident> =
                            ::core::mem::ManuallyDrop::new(
                                match ::sheyth::env::get_contract_storage(&key) {
                                    ::core::result::Result::Ok(::core::option::Option::Some(value)) => value,
                                    ::core::result::Result::Ok(::core::option::Option::None) => {
                                        ::core::panic!("storage entry was empty")
                                    },
                                    ::core::result::Result::Err(_) => {
                                        ::core::panic!("could not properly decode storage entry")
                                    },
                                }
                            );

                        match self {
                            #( #message_execute ),*
                        };
                    }
                }

                impl ::sheyth::reflect::ContractMessageDecoder for #storage_ident {
                    type Type = __sheyth_MessageDecoder;
                }
            };
        )
    }

    /// Generates code to express if any dispatchable sheyth! message accepts payment.
    ///
    /// Generates code in the form of variable assignments
    /// which can be conditionally omitted
    /// in which case the default assignment `let message_{id} = false` exists.
    ///
    /// This information can be used to speed-up dispatch since denying of payment
    /// can be generalized to work before dispatch happens if none of the sheyth! messages
    /// accept payment anyways.
    fn any_message_accepts_payment(
        &self,
        messages: &[MessageDispatchable],
    ) -> TokenStream2 {
        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let message_is_payable =  messages
            .iter()
            .enumerate()
            .map(|(index, item)| {
            let message_span = item.message.span();
            let cfg_attrs = item.message.get_cfg_attrs(message_span);
            let id = item.id.clone();
            let ident = quote::format_ident!("message_{}", index);
            quote_spanned!(message_span=>
                {
                    let #ident = false;
                    #( #cfg_attrs )*
                    let #ident = <#storage_ident as ::sheyth::reflect::DispatchableMessageInfo< #id >>::PAYABLE;
                    #ident
                }
            )
        });
        quote_spanned!(span=>
            {
                false #( || #message_is_payable )*
            }
        )
    }

    /// Generates code to express if any dispatchable sheyth! constructor accepts payment.
    ///
    /// Generates code in the form of variable assignments
    /// which can be conditionally omitted
    /// in which case the default assignment `let constructor_{id} = false` exists.
    ///
    /// This information can be used to speed-up dispatch since denying of payment
    /// can be generalized to work before dispatch happens if none of the sheyth!
    /// constructors accept payment anyways.
    fn any_constructor_accepts_payment(
        &self,
        constructors: &[ConstructorDispatchable],
    ) -> TokenStream2 {
        let span = self.contract.module().storage().span();
        let storage_ident = self.contract.module().storage().ident();
        let constructor_is_payable = constructors.iter().enumerate().map(|(index, item)| {
            let constructor_span = item.constructor.span();
            let cfg_attrs = item.constructor.get_cfg_attrs(constructor_span);
            let id = item.id.clone();
            let ident = quote::format_ident!("constructor_{}", index);
            quote_spanned!(constructor_span=>
                {
                    let #ident = false;
                    #( #cfg_attrs )*
                    let #ident = <#storage_ident as ::sheyth::reflect::DispatchableConstructorInfo< #id >>::PAYABLE;
                    #ident
                }
            )
        });
        quote_spanned!(span=>
            {
                false #( || #constructor_is_payable )*
            }
        )
    }
}
