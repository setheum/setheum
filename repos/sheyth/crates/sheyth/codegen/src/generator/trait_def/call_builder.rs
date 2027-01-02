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

use super::TraitDefinition;
use crate::{
    generator,
    traits::GenerateCode,
};
use derive_more::From;
use proc_macro2::{
    Span,
    TokenStream as TokenStream2,
};
use quote::{
    quote,
    quote_spanned,
};

impl<'a> TraitDefinition<'a> {
    /// Generates code for the global trait call builder for an sheyth! trait.
    ///
    /// # Note
    ///
    /// - The generated call builder type implements the sheyth! trait definition and allows
    ///   to build up contract calls that allow for customization by the user to provide
    ///   gas limit, endowment etc.
    /// - The call builder is used directly by the generated call forwarder. There exists
    ///   one global call forwarder and call builder pair for every sheyth! trait definition.
    pub fn generate_call_builder(&self) -> TokenStream2 {
        CallBuilder::from(*self).generate_code()
    }

    /// The identifier of the sheyth! trait call builder.
    pub fn call_builder_ident(&self) -> syn::Ident {
        self.append_trait_suffix(CallBuilder::SUFFIX)
    }
}

/// Generates code for the global sheyth! trait call builder.
#[derive(From)]
struct CallBuilder<'a> {
    trait_def: TraitDefinition<'a>,
}

impl GenerateCode for CallBuilder<'_> {
    fn generate_code(&self) -> TokenStream2 {
        let struct_definition = self.generate_struct_definition();
        let storage_layout_impl = self.generate_storage_layout_impl();
        let auxiliary_trait_impls = self.generate_auxiliary_trait_impls();
        let to_from_account_id_impls = self.generate_to_from_account_id_impls();
        let message_builder_trait_impl = self.generate_message_builder_trait_impl();
        let sheyth_trait_impl = self.generate_sheyth_trait_impl();
        quote! {
            #struct_definition
            #storage_layout_impl
            #auxiliary_trait_impls
            #to_from_account_id_impls
            #message_builder_trait_impl
            #sheyth_trait_impl
        }
    }
}

