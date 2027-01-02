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

use crate::{
    error::ExtError as _,
    ir,
    ir::idents_lint,
    Callable,
};
use proc_macro2::{
    Ident,
    Span,
};
use quote::TokenStreamExt as _;
use std::collections::HashMap;
use syn::{
    spanned::Spanned,
    token,
};

/// The sheyth! module.
///
/// This is the root of all sheyth! smart contracts and is defined similarly to
/// a normal Rust module annotated with
/// `#[sheyth::contract( /* optional configuration */ )]` attribute.
///
/// It contains sheyth! specific items as well as normal Rust items.
///
/// # Example
///
/// ```
/// // #[sheyth::contract] <-- this line belongs to the sheyth! configuration!
/// # use sheyth_ir as ir;
/// # <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
/// mod my_contract {
///     #[sheyth(storage)]
///     pub struct MyStorage {
///         // storage fields
///     }
///
///     #[sheyth(event)]
///     pub struct MyEvent {
///         // event fields
///     }
///
///     impl MyStorage {
///         #[sheyth(constructor)]
///         pub fn my_constructor() -> Self {
///             // constructor initialization
///         }
///
///         #[sheyth(message)]
///         pub fn my_message(&self) {
///             // message statements
///         }
///     }
/// }
/// # }).unwrap();
/// ```
///
/// # Note
///
/// This type has been named after [`syn::ItemMod`] and inherits all of the
/// fields that are required for inline module definitions.
///
/// # Developer Note
///
/// Structurally the sheyth! `Module` mirrors an inline Rust module, for example:
///
/// ```
/// mod rust_module {
///     // some Rust item definitions
/// }
/// ```
///
/// If the capabilities of an inline Rust module change we have to adjust for that.
#[derive(Debug, PartialEq, Eq)]
pub struct ItemMod {
    attrs: Vec<syn::Attribute>,
    vis: syn::Visibility,
    mod_token: token::Mod,
    ident: Ident,
    brace: token::Brace,
    items: Vec<ir::Item>,
}

impl ItemMod {
    /// Ensures that the sheyth! storage struct is not missing and that there are
    /// not multiple sheyth! storage struct definitions for the given slice of items.
    fn ensure_storage_struct_quantity(
        module_span: Span,
        items: &[ir::Item],
    ) -> Result<(), syn::Error> {
        let storage_iter = items
            .iter()
            .filter(|item| matches!(item, ir::Item::Sheyth(ir::SheythItem::Storage(_))));
        if storage_iter.clone().next().is_none() {
            return Err(format_err!(module_span, "missing sheyth! storage struct",))
        }
        if storage_iter.clone().count() >= 2 {
            let mut error = format_err!(
                module_span,
                "encountered multiple sheyth! storage structs, expected exactly one"
            );
            for storage in storage_iter {
                error.combine(format_err!(storage, "sheyth! storage struct here"))
            }
            return Err(error)
        }
        Ok(())
    }

    /// Ensures that the given slice of items contains at least one sheyth! message.
    fn ensure_contains_message(
        module_span: Span,
        items: &[ir::Item],
    ) -> Result<(), syn::Error> {
        let found_message = items
            .iter()
            .filter_map(|item| {
                match item {
                    ir::Item::Sheyth(ir::SheythItem::ImplBlock(item_impl)) => {
                        Some(item_impl.iter_messages())
                    }
                    _ => None,
                }
            })
            .any(|mut messages| messages.next().is_some());
        if !found_message {
            return Err(format_err!(module_span, "missing sheyth! message"))
        }
        Ok(())
    }

    /// Ensures that the given slice of items contains at least one sheyth! constructor.
    fn ensure_contains_constructor(
        module_span: Span,
        items: &[ir::Item],
    ) -> Result<(), syn::Error> {
        let found_constructor = items
            .iter()
            .filter_map(|item| {
                match item {
                    ir::Item::Sheyth(ir::SheythItem::ImplBlock(item_impl)) => {
                        Some(item_impl.iter_constructors())
                    }
                    _ => None,
                }
            })
            .any(|mut constructors| constructors.next().is_some());
        if !found_constructor {
            return Err(format_err!(module_span, "missing sheyth! constructor"))
        }
        Ok(())
    }

