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

use crate::traits::{
    AutoKey,
    Packed,
    StorableHint,
    StorageKey,
};
use core::marker::PhantomData;
use sheyth_primitives::Key;
use sheyth_storage_traits::Storable;
use scale::{
    Encode,
    Error,
    Input,
    Output,
};

/// A mapping of key-value pairs directly into contract storage.
///
/// # Important
///
/// The mapping requires its own pre-defined storage key where to store values. By
/// default, the is automatically calculated using [`AutoKey`](crate::traits::AutoKey)
/// during compilation. However, anyone can specify a storage key using
/// [`ManualKey`](crate::traits::ManualKey). Specifying the storage key can be helpful for
/// upgradeable contracts or you want to be resistant to future changes of storage key
/// calculation strategy.
///
/// This is an example of how you can do this:
/// ```rust
/// # use sheyth::env::{
/// #     Environment,
/// #     DefaultEnvironment,
/// # };
/// # type AccountId = <DefaultEnvironment as Environment>::AccountId;
///
/// # #[sheyth::contract]
/// # mod my_module {
/// use sheyth::storage::{
///     traits::ManualKey,
///     Mapping,
/// };
///
/// #[sheyth(storage)]
/// #[derive(Default)]
/// pub struct MyContract {
///     balances: Mapping<AccountId, Balance, ManualKey<123>>,
/// }
///
/// impl MyContract {
///     #[sheyth(constructor)]
///     pub fn new() -> Self {
///         let mut instance = Self::default();
///         let caller = Self::env().caller();
///         let value: Balance = Default::default();
///         instance.balances.insert(&caller, &value);
///         instance
///     }
///
/// #   #[sheyth(message)]
/// #   pub fn my_message(&self) { }
/// }
/// # }
/// ```
///
/// More usage examples can be found [in the sheyth! examples](https://github.com/use-ink/ink-examples).
#[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
pub struct Mapping<K, V: Packed, KeyType: StorageKey = AutoKey> {
    #[allow(clippy::type_complexity)]
    _marker: PhantomData<fn() -> (K, V, KeyType)>,
}

/// We implement this manually because the derived implementation adds trait bounds.
impl<K, V, KeyType> Default for Mapping<K, V, KeyType>
where
    V: Packed,
    KeyType: StorageKey,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V, KeyType> Mapping<K, V, KeyType>
where
    V: Packed,
    KeyType: StorageKey,
{
    /// Creates a new empty `Mapping`.
    pub const fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }
}

impl<K, V, KeyType> ::core::fmt::Debug for Mapping<K, V, KeyType>
where
    V: Packed,
    KeyType: StorageKey,
{
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mapping")
            .field("key", &KeyType::KEY)
            .finish()
    }
}

