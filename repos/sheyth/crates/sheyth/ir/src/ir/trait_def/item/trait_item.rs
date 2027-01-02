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

use super::super::SheythAttribute;
use crate::{
    ir::{
        self,
        attrs::SelectorOrWildcard,
        utils,
        utils::extract_cfg_attributes,
    },
    InputsIter,
    Receiver,
};
use proc_macro2::{
    Span,
    TokenStream,
};
use syn::{
    spanned::Spanned as _,
    Result,
};

/// An sheyth! item within an sheyth! trait definition.
#[derive(Debug, Clone)]
pub enum SheythTraitItem<'a> {
    Message(SheythTraitMessage<'a>),
}

impl<'a> SheythTraitItem<'a> {
    /// Returns the Rust identifier of the sheyth! trait item.
    pub fn ident(&self) -> &syn::Ident {
        match self {
            Self::Message(message) => message.ident(),
        }
    }

    /// Returns the sheyth! attributes of the sheyth! trait item.
    pub fn sheyth_attrs(&self) -> SheythAttribute {
        match self {
            Self::Message(message) => message.sheyth_attrs(),
        }
    }

    /// Returns `Some` if the sheyth! trait item is a message.
    pub fn filter_map_message(self) -> Option<SheythTraitMessage<'a>> {
        match self {
            Self::Message(sheyth_trait_message) => Some(sheyth_trait_message),
        }
    }
}

/// A checked sheyth! message of an sheyth! trait definition.
#[derive(Debug, Clone)]
pub struct SheythTraitMessage<'a> {
    item: &'a syn::TraitItemFn,
}

impl<'a> SheythTraitMessage<'a> {
    /// Panic message in case a user encounters invalid attributes.
    const INVALID_ATTRIBUTES_ERRSTR: &'static str =
        "encountered invalid attributes for sheyth! trait message";

    /// Creates a new sheyth! trait definition message.
    pub(super) fn new(item: &'a syn::TraitItemFn) -> Self {
        Self { item }
    }

    /// Analyses and extracts the sheyth! and non-sheyth! attributes of an sheyth! trait message.
    pub(super) fn extract_attributes(
        span: Span,
        attrs: &[syn::Attribute],
    ) -> Result<(SheythAttribute, Vec<syn::Attribute>)> {
        let (sheyth_attrs, non_sheyth_attrs) = ir::sanitize_attributes(
            span,
            attrs.iter().cloned(),
            &ir::AttributeArgKind::Message,
            |arg| {
                match arg.kind() {
                    ir::AttributeArg::Selector(SelectorOrWildcard::Wildcard) =>
                        Err(Some(format_err!(arg.span(), "wildcard selectors are only supported for inherent sheyth! messages or constructors, not for traits."))),
                    ir::AttributeArg::Message
                    | ir::AttributeArg::Payable
                    | ir::AttributeArg::Default
                    | ir::AttributeArg::Selector(_) => Ok(()),
                    _ => Err(None),
                }
            },
        )?;
        Ok((sheyth_attrs, non_sheyth_attrs))
    }

    /// Returns all non-sheyth! attributes.
    pub fn attrs(&self) -> Vec<syn::Attribute> {
        let (_, rust_attrs) = Self::extract_attributes(self.span(), &self.item.attrs)
            .expect(Self::INVALID_ATTRIBUTES_ERRSTR);
        rust_attrs
    }

    /// Returns a list of `cfg` attributes if any.
    pub fn get_cfg_attrs(&self, span: Span) -> Vec<TokenStream> {
        extract_cfg_attributes(&self.attrs(), span)
    }

    /// Returns all sheyth! attributes.
    pub fn sheyth_attrs(&self) -> SheythAttribute {
        let (sheyth_attrs, _) = Self::extract_attributes(self.span(), &self.item.attrs)
            .expect(Self::INVALID_ATTRIBUTES_ERRSTR);
        sheyth_attrs
    }

    /// Returns the original signature of the sheyth! message.
    pub fn sig(&self) -> &syn::Signature {
        &self.item.sig
    }

    /// Returns the `self` receiver of the sheyth! trait message.
    ///
    /// Returns `Ref` for `&self` messages and `RefMut` for `&mut self` messages.
    pub fn receiver(&self) -> Receiver {
        match self.item.sig.inputs.iter().next() {
            Some(syn::FnArg::Receiver(receiver)) => {
                debug_assert!(receiver.reference.is_some());
                if receiver.mutability.is_some() {
                    Receiver::RefMut
                } else {
                    Receiver::Ref
                }
            }
            _ => unreachable!("encountered invalid receiver argument for sheyth! message"),
        }
    }

    /// Returns an iterator over the inputs of the sheyth! trait message.
    pub fn inputs(&self) -> InputsIter {
        InputsIter::from(self)
    }

    /// Returns the return type of the sheyth! message if any.
    pub fn output(&self) -> Option<&syn::Type> {
        match &self.item.sig.output {
            syn::ReturnType::Default => None,
            syn::ReturnType::Type(_, return_type) => Some(return_type),
        }
    }

    /// Returns the Rust identifier of the sheyth! message.
    pub fn ident(&self) -> &syn::Ident {
        &self.item.sig.ident
    }

    /// Returns a local ID unique to the sheyth! trait definition of the sheyth! trait message.
    ///
    /// # Note
    ///
    /// It is a compile error if two sheyth! trait messages share the same local ID.
    /// Although the above scenario is very unlikely since the local ID is computed
    /// solely by the identifier of the sheyth! message.
    pub fn local_id(&self) -> u32 {
        utils::local_message_id(self.ident())
    }

    /// Returns the span of the sheyth! message.
    pub fn span(&self) -> Span {
        self.item.span()
    }

    /// Returns `true` if the sheyth! message may mutate the contract storage.
    pub fn mutates(&self) -> bool {
        self.sig()
            .receiver()
            .map(|receiver| receiver.mutability.is_some())
            .expect("encountered missing receiver for sheyth! message")
    }
}

impl<'a> From<&'a SheythTraitMessage<'a>> for InputsIter<'a> {
    fn from(message: &'a SheythTraitMessage) -> Self {
        Self::new(&message.item.sig.inputs)
    }
}