    /// Ensures that no sheyth! message or constructor selectors are overlapping.
    ///
    /// # Note
    ///
    /// We differentiate between sheyth! message and sheyth! constructor selectors
    /// since they are dispatched independently from each other and thus are
    /// allowed to have overlapping selectors.
    fn ensure_no_overlapping_selectors(items: &[ir::Item]) -> Result<(), syn::Error> {
        let mut messages = <HashMap<ir::Selector, &ir::Message>>::new();
        let mut constructors = <HashMap<ir::Selector, &ir::Constructor>>::new();
        for item_impl in items
            .iter()
            .filter_map(ir::Item::map_sheyth_item)
            .filter_map(ir::SheythItem::filter_map_impl_block)
        {
            use std::collections::hash_map::Entry;
            /// Kind is either `"message"` or `"constructor"`.
            fn compose_error(
                first_span: Span,
                second_span: Span,
                selector: ir::Selector,
                kind: &str,
            ) -> syn::Error {
                format_err!(
                    second_span,
                    "encountered sheyth! {}s with overlapping selectors (= {:02X?})\n\
                     hint: use #[sheyth(selector = S:u32)] on the callable or \
                     #[sheyth(namespace = N:string)] on the implementation block to \
                     disambiguate overlapping selectors.",
                    kind,
                    selector.to_bytes(),
                )
                .into_combine(format_err!(
                    first_span,
                    "first sheyth! {} with overlapping selector here",
                    kind,
                ))
            }
            for message in item_impl.iter_messages() {
                let selector = message.composed_selector();
                match messages.entry(selector) {
                    Entry::Occupied(overlap) => {
                        return Err(compose_error(
                            overlap.get().span(),
                            message.callable().span(),
                            selector,
                            "message",
                        ))
                    }
                    Entry::Vacant(vacant) => {
                        vacant.insert(message.callable());
                    }
                }
            }
            for constructor in item_impl.iter_constructors() {
                let selector = constructor.composed_selector();
                match constructors.entry(selector) {
                    Entry::Occupied(overlap) => {
                        return Err(compose_error(
                            overlap.get().span(),
                            constructor.callable().span(),
                            selector,
                            "constructor",
                        ))
                    }
                    Entry::Vacant(vacant) => {
                        vacant.insert(constructor.callable());
                    }
                }
            }
        }
        Ok(())
    }

