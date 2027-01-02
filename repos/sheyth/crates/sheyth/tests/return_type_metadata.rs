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
#[sheyth::contract]
mod contract {
    #[sheyth::trait_definition]
    pub trait TraitDefinition {
        #[sheyth(message)]
        fn get_value(&self) -> u32;
    }

    #[sheyth(storage)]
    pub struct Contract {}

    impl Contract {
        #[sheyth(constructor)]
        pub fn try_new() -> Result<Self, u8> {
            Err(1)
        }
    }

    impl TraitDefinition for Contract {
        #[sheyth(message)]
        fn get_value(&self) -> u32 {
            42
        }
    }
}

#[cfg(test)]
mod tests {
    use scale_info::{
        form::PortableForm,
        Type,
        TypeDef,
        TypeDefPrimitive,
        TypeDefTuple,
    };

    fn generate_metadata() -> sheyth_metadata::SheythProject {
        extern "Rust" {
            fn __sheyth_generate_metadata() -> sheyth_metadata::SheythProject;
        }

        unsafe { __sheyth_generate_metadata() }
    }

    /// Extract the type defs of the `Ok` and `Error` variants of a `Result` type.
    ///
    /// Panics if the type def is not a valid result
    fn extract_result<'a>(
        metadata: &'a sheyth_metadata::SheythProject,
        ty: &'a Type<PortableForm>,
    ) -> (&'a Type<PortableForm>, &'a Type<PortableForm>) {
        assert_eq!(
            "Result",
            format!("{}", ty.path),
            "Message return type should be a Result"
        );
        match &ty.type_def {
            TypeDef::Variant(variant) => {
                assert_eq!(2, variant.variants.len());
                let ok_variant = &variant.variants[0];
                let ok_field = &ok_variant.fields[0];
                let ok_ty = resolve_type(metadata, ok_field.ty.id);
                assert_eq!("Ok", ok_variant.name);

                let err_variant = &variant.variants[1];
                let err_field = &err_variant.fields[0];
                let err_ty = resolve_type(metadata, err_field.ty.id);
                assert_eq!("Err", err_variant.name);

                (ok_ty, err_ty)
            }
            td => panic!("Expected a Variant type def enum, got {td:?}"),
        }
    }

    /// Resolve a type with the given id from the type registry
    fn resolve_type(
        metadata: &sheyth_metadata::SheythProject,
        type_id: u32,
    ) -> &Type<PortableForm> {
        metadata
            .registry()
            .resolve(type_id)
            .unwrap_or_else(|| panic!("No type found in registry with id {type_id}"))
    }

    #[test]
    fn trait_message_metadata_return_value_is_result() {
        let metadata = generate_metadata();

        let message = metadata.spec().messages().iter().next().unwrap();
        assert_eq!("TraitDefinition::get_value", message.label());

        let type_spec = message.return_type().ret_type();
        let ty = resolve_type(&metadata, type_spec.ty().id);
        let (ok_ty, _) = extract_result(&metadata, ty);

        assert_eq!(TypeDef::Primitive(TypeDefPrimitive::U32), ok_ty.type_def);
    }

    #[test]
    fn fallible_constructor_metadata_is_nested_result() {
        let metadata = generate_metadata();
        let constructor = metadata.spec().constructors().iter().next().unwrap();

        assert_eq!("try_new", constructor.label());
        let type_spec = constructor.return_type().ret_type();
        assert_eq!(
            "sheyth_primitives::ConstructorResult",
            format!("{}", type_spec.display_name())
        );

        let outer_result_ty = resolve_type(&metadata, type_spec.ty().id);
        let (outer_ok_ty, outer_err_ty) = extract_result(&metadata, outer_result_ty);
        let (inner_ok_ty, _) = extract_result(&metadata, outer_ok_ty);

        assert_eq!(
            format!("{}", outer_err_ty.path),
            "sheyth_primitives::LangError"
        );

        let unit_ty = TypeDef::Tuple(TypeDefTuple::new_portable(vec![]));
        assert_eq!(
            unit_ty, inner_ok_ty.type_def,
            "Ok variant should be a unit `()` type"
        );
    }
}