impl CallBuilder<'_> {
    /// The name suffix for sheyth! trait call builder.
    const SUFFIX: &'static str = "TraitCallBuilder";

    /// Returns the span of the sheyth! trait definition.
    fn span(&self) -> Span {
        self.trait_def.span()
    }

    /// Returns the identifier of the sheyth! trait call builder.
    fn ident(&self) -> syn::Ident {
        self.trait_def.call_builder_ident()
    }

    /// Generates the struct type definition for the account wrapper type.
    ///
    /// This type is going to implement the trait so that invoking its trait
    /// methods will perform contract calls via contract's pallet contract
    /// execution abstraction.
    ///
    /// # Note
    ///
    /// Unlike the layout specific traits it is possible to derive the SCALE
    /// `Encode` and `Decode` traits since they generate trait bounds per field
    /// instead of per generic parameter which is exactly what we need here.
    /// However, it should be noted that this is not Rust default behavior.
    fn generate_struct_definition(&self) -> TokenStream2 {
        let span = self.span();
        let call_builder_ident = self.ident();
        quote_spanned!(span =>
            /// The global call builder type for all trait implementers.
            ///
            /// All calls to types (contracts) implementing the trait will be built by this type.
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #[::sheyth::scale_derive(Encode, Decode)]
            #[repr(transparent)]
            pub struct #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
            {
                account_id: <E as ::sheyth::env::Environment>::AccountId,
            }
        )
    }

    /// Generates the `StorageLayout` trait implementation for the account wrapper.
    ///
    /// # Note
    ///
    /// Due to the generic parameter `E` and Rust's default rules for derive generated
    /// trait bounds it is not recommended to derive the `StorageLayout` trait
    /// implementation.
    fn generate_storage_layout_impl(&self) -> TokenStream2 {
        let span = self.span();
        let call_builder_ident = self.ident();
        quote_spanned!(span=>
            #[cfg(feature = "std")]
            impl<E> ::sheyth::storage::traits::StorageLayout
                for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
                <E as ::sheyth::env::Environment>::AccountId: ::sheyth::storage::traits::StorageLayout,
            {
                fn layout(
                    __key: &::sheyth::primitives::Key,
                ) -> ::sheyth::metadata::layout::Layout {
                    ::sheyth::metadata::layout::Layout::Struct(
                        ::sheyth::metadata::layout::StructLayout::new(
                            ::core::stringify!(#call_builder_ident),
                            [
                                ::sheyth::metadata::layout::FieldLayout::new(
                                    "account_id",
                                    <<E as ::sheyth::env::Environment>::AccountId
                                        as ::sheyth::storage::traits::StorageLayout>::layout(__key)
                                )
                            ]
                        )
                    )
                }
            }
        )
    }

    /// Generates trait implementations for auxiliary traits for the account wrapper.
    ///
    /// # Note
    ///
    /// Auxiliary traits currently include:
    ///
    /// - `Clone`: To allow cloning contract references in the long run.
    /// - `Debug`: To better debug internal contract state.
    fn generate_auxiliary_trait_impls(&self) -> TokenStream2 {
        let span = self.span();
        let call_builder_ident = self.ident();
        quote_spanned!(span=>
            /// We require this manual implementation since the derive produces incorrect trait bounds.
            impl<E> ::core::clone::Clone for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
                <E as ::sheyth::env::Environment>::AccountId: ::core::clone::Clone,
            {
                #[inline]
                fn clone(&self) -> Self {
                    Self {
                        account_id: ::core::clone::Clone::clone(&self.account_id),
                    }
                }
            }

            /// We require this manual implementation since the derive produces incorrect trait bounds.
            impl<E> ::core::fmt::Debug for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
                <E as ::sheyth::env::Environment>::AccountId: ::core::fmt::Debug,
            {
                fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                    f.debug_struct(::core::stringify!(#call_builder_ident))
                        .field("account_id", &self.account_id)
                        .finish()
                }
            }

            #[cfg(feature = "std")]
            /// We require this manual implementation since the derive produces incorrect trait bounds.
            impl<E> ::sheyth::scale_info::TypeInfo for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
                <E as ::sheyth::env::Environment>::AccountId: ::sheyth::scale_info::TypeInfo + 'static,
            {
                type Identity = <E as ::sheyth::env::Environment>::AccountId;

                fn type_info() -> ::sheyth::scale_info::Type {
                    <<E as ::sheyth::env::Environment>::AccountId as ::sheyth::scale_info::TypeInfo>::type_info()
                }
            }
        )
    }

    /// Generate trait implementations for `FromAccountId` and `ToAccountId` for the
    /// account wrapper.
    ///
    /// # Note
    ///
    /// This allows user code to conveniently transform from and to `AccountId` when
    /// interacting with typed contracts.
    fn generate_to_from_account_id_impls(&self) -> TokenStream2 {
        let span = self.span();
        let call_builder_ident = self.ident();
        quote_spanned!(span=>
            impl<E> ::sheyth::env::call::FromAccountId<E>
                for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
            {
                #[inline]
                fn from_account_id(account_id: <E as ::sheyth::env::Environment>::AccountId) -> Self {
                    Self { account_id }
                }
            }

            impl<E, AccountId> ::core::convert::From<AccountId> for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment<AccountId = AccountId>,
                AccountId: ::sheyth::env::AccountIdGuard,
            {
                fn from(value: AccountId) -> Self {
                    <Self as ::sheyth::env::call::FromAccountId<E>>::from_account_id(value)
                }
            }

            impl<E> ::sheyth::ToAccountId<E> for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment,
            {
                #[inline]
                fn to_account_id(&self) -> <E as ::sheyth::env::Environment>::AccountId {
                    <<E as ::sheyth::env::Environment>::AccountId as ::core::clone::Clone>::clone(&self.account_id)
                }
            }

            impl<E, AccountId> ::core::convert::AsRef<AccountId> for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment<AccountId = AccountId>,
            {
                fn as_ref(&self) -> &AccountId {
                    &self.account_id
                }
            }

            impl<E, AccountId> ::core::convert::AsMut<AccountId> for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment<AccountId = AccountId>,
            {
                fn as_mut(&mut self) -> &mut AccountId {
                    &mut self.account_id
                }
            }
        )
    }

    /// Generate the trait implementation for `MessageBuilder` for the sheyth! trait call
    /// builder.
    ///
    /// # Note
    ///
    /// Through the implementation of this trait it is possible to refer to the
    /// sheyth! trait messsage builder that is associated to this sheyth! trait call builder.
    fn generate_message_builder_trait_impl(&self) -> TokenStream2 {
        let span = self.trait_def.span();
        let call_builder_ident = self.ident();
        let message_builder_ident = self.trait_def.message_builder_ident();
        quote_spanned!(span=>
            /// This trait allows to bridge from the call builder to message builder.
            impl<E> ::sheyth::codegen::TraitMessageBuilder for #call_builder_ident<E>
            where
                E: ::sheyth::env::Environment
            {
                type MessageBuilder = #message_builder_ident<E>;
            }
        )
    }

    /// Generates the implementation of the associated sheyth! trait definition.
    ///
    /// # Note
    ///
    /// The implemented messages call the SEAL host runtime in order to dispatch
    /// the respective sheyth! trait message calls of the called smart contract
    /// instance.
    /// The way these messages are built-up allows the caller to customize message
    /// parameters such as gas limit and transferred value.
    fn generate_sheyth_trait_impl(&self) -> TokenStream2 {
        let span = self.trait_def.span();
        let trait_ident = self.trait_def.trait_def.item().ident();
        let trait_info_ident = self.trait_def.trait_info_ident();
        let builder_ident = self.ident();
        let message_impls = self.generate_sheyth_trait_impl_messages();
        quote_spanned!(span=>
            impl<E> ::sheyth::env::ContractEnv for #builder_ident<E>
            where
                E: ::sheyth::env::Environment,
            {
                type Env = E;
            }

            impl<E> #trait_ident for #builder_ident<E>
            where
                E: ::sheyth::env::Environment,
            {
                #[allow(non_camel_case_types)]
                type __sheyth_TraitInfo = #trait_info_ident<E>;

                #message_impls
            }
        )
    }

    /// Generate the code for all sheyth! trait messages implemented by the trait call
    /// builder.
    fn generate_sheyth_trait_impl_messages(&self) -> TokenStream2 {
        let messages = self.trait_def.trait_def.item().iter_items().filter_map(
            |(item, _selector)| {
                item.filter_map_message()
                    .map(|message| self.generate_sheyth_trait_impl_for_message(&message))
            },
        );
        quote! {
            #( #messages )*
        }
    }

    /// Generate the code for a single sheyth! trait message implemented by the trait call
    /// builder.
    fn generate_sheyth_trait_impl_for_message(
        &self,
        message: &ir::SheythTraitMessage,
    ) -> TokenStream2 {
        let span = message.span();
        let trait_ident = self.trait_def.trait_def.item().ident();
        let message_ident = message.ident();
        let attrs = self
            .trait_def
            .trait_def
            .config()
            .whitelisted_attributes()
            .filter_attr(message.attrs());
        let output_ident = generator::output_ident(message_ident);
        let output = message.output();
        let output_type =
            output.map_or_else(|| quote! { () }, |output| quote! { #output });
        let input_bindings = generator::input_bindings(message.inputs());
        let input_types = generator::input_types(message.inputs());
        let arg_list = generator::generate_argument_list(input_types.iter().cloned());
        let mut_tok = message.mutates().then(|| quote! { mut });
        let cfg_attrs = message.get_cfg_attrs(span);
        quote_spanned!(span =>
            #[allow(clippy::type_complexity)]
            #( #cfg_attrs )*
            type #output_ident = ::sheyth::env::call::CallBuilder<
                Self::Env,
                ::sheyth::env::call::utils::Set< ::sheyth::env::call::Call< Self::Env > >,
                ::sheyth::env::call::utils::Set< ::sheyth::env::call::ExecutionInput<#arg_list> >,
                ::sheyth::env::call::utils::Set< ::sheyth::env::call::utils::ReturnType<#output_type> >,
            >;

            #( #attrs )*
            #[inline]
            fn #message_ident(
                & #mut_tok self
                #( , #input_bindings : #input_types )*
            ) -> Self::#output_ident {
                <::sheyth::env::call::CallBuilder<
                    Self::Env,
                    ::sheyth::env::call::utils::Unset< ::sheyth::env::call::Call< Self::Env > >,
                    ::sheyth::env::call::utils::Set< ::sheyth::env::call::ExecutionInput<#arg_list> >,
                    ::sheyth::env::call::utils::Set< ::sheyth::env::call::utils::ReturnType<#output_type> >,
                > as ::core::convert::From::<_>>::from(
                    <<Self as ::sheyth::codegen::TraitMessageBuilder>::MessageBuilder as #trait_ident>
                        ::#message_ident(
                            & #mut_tok <<Self
                                as ::sheyth::codegen::TraitMessageBuilder>::MessageBuilder
                                as ::core::default::Default>::default()
                            #(
                                , #input_bindings
                            )*
                        )
                )
                    .call(::sheyth::ToAccountId::to_account_id(self))
            }
        )
    }
}