    /// Ensures that:
    /// - At most one wildcard selector exists among sheyth! messages, as well as sheyth!
    ///   constructors.
    /// - Where a wildcard selector is defined for a message, at most one other message is
    ///   defined which must have a well known selector.
    fn ensure_valid_wildcard_selector_usage(
        items: &[ir::Item],
    ) -> Result<(), syn::Error> {
        let mut wildcard_selector: Option<&ir::Message> = None;
        let mut other_messages = Vec::new();
        for item_impl in items
            .iter()
            .filter_map(ir::Item::map_sheyth_item)
            .filter_map(ir::SheythItem::filter_map_impl_block)
        {
            for message in item_impl.iter_messages() {
                if !message.has_wildcard_selector() {
                    other_messages.push(message);
                    continue
                }
                match wildcard_selector {
                    None => wildcard_selector = Some(message.callable()),
                    Some(overlap) => {
                        let err = format_err!(
                            message.callable().span(),
                            "encountered sheyth! messages with overlapping wildcard selectors",
                        );
                        let overlap_err = format_err!(
                            overlap.span(),
                            "first sheyth! message with overlapping wildcard selector here",
                        );
                        return Err(err.into_combine(overlap_err))
                    }
                }
            }

            if let Some(wildcard) = wildcard_selector {
                match other_messages.len() as u32 {
                    0 => return Err(format_err!(
                        wildcard.span(),
                        "missing definition of another message with TODO in tandem with a wildcard \
                        selector",
                    )),
                    1 => {
                        if !other_messages[0].callable().has_wildcard_complement_selector() {
                            return Err(format_err!(
                                other_messages[0].callable().span(),
                                "when using a wildcard selector `selector = _` for an sheyth! message \
                                then the other message must use the wildcard complement `selector = @`"
                            ))
                        }
                    }
                    2.. => {
                        let mut combined = format_err!(
                            wildcard.span(),
                            "exactly one other message must be defined together with a wildcard selector",
                        );
                        for message in &other_messages {
                            if !message.callable().has_wildcard_complement_selector() {
                                combined.combine(
                                    format_err!(
                                        message.callable().span(),
                                        "additional message not permitted together with a wildcard selector",
                                    )
                                )
                            }
                        }
                        return Err(combined)
                    }
                }
            } else {
                for message in &other_messages {
                    if message.callable().has_wildcard_complement_selector() {
                        return Err(format_err!(
                            message.callable().span(),
                            "encountered sheyth! message with wildcard complement `selector = @` but no \
                             wildcard `selector = _` defined"
                        ));
                    }
                }
            }

            let mut wildcard_selector: Option<&ir::Constructor> = None;
            for constructor in item_impl.iter_constructors() {
                if !constructor.has_wildcard_selector() {
                    continue
                }
                match wildcard_selector {
                    None => wildcard_selector = Some(constructor.callable()),
                    Some(overlap) => {
                        return Err(format_err!(
                            constructor.callable().span(),
                            "encountered sheyth! constructor with overlapping wildcard selectors",
                        )
                            .into_combine(format_err!(
                            overlap.span(),
                            "first sheyth! constructor with overlapping wildcard selector here",
                        )))
                    }
                }
            }
        }
        Ok(())
    }
}

impl TryFrom<syn::ItemMod> for ItemMod {
    type Error = syn::Error;

    fn try_from(module: syn::ItemMod) -> Result<Self, Self::Error> {
        let module_span = module.span();
        idents_lint::ensure_no_sheyth_identifiers(&module)?;
        let (brace, items) = match module.content {
            Some((brace, items)) => (brace, items),
            None => {
                return Err(format_err_spanned!(
                    module,
                    "out-of-line sheyth! modules are not supported, use `#[sheyth::contract] mod name {{ ... }}`",
                ))
            }
        };
        let (sheyth_attrs, other_attrs) = ir::partition_attributes(module.attrs)?;
        if !sheyth_attrs.is_empty() {
            let mut error = format_err!(
                module_span,
                "encountered invalid sheyth! attributes on sheyth! module"
            );
            for sheyth_attr in sheyth_attrs {
                error.combine(format_err!(
                    sheyth_attr.span(),
                    "invalid sheyth! attribute on module"
                ))
            }
            return Err(error)
        }
        let items = items
            .into_iter()
            .map(<ir::Item as TryFrom<syn::Item>>::try_from)
            .collect::<Result<Vec<_>, syn::Error>>()?;
        Self::ensure_storage_struct_quantity(module_span, &items)?;
        Self::ensure_contains_message(module_span, &items)?;
        Self::ensure_contains_constructor(module_span, &items)?;
        Self::ensure_no_overlapping_selectors(&items)?;
        Self::ensure_valid_wildcard_selector_usage(&items)?;
        Ok(Self {
            attrs: other_attrs,
            vis: module.vis,
            mod_token: module.mod_token,
            ident: module.ident,
            brace,
            items,
        })
    }
}

impl quote::ToTokens for ItemMod {
    /// We mainly implement this trait for sheyth! module to have a derived
    /// [`Spanned`](`syn::spanned::Spanned`) implementation for it.
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.append_all(
            self.attrs
                .iter()
                .filter(|attr| matches!(attr.style, syn::AttrStyle::Outer)),
        );
        self.vis.to_tokens(tokens);
        self.mod_token.to_tokens(tokens);
        self.ident.to_tokens(tokens);
        self.brace.surround(tokens, |tokens| {
            tokens.append_all(
                self.attrs
                    .iter()
                    .filter(|attr| matches!(attr.style, syn::AttrStyle::Inner(_))),
            );
            tokens.append_all(&self.items);
        });
    }
}