impl<K, V, KeyType> Mapping<K, V, KeyType>
where
    K: Encode,
    V: Packed,
    KeyType: StorageKey,
{
    /// Insert the given `value` to the contract storage.
    ///
    /// Returns the size in bytes of the pre-existing value at the specified key if any.
    ///
    /// # Panics
    ///
    /// Traps if encoding the `key` together with the `value` doesn't fit into the static
    /// buffer.
    #[inline]
    pub fn insert<Q, R>(&mut self, key: Q, value: &R) -> Option<u32>
    where
        Q: scale::EncodeLike<K>,
        R: Storable + scale::EncodeLike<V>,
    {
        sheyth_env::set_contract_storage(&(&KeyType::KEY, key), value)
    }

    /// Try to insert the given `value` into the mapping under given `key`.
    ///
    /// Fails if `key` or `value` exceeds the static buffer size.
    ///
    /// Returns:
    /// - `Ok(Some(_))` if the value was inserted successfully, containing the size in
    ///   bytes of the pre-existing value at the specified key if any.
    /// - `Ok(None)` if the insert was successful but there was no pre-existing value.
    /// - `Err(_)` if encoding the `key` together with the `value` exceeds the static
    ///   buffer size.
    #[inline]
    pub fn try_insert<Q, R>(&mut self, key: Q, value: &R) -> sheyth_env::Result<Option<u32>>
    where
        Q: scale::EncodeLike<K>,
        R: Storable + scale::EncodeLike<V>,
    {
        let key_size = <Q as Encode>::encoded_size(&key);

        if key_size > sheyth_env::BUFFER_SIZE {
            return Err(sheyth_env::Error::BufferTooSmall)
        }

        let value_size = <R as Storable>::encoded_size(value);

        if key_size.saturating_add(value_size) > sheyth_env::BUFFER_SIZE {
            return Err(sheyth_env::Error::BufferTooSmall)
        }

        Ok(self.insert(key, value))
    }

    /// Get the `value` at `key` from the contract storage.
    ///
    /// Returns `None` if no `value` exists at the given `key`.
    ///
    /// # Panics
    ///
    /// Traps if the the encoded `key` or `value` doesn't fit into the static buffer.
    #[inline]
    pub fn get<Q>(&self, key: Q) -> Option<V>
    where
        Q: scale::EncodeLike<K>,
    {
        sheyth_env::get_contract_storage(&(&KeyType::KEY, key))
            .unwrap_or_else(|error| panic!("Failed to get value in Mapping: {error:?}"))
    }

    /// Try to get the `value` at the given `key`.
    ///
    /// Returns:
    /// - `Some(Ok(_))` containing the value if it existed and was decoded successfully.
    /// - `Some(Err(_))` if either (a) the encoded key doesn't fit into the static buffer
    ///   or (b) the value existed but its length exceeds the static buffer size.
    /// - `None` if there was no value under this mapping key.
    #[inline]
    pub fn try_get<Q>(&self, key: Q) -> Option<sheyth_env::Result<V>>
    where
        Q: scale::EncodeLike<K>,
    {
        let key_size = <Q as Encode>::encoded_size(&key);

        if key_size > sheyth_env::BUFFER_SIZE {
            return Some(Err(sheyth_env::Error::BufferTooSmall))
        }

        let value_size: usize =
            sheyth_env::contains_contract_storage(&(&KeyType::KEY, &key))?
                .try_into()
                .expect("targets of less than 32bit pointer size are not supported; qed");

        if key_size.saturating_add(value_size) > sheyth_env::BUFFER_SIZE {
            return Some(Err(sheyth_env::Error::BufferTooSmall))
        }

        self.get(key).map(Ok)
    }

    /// Removes the `value` at `key`, returning the previous `value` at `key` from
    /// storage.
    ///
    /// Returns `None` if no `value` exists at the given `key`.
    ///
    /// # Panics
    ///
    /// Traps if the encoded `key` or `value` doesn't fit into the static buffer.
    ///
    /// # Warning
    ///
    /// This method uses the
    /// [unstable interface](https://github.com/paritytech/substrate/tree/master/frame/contracts#unstable-interfaces),
    /// which is unsafe and normally is not available on production chains.
    #[inline]
    pub fn take<Q>(&self, key: Q) -> Option<V>
    where
        Q: scale::EncodeLike<K>,
    {
        sheyth_env::take_contract_storage(&(&KeyType::KEY, key))
            .unwrap_or_else(|error| panic!("Failed to take value in Mapping: {error:?}"))
    }

    /// Try to take the `value` at the given `key`.
    /// On success, this operation will remove the value from the mapping
    ///
    /// Returns:
    /// - `Some(Ok(_))` containing the value if it existed and was decoded successfully.
    /// - `Some(Err(_))` if either (a) the encoded key doesn't fit into the static buffer
    ///   or (b) the value existed but its length exceeds the static buffer size.
    /// - `None` if there was no value under this mapping key.
    ////
    /// # Warning
    ///
    /// This method uses the
    /// [unstable interface](https://github.com/paritytech/substrate/tree/master/frame/contracts#unstable-interfaces),
    /// which is unsafe and normally is not available on production chains.
    #[inline]
    pub fn try_take<Q>(&self, key: Q) -> Option<sheyth_env::Result<V>>
    where
        Q: scale::EncodeLike<K>,
    {
        let key_size = <Q as Encode>::encoded_size(&key);

        if key_size > sheyth_env::BUFFER_SIZE {
            return Some(Err(sheyth_env::Error::BufferTooSmall))
        }

        let value_size: usize =
            sheyth_env::contains_contract_storage(&(&KeyType::KEY, &key))?
                .try_into()
                .expect("targets of less than 32bit pointer size are not supported; qed");

        if key_size.saturating_add(value_size) > sheyth_env::BUFFER_SIZE {
            return Some(Err(sheyth_env::Error::BufferTooSmall))
        }

        self.take(key).map(Ok)
    }

    /// Get the size in bytes of a value stored at `key` in the contract storage.
    ///
    /// Returns `None` if no `value` exists at the given `key`.
    #[inline]
    pub fn size<Q>(&self, key: Q) -> Option<u32>
    where
        Q: scale::EncodeLike<K>,
    {
        sheyth_env::contains_contract_storage(&(&KeyType::KEY, key))
    }

    /// Checks if a value is stored at the given `key` in the contract storage.
    ///
    /// Returns `false` if no `value` exists at the given `key`.
    #[inline]
    pub fn contains<Q>(&self, key: Q) -> bool
    where
        Q: scale::EncodeLike<K>,
    {
        sheyth_env::contains_contract_storage(&(&KeyType::KEY, key)).is_some()
    }

    /// Clears the value at `key` from storage.
    #[inline]
    pub fn remove<Q>(&self, key: Q)
    where
        Q: scale::EncodeLike<K>,
    {
        sheyth_env::clear_contract_storage(&(&KeyType::KEY, key));
    }
}

