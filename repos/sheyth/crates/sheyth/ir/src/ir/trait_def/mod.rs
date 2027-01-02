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

mod config;
mod item;

#[cfg(test)]
mod tests;

pub use self::{
    config::TraitDefinitionConfig,
    item::{
        SheythItemTrait,
        SheythTraitItem,
        SheythTraitMessage,
        IterInkTraitItems,
    },
};
use super::attrs::SheythAttribute;
use proc_macro2::TokenStream as TokenStream2;
use syn::Result;

/// A checked sheyth! trait definition without its configuration.
#[derive(Debug, PartialEq, Eq)]
pub struct SheythTraitDefinition {
    config: TraitDefinitionConfig,
    item: SheythItemTrait,
}

impl SheythTraitDefinition {
    /// Returns `Ok` if the input matches all requirements for an sheyth! trait definition.
    pub fn new(config: TokenStream2, input: TokenStream2) -> Result<Self> {
        let parsed_config = syn::parse2::<crate::ast::AttributeArgs>(config)?;
        let parsed_item = syn::parse2::<syn::ItemTrait>(input)?;
        let config = TraitDefinitionConfig::try_from(parsed_config)?;
        let item = SheythItemTrait::new(&config, parsed_item)?;
        Ok(Self { config, item })
    }

    /// Constructs an sheyth! trait definition from its raw parts.
    ///
    /// # Note
    ///
    /// This is a test-only API.
    #[cfg(test)]
    pub fn from_raw_parts(config: TraitDefinitionConfig, item: SheythItemTrait) -> Self {
        Self { config, item }
    }
}

impl SheythTraitDefinition {
    /// Returns the sheyth! trait definition config.
    pub fn config(&self) -> &TraitDefinitionConfig {
        &self.config
    }

    /// Returns the sheyth! trait item representing the sheyth! trait definition.
    pub fn item(&self) -> &SheythItemTrait {
        &self.item
    }
}