impl ItemMod {
    /// Returns the identifier of the sheyth! module.
    pub fn ident(&self) -> &Ident {
        &self.ident
    }

    /// Returns the storage struct definition for this sheyth! module.
    ///
    /// # Note
    ///
    /// The storage definition is the struct that has been annotated with
    /// `#[sheyth(storage)]`. This struct is required to be defined in the root
    /// of the sheyth! inline module.
    ///
    /// # Panics
    ///
    /// If zero or multiple `#[sheyth(storage)]` annotated structs were found in
    /// the sheyth! module. This can be expected to never happen since upon
    /// construction of an sheyth! module it is asserted that exactly one
    /// `#[sheyth(storage)]` struct exists.
    pub fn storage(&self) -> &ir::Storage {
        let mut iter = IterInkItems::new(self)
            .filter_map(|sheyth_item| sheyth_item.filter_map_storage_item());
        let storage = iter
            .next()
            .expect("encountered sheyth! module without a storage struct");
        assert!(
            iter.next().is_none(),
            "encountered multiple storage structs in sheyth! module"
        );
        storage
    }

    /// Returns all (sheyth! and non-sheyth! specific) item definitions of the sheyth! inline
    /// module.
    pub fn items(&self) -> &[ir::Item] {
        self.items.as_slice()
    }

    /// Returns an iterator yielding all sheyth! implementation blocks.
    ///
    /// # Note
    ///
    /// An sheyth! implementation block can be either an inherent `impl` block
    /// directly defined for the contract's storage struct if it includes at
    /// least one `#[sheyth(message)]` or `#[sheyth(constructor)]` annotation, e.g.:
    ///
    /// ```
    /// # use sheyth_ir as ir;
    /// # <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
    /// # mod my_module {
    /// # #[sheyth(storage)]
    /// # pub struct MyStorage {
    /// #     /* storage fields */
    /// # }
    /// #
    /// impl MyStorage {
    /// #   #[sheyth(constructor)]
    /// #   pub fn my_constructor() -> Self {
    /// #       /* constructor implementation */
    /// #   }
    /// #
    ///     #[sheyth(message)]
    ///     pub fn my_message(&self) {
    ///         // message implementation
    ///     }
    /// }
    /// # }}).unwrap();
    /// ```
    ///
    /// Also an implementation block can be defined as a trait implementation
    /// for the sheyth! storage struct using the `#[sheyth(impl)]` annotation even
    /// if none of its interior items have any sheyth! specific attributes on them,
    /// e.g.:
    ///
    /// ```
    /// # use sheyth_ir as ir;
    /// # <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
    /// # mod my_module {
    /// # #[sheyth(storage)]
    /// # pub struct MyStorage {
    /// #     /* storage fields */
    /// # }
    /// #
    /// #[sheyth(impl)]
    /// impl MyStorage {
    ///     fn my_method(&self) -> i32 {
    ///         // method implementation
    ///     }
    /// }
    /// #
    /// # impl MyStorage {
    /// #   #[sheyth(constructor)]
    /// #   pub fn my_constructor() -> Self {
    /// #       /* constructor implementation */
    /// #   }
    /// #
    /// #   #[sheyth(message)]
    /// #   pub fn my_message(&self) {
    /// #       /* message implementation */
    /// #   }
    /// # }
    /// # }}).unwrap();
    /// ```
    pub fn impls(&self) -> IterItemImpls {
        IterItemImpls::new(self)
    }

    /// Returns an iterator yielding all event definitions in this sheyth! module.
    pub fn events(&self) -> IterEvents {
        IterEvents::new(self)
    }