impl<K, V, KeyType> Storable for Mapping<K, V, KeyType>
where
    V: Packed,
    KeyType: StorageKey,
{
    #[inline]
    fn encode<T: Output + ?Sized>(&self, _dest: &mut T) {}

    #[inline]
    fn decode<I: Input>(_input: &mut I) -> Result<Self, Error> {
        Ok(Default::default())
    }

    #[inline]
    fn encoded_size(&self) -> usize {
        0
    }
}

impl<K, V, Key, InnerKey> StorableHint<Key> for Mapping<K, V, InnerKey>
where
    V: Packed,
    Key: StorageKey,
    InnerKey: StorageKey,
{
    type Type = Mapping<K, V, Key>;
    type PreferredKey = InnerKey;
}

impl<K, V, KeyType> StorageKey for Mapping<K, V, KeyType>
where
    V: Packed,
    KeyType: StorageKey,
{
    const KEY: Key = KeyType::KEY;
}

#[cfg(feature = "std")]
const _: () = {
    use crate::traits::StorageLayout;
    use sheyth_metadata::layout::{
        Layout,
        LayoutKey,
        RootLayout,
    };

    impl<K, V, KeyType> StorageLayout for Mapping<K, V, KeyType>
    where
        K: scale_info::TypeInfo + 'static,
        V: Packed + StorageLayout + scale_info::TypeInfo + 'static,
        KeyType: StorageKey + scale_info::TypeInfo + 'static,
    {
        fn layout(_: &Key) -> Layout {
            Layout::Root(RootLayout::new(
                LayoutKey::from(&KeyType::KEY),
                <V as StorageLayout>::layout(&KeyType::KEY),
                scale_info::meta_type::<Self>(),
            ))
        }
    }
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::ManualKey;

    #[test]
    fn insert_and_get_work() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mut mapping: Mapping<u8, _> = Mapping::new();
            mapping.insert(1, &2);
            assert_eq!(mapping.get(1), Some(2));

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn insert_and_get_work_for_two_mapping_with_same_manual_key() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mut mapping: Mapping<u8, u8, ManualKey<123>> = Mapping::new();
            mapping.insert(1, &2);

            let mapping2: Mapping<u8, u8, ManualKey<123>> = Mapping::new();
            assert_eq!(mapping2.get(1), Some(2));

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn gets_default_if_no_key_set() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mapping: Mapping<u8, u8> = Mapping::new();
            assert_eq!(mapping.get(1), None);

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn insert_and_take_work() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mut mapping: Mapping<u8, _> = Mapping::new();
            mapping.insert(1, &2);
            assert_eq!(mapping.take(1), Some(2));
            assert!(mapping.get(1).is_none());

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn take_empty_value_work() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mapping: Mapping<u8, u8> = Mapping::new();
            assert_eq!(mapping.take(1), None);

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn can_clear_entries() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            // Given
            let mut mapping: Mapping<u8, u8> = Mapping::new();

            mapping.insert(1, &2);
            assert_eq!(mapping.get(1), Some(2));

            // When
            mapping.remove(1);

            // Then
            assert_eq!(mapping.get(1), None);

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn can_clear_unexistent_entries() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            // Given
            let mapping: Mapping<u8, u8> = Mapping::new();

            // When
            mapping.remove(1);

            // Then
            assert_eq!(mapping.get(1), None);

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn fallible_storage_works_for_fitting_data() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mut mapping: Mapping<u8, [u8; sheyth_env::BUFFER_SIZE - 1]> = Mapping::new();

            let key = 0;
            let value = [0u8; sheyth_env::BUFFER_SIZE - 1];

            assert_eq!(mapping.try_insert(key, &value), Ok(None));
            assert_eq!(mapping.try_get(key), Some(Ok(value)));
            assert_eq!(mapping.try_take(key), Some(Ok(value)));
            assert_eq!(mapping.try_get(key), None);

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn fallible_storage_fails_gracefully_for_overgrown_data() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mut mapping: Mapping<u8, [u8; sheyth_env::BUFFER_SIZE]> = Mapping::new();

            let key = 0;
            let value = [0u8; sheyth_env::BUFFER_SIZE];

            assert_eq!(mapping.try_get(0), None);
            assert_eq!(
                mapping.try_insert(key, &value),
                Err(sheyth_env::Error::BufferTooSmall)
            );

            // The off-chain impl conveniently uses a Vec for encoding,
            // allowing writing values exceeding the static buffer size.
            sheyth_env::set_contract_storage(&(&mapping.key(), key), &value);
            assert_eq!(
                mapping.try_get(key),
                Some(Err(sheyth_env::Error::BufferTooSmall))
            );
            assert_eq!(
                mapping.try_take(key),
                Some(Err(sheyth_env::Error::BufferTooSmall))
            );

            Ok(())
        })
        .unwrap()
    }

    #[test]
    fn fallible_storage_considers_key_size() {
        sheyth_env::test::run_test::<sheyth_env::DefaultEnvironment, _>(|_| {
            let mut mapping: Mapping<[u8; sheyth_env::BUFFER_SIZE + 1], u8> = Mapping::new();

            let key = [0u8; sheyth_env::BUFFER_SIZE + 1];
            let value = 0;

            // Key is already too large, so this should fail anyways.
            assert_eq!(
                mapping.try_insert(key, &value),
                Err(sheyth_env::Error::BufferTooSmall)
            );

            // The off-chain impl conveniently uses a Vec for encoding,
            // allowing writing values exceeding the static buffer size.
            sheyth_env::set_contract_storage(&(&mapping.key(), key), &value);
            assert_eq!(
                mapping.try_get(key),
                Some(Err(sheyth_env::Error::BufferTooSmall))
            );
            assert_eq!(
                mapping.try_take(key),
                Some(Err(sheyth_env::Error::BufferTooSmall))
            );

            Ok(())
        })
        .unwrap()
    }
}