    /// Returns all non-sheyth! attributes of the sheyth! module.
    pub fn attrs(&self) -> &[syn::Attribute] {
        &self.attrs
    }

    /// Returns the visibility of the sheyth! module.
    pub fn vis(&self) -> &syn::Visibility {
        &self.vis
    }
}

/// Iterator yielding sheyth! item definitions of the sheyth! smart contract.
pub struct IterInkItems<'a> {
    items_iter: core::slice::Iter<'a, ir::Item>,
}

impl<'a> IterInkItems<'a> {
    /// Creates a new sheyth! module items iterator.
    fn new(sheyth_module: &'a ItemMod) -> Self {
        Self {
            items_iter: sheyth_module.items.iter(),
        }
    }
}

impl<'a> Iterator for IterInkItems<'a> {
    type Item = &'a ir::SheythItem;

    fn next(&mut self) -> Option<Self::Item> {
        'repeat: loop {
            match self.items_iter.next() {
                None => return None,
                Some(item) => {
                    if let Some(event) = item.map_sheyth_item() {
                        return Some(event)
                    }
                    continue 'repeat
                }
            }
        }
    }
}

/// Iterator yielding all sheyth! event definitions within the sheyth!
/// [`ItemMod`](`crate::ir::ItemMod`).
pub struct IterEvents<'a> {
    items_iter: IterInkItems<'a>,
}

impl<'a> IterEvents<'a> {
    /// Creates a new sheyth! events iterator.
    fn new(sheyth_module: &'a ItemMod) -> Self {
        Self {
            items_iter: IterInkItems::new(sheyth_module),
        }
    }
}

impl<'a> Iterator for IterEvents<'a> {
    type Item = &'a ir::Event;

    fn next(&mut self) -> Option<Self::Item> {
        'repeat: loop {
            match self.items_iter.next() {
                None => return None,
                Some(sheyth_item) => {
                    if let Some(event) = sheyth_item.filter_map_event_item() {
                        return Some(event)
                    }
                    continue 'repeat
                }
            }
        }
    }
}

/// Iterator yielding all sheyth! implementation block definitions within the sheyth!
/// [`ItemMod`](`crate::ir::ItemMod`).
pub struct IterItemImpls<'a> {
    items_iter: IterInkItems<'a>,
}

impl<'a> IterItemImpls<'a> {
    /// Creates a new sheyth! implementation blocks iterator.
    fn new(sheyth_module: &'a ItemMod) -> Self {
        Self {
            items_iter: IterInkItems::new(sheyth_module),
        }
    }
}

impl<'a> Iterator for IterItemImpls<'a> {
    type Item = &'a ir::ItemImpl;

    fn next(&mut self) -> Option<Self::Item> {
        'repeat: loop {
            match self.items_iter.next() {
                None => return None,
                Some(sheyth_item) => {
                    if let Some(event) = sheyth_item.filter_map_impl_block() {
                        return Some(event)
                    }
                    continue 'repeat
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate as ir;

    #[test]
    fn item_mod_try_from_works() {
        let item_mods: Vec<syn::ItemMod> = vec![
            syn::parse_quote! {
                mod minimal {
                    #[sheyth(storage)]
                    pub struct Minimal {}

                    impl Minimal {
                        #[sheyth(constructor)]
                        pub fn new() -> Self {}
                        #[sheyth(message)]
                        pub fn minimal_message(&self) {}
                    }
                }
            },
            syn::parse_quote! {
                mod flipper {
                    #[sheyth(storage)]
                    pub struct Flipper {
                        value: bool,
                    }

                    impl Default for Flipper {
                        #[sheyth(constructor)]
                        fn default() -> Self {
                            Self { value: false }
                        }
                    }

                    impl Flipper {
                        #[sheyth(message)]
                        pub fn flip(&mut self) {
                            self.value = !self.value
                        }

                        #[sheyth(message)]
                        pub fn get(&self) -> bool {
                            self.value
                        }
                    }
                }
            },
        ];
        for item_mod in item_mods {
            assert!(<ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(item_mod).is_ok())
        }
    }

    fn assert_fail(item_mod: syn::ItemMod, expected_err: &str) {
        assert_eq!(
            <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(item_mod)
                .map_err(|err| err.to_string()),
            Err(expected_err.to_string()),
        );
    }

    #[test]
    fn missing_storage_struct_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}
                        #[sheyth(message)]
                        pub fn my_message(&self) {}
                    }
                }
            },
            "missing sheyth! storage struct",
        )
    }

    #[test]
    fn multiple_storage_struct_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyFirstStorage {}
                    #[sheyth(storage)]
                    pub struct MySecondStorage {}
                    impl MyFirstStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}
                        #[sheyth(message)]
                        pub fn my_message(&self) {}
                    }
                }
            },
            "encountered multiple sheyth! storage structs, expected exactly one",
        )
    }

    #[test]
    fn missing_constructor_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(message)]
                        pub fn my_message(&self) {}
                    }
                }
            },
            "missing sheyth! constructor",
        )
    }

    #[test]
    fn missing_message_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}
                    }
                }
            },
            "missing sheyth! message",
        )
    }

    #[test]
    fn invalid_out_of_line_module_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module;
            },
            "out-of-line sheyth! modules are not supported, use `#[sheyth::contract] mod name { ... }`",
        )
    }

    #[test]
    fn conflicting_attributes_fails() {
        assert_fail(
            syn::parse_quote! {
                #[sheyth(namespace = "my_namespace")]
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}
                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}
                        #[sheyth(message)]
                        pub fn my_message(&self) {}
                    }
                }
            },
            "encountered invalid sheyth! attributes on sheyth! module",
        )
    }

    #[test]
    fn overlapping_messages_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = 0xDEADBEEF)]
                        pub fn my_message_1(&self) {}
                    }

                    impl MyStorage {
                        #[sheyth(message, selector = 0xDEADBEEF)]
                        pub fn my_message_2(&self) {}
                    }
                }
            },
            "encountered sheyth! messages with overlapping selectors (= [DE, AD, BE, EF])\n\
            hint: use #[sheyth(selector = S:u32)] on the callable or #[sheyth(namespace = N:string)] \
            on the implementation block to disambiguate overlapping selectors.",
        );
    }

    #[test]
    fn overlapping_constructors_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor, selector = 0xDEADBEEF)]
                        pub fn my_constructor_1() -> Self {}

                        #[sheyth(message)]
                        pub fn my_message_1(&self) {}
                    }

                    impl MyStorage {
                        #[sheyth(constructor, selector = 0xDEADBEEF)]
                        pub fn my_constructor_2() -> Self {}
                    }
                }
            },
            "encountered sheyth! constructors with overlapping selectors (= [DE, AD, BE, EF])\n\
            hint: use #[sheyth(selector = S:u32)] on the callable or #[sheyth(namespace = N:string)] \
            on the implementation block to disambiguate overlapping selectors.",
        );
    }

    #[test]
    fn overlapping_trait_impls_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl first::MyTrait for MyStorage {
                        #[sheyth(constructor)]
                        fn my_constructor() -> Self {}

                        #[sheyth(message)]
                        fn my_message(&self) {}
                    }

                    impl second::MyTrait for MyStorage {
                        #[sheyth(message)]
                        fn my_message(&self) {}
                    }
                }
            },
            "encountered sheyth! messages with overlapping selectors (= [04, C4, 94, 46])\n\
            hint: use #[sheyth(selector = S:u32)] on the callable or #[sheyth(namespace = N:string)] \
            on the implementation block to disambiguate overlapping selectors.",
        );
    }

    #[test]
    fn allow_overlap_between_messages_and_constructors() {
        assert!(
            <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor, selector = 0xDEADBEEF)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = 0xDEADBEEF)]
                        pub fn my_message(&self) {}
                    }
                }
            })
            .is_ok()
        );
    }

    #[test]
    fn overlapping_wildcard_selectors_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn my_message1(&self) {}

                        #[sheyth(message, selector = _)]
                        pub fn my_message2(&self) {}
                    }
                }
            },
            "encountered sheyth! messages with overlapping wildcard selectors",
        );
    }

    #[test]
    fn wildcard_selector_on_constructor_works() {
        assert!(
            <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor, selector = _)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message)]
                        pub fn my_message(&self) {}
                    }
                }
            })
            .is_ok()
        );
    }

    #[test]
    fn overlap_between_wildcard_selector_and_composed_selector_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _, selector = 0xCAFEBABE)]
                        pub fn my_message(&self) {}
                    }
                }
            },
            "encountered sheyth! attribute arguments with equal kinds",
        );
    }

    #[test]
    fn wildcard_selector_and_one_other_message_with_well_known_selector_works() {
        assert!(
            <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn fallback(&self) {}

                        #[sheyth(message, selector = 0x9BAE9D5E)]
                        pub fn wildcard_complement_message(&self) {}
                    }
                }
            })
            .is_ok()
        );
    }

    #[test]
    fn wildcard_selector_and_one_other_message_with_wildcard_complement_selector_works() {
        assert!(
            <ir::ItemMod as TryFrom<syn::ItemMod>>::try_from(syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn fallback(&self) {}

                        #[sheyth(message, selector = @)]
                        pub fn wildcard_complement_message(&self) {}
                    }
                }
            })
            .is_ok()
        );
    }

    #[test]
    fn wildcard_selector_without_other_message_fails() {
        assert_fail(syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn fallback(&self) {}
                    }
                }
            },
            "missing definition of another message with TODO in tandem with a wildcard selector"
        )
    }

    #[test]
    fn wildcard_selector_and_one_other_message_without_well_known_selector_fails() {
        assert_fail(syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn fallback(&self) {}

                        #[sheyth(message)]
                        pub fn other_message_without_well_known_selector(&self) {}
                    }
                }
            },
"when using a wildcard selector `selector = _` for an sheyth! message then the other \
            message must use the wildcard complement `selector = @`"
        );
    }

    #[test]
    fn wildcard_selector_with_two_other_messages() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn fallback(&self) {}

                        #[sheyth(message, selector = 0x00000000)]
                        pub fn wildcard_complement_message(&self) {}

                        #[sheyth(message)]
                        pub fn another_message_not_allowed(&self) {}
                    }
                }
            },
            "exactly one other message must be defined together with a wildcard selector",
        );
    }

    #[test]
    fn wildcard_selector_with_many_other_messages() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = _)]
                        pub fn fallback(&self) {}

                        #[sheyth(message, selector = @)]
                        pub fn wildcard_complement(&self) {}

                        #[sheyth(message)]
                        pub fn another_message_not_allowed1(&self) {}

                        #[sheyth(message)]
                        pub fn another_message_not_allowed2(&self) {}

                        #[sheyth(message)]
                        pub fn another_message_not_allowed3(&self) {}
                    }
                }
            },
            "exactly one other message must be defined together with a wildcard selector",
        );
    }

    #[test]
    fn wildcard_complement_used_without_wildcard_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = @)]
                        pub fn uses_reserved_wildcard_other_message_selector(&self) {}
                    }
                }
            },
            "encountered sheyth! message with wildcard complement `selector = @` but no \
            wildcard `selector = _` defined",
        )
    }

    #[test]
    fn wildcard_reserved_selector_used_without_wildcard_fails() {
        assert_fail(
            syn::parse_quote! {
                mod my_module {
                    #[sheyth(storage)]
                    pub struct MyStorage {}

                    impl MyStorage {
                        #[sheyth(constructor)]
                        pub fn my_constructor() -> Self {}

                        #[sheyth(message, selector = 0x9BAE9D5E)]
                        pub fn uses_reserved_wildcard_other_message_selector(&self) {}
                    }
                }
            },
            "encountered sheyth! message with wildcard complement `selector = @` but no \
            wildcard `selector = _` defined",
        )
    }
}
