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

#[sheyth::event(anonymous)]
pub struct AnonymousEvent {
    #[sheyth(topic)]
    pub topic: [u8; 32],
    pub field_1: u32,
}

#[sheyth::contract]
pub mod events {
    #[sheyth(storage)]
    pub struct Events {
        value: bool,
    }

    #[sheyth(event)]
    pub struct InlineFlipped {
        value: bool,
    }

    #[sheyth(
        event,
        signature_topic = "1111111111111111111111111111111111111111111111111111111111111111"
    )]
    pub struct InlineCustomFlipped {
        value: bool,
    }

    #[sheyth(event)]
    #[sheyth(anonymous)]
    pub struct InlineAnonymousEvent {
        #[sheyth(topic)]
        pub topic: [u8; 32],
        pub field_1: u32,
    }

    impl Events {
        /// Creates a new events smart contract initialized with the given value.
        #[sheyth(constructor)]
        pub fn new(init_value: bool) -> Self {
            Self { value: init_value }
        }

        /// Flips the current value of the boolean.
        #[sheyth(message)]
        pub fn flip_with_foreign_event(&mut self) {
            self.value = !self.value;
            self.env()
                .emit_event(event_def::ForeignFlipped { value: self.value })
        }

        /// Flips the current value of the boolean.
        #[sheyth(message)]
        pub fn flip_with_inline_event(&mut self) {
            self.value = !self.value;
            self.env().emit_event(InlineFlipped { value: self.value })
        }

        /// Flips the current value of the boolean.
        #[sheyth(message)]
        pub fn flip_with_inline_custom_event(&mut self) {
            self.value = !self.value;
            self.env()
                .emit_event(InlineCustomFlipped { value: self.value })
        }

        /// Emit an event with a 32 byte topic.
        #[sheyth(message)]
        pub fn emit_32_byte_topic_event(&self, maybe_hash: Option<[u8; 32]>) {
            self.env().emit_event(event_def::ThirtyTwoByteTopics {
                hash: [0x42; 32],
                maybe_hash,
            })
        }

        /// Emit an event from a different crate.
        #[sheyth(message)]
        pub fn emit_event_from_a_different_crate(&self, maybe_hash: Option<[u8; 32]>) {
            self.env().emit_event(event_def2::EventDefAnotherCrate {
                hash: [0x42; 32],
                maybe_hash,
            })
        }

        /// Emit a inline and standalone anonymous events
        #[sheyth(message)]
        pub fn emit_anonymous_events(&self, topic: [u8; 32]) {
            self.env()
                .emit_event(InlineAnonymousEvent { topic, field_1: 42 });
            self.env()
                .emit_event(super::AnonymousEvent { topic, field_1: 42 });
        }
    }

    /// Implementing the trait from the `event_def_unused` crate includes all defined
    /// events there.
    impl event_def_unused::FlipperTrait for Events {
        #[sheyth(message)]
        fn flip(&mut self) {
            self.value = !self.value;
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use sheyth::scale::Decode as _;

        #[test]
        fn collects_specs_for_all_linked_and_used_events() {
            let event_specs = sheyth::metadata::collect_events();
            assert_eq!(8, event_specs.len());

            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"ForeignFlipped"));
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"InlineFlipped"));
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"InlineCustomFlipped"));
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"ThirtyTwoByteTopics"));
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"EventDefAnotherCrate"));
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"AnonymousEvent"));
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"InlineAnonymousEvent"));

            // The event is not used in the code by being included in the metadata
            // because we implement trait form `event_def_unused` crate.
            assert!(event_specs
                .iter()
                .any(|evt| evt.label() == &"EventDefUnused"));
        }

        #[sheyth::test]
        fn it_works() {
            let mut events = Events::new(false);
            events.flip_with_foreign_event();

            let emitted_events = sheyth::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(1, emitted_events.len());
            let event = &emitted_events[0];

            let decoded_event = <event_def::ForeignFlipped>::decode(&mut &event.data[..])
                .expect("encountered invalid contract event data buffer");
            assert!(decoded_event.value);
        }

        #[sheyth::test]
        fn option_topic_some_has_topic() {
            let events = Events::new(false);
            events.emit_32_byte_topic_event(Some([0xAA; 32]));

            let emitted_events = sheyth::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(1, emitted_events.len());
            let event = &emitted_events[0];

            assert_eq!(event.topics.len(), 3);
            let signature_topic =
                <event_def::ThirtyTwoByteTopics as sheyth::env::Event>::SIGNATURE_TOPIC
                    .map(|topic| topic.to_vec());
            assert_eq!(Some(&event.topics[0]), signature_topic.as_ref());
            assert_eq!(event.topics[1], [0x42; 32]);
            assert_eq!(
                event.topics[2], [0xAA; 32],
                "option topic should be published"
            );
        }

        #[sheyth::test]
        fn option_topic_none_encoded_as_0() {
            let events = Events::new(false);
            events.emit_32_byte_topic_event(None);

            let emitted_events = sheyth::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(1, emitted_events.len());
            let event = &emitted_events[0];

            let signature_topic =
                <event_def::ThirtyTwoByteTopics as sheyth::env::Event>::SIGNATURE_TOPIC
                    .map(|topic| topic.to_vec())
                    .unwrap();

            let expected_topics = vec![
                signature_topic,
                [0x42; 32].to_vec(),
                [0x00; 32].to_vec(), // None is encoded as 0x00
            ];
            assert_eq!(expected_topics, event.topics);
        }

        #[sheyth::test]
        fn custom_signature_topic() {
            let mut events = Events::new(false);
            events.flip_with_inline_custom_event();

            let emitted_events = sheyth::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(1, emitted_events.len());

            let signature_topic =
                <InlineCustomFlipped as sheyth::env::Event>::SIGNATURE_TOPIC;

            assert_eq!(Some([17u8; 32]), signature_topic);
        }

        #[sheyth::test]
        fn anonymous_events_emit_no_signature_topics() {
            let events = Events::new(false);
            let topic = [0x42; 32];
            events.emit_anonymous_events(topic);

            let emitted_events = sheyth::env::test::recorded_events().collect::<Vec<_>>();
            assert_eq!(2, emitted_events.len());

            let event = &emitted_events[0];
            assert_eq!(event.topics.len(), 1);
            assert_eq!(event.topics[0], topic);

            let event = &emitted_events[1];
            assert_eq!(event.topics.len(), 1);
            assert_eq!(event.topics[0], topic);

            let signature_topic =
                <InlineAnonymousEvent as sheyth::env::Event>::SIGNATURE_TOPIC;
            assert_eq!(None, signature_topic);
        }
    }

    #[cfg(all(test, feature = "e2e-tests"))]
    mod e2e_tests {
        use super::*;
        use sheyth_e2e::{
            ContractsBackend,
            H256,
        };

        type E2EResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

        #[sheyth_e2e::test]
        async fn emits_foreign_event<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let init_value = false;
            let mut constructor = EventsRef::new(init_value);
            let contract = client
                .instantiate("events", &sheyth_e2e::alice(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<Events>();

            // when
            let flip = call_builder.flip_with_foreign_event();
            let flip_res = client
                .call(&sheyth_e2e::bob(), &flip)
                .submit()
                .await
                .expect("flip failed");

            let contract_events = flip_res.contract_emitted_events()?;

            // then
            assert_eq!(1, contract_events.len());
            let contract_event = &contract_events[0];
            let flipped: event_def::ForeignFlipped =
                sheyth::scale::Decode::decode(&mut &contract_event.event.data[..])
                    .expect("encountered invalid contract event data buffer");
            assert_eq!(!init_value, flipped.value);

            let signature_topic =
                <event_def::ForeignFlipped as sheyth::env::Event>::SIGNATURE_TOPIC
                    .map(H256::from)
                    .unwrap();

            let expected_topics = vec![signature_topic];
            assert_eq!(expected_topics, contract_event.topics);

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn emits_inline_event<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let init_value = false;
            let mut constructor = EventsRef::new(init_value);
            let contract = client
                .instantiate("events", &sheyth_e2e::alice(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<Events>();

            // when
            let flip = call_builder.flip_with_inline_event();
            let flip_res = client
                .call(&sheyth_e2e::bob(), &flip)
                .submit()
                .await
                .expect("flip failed");

            let contract_events = flip_res.contract_emitted_events()?;

            // then
            assert_eq!(1, contract_events.len());
            let contract_event = &contract_events[0];
            let flipped: InlineFlipped =
                sheyth::scale::Decode::decode(&mut &contract_event.event.data[..])
                    .expect("encountered invalid contract event data buffer");
            assert_eq!(!init_value, flipped.value);

            let signature_topic = <InlineFlipped as sheyth::env::Event>::SIGNATURE_TOPIC
                .map(H256::from)
                .unwrap();

            let expected_topics = vec![signature_topic];
            assert_eq!(expected_topics, contract_event.topics);

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn emits_event_with_option_topic_none<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let init_value = false;
            let mut constructor = EventsRef::new(init_value);
            let contract = client
                .instantiate("events", &sheyth_e2e::alice(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let call_builder = contract.call_builder::<Events>();

            // when
            let call = call_builder.emit_32_byte_topic_event(None);
            let call_res = client
                .call(&sheyth_e2e::bob(), &call)
                .submit()
                .await
                .expect("emit_32_byte_topic_event failed");

            let contract_events = call_res.contract_emitted_events()?;

            // then
            assert_eq!(1, contract_events.len());
            let contract_event = &contract_events[0];
            let event: event_def::ThirtyTwoByteTopics =
                sheyth::scale::Decode::decode(&mut &contract_event.event.data[..])
                    .expect("encountered invalid contract event data buffer");
            assert!(event.maybe_hash.is_none());

            let signature_topic =
                <event_def::ThirtyTwoByteTopics as sheyth::env::Event>::SIGNATURE_TOPIC
                    .map(H256::from)
                    .unwrap();

            let expected_topics = vec![
                signature_topic,
                [0x42; 32].into(),
                [0x00; 32].into(), // None is encoded as 0x00
            ];
            assert_eq!(expected_topics, contract_event.topics);

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn emits_custom_signature_event<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let init_value = false;
            let mut constructor = EventsRef::new(init_value);
            let contract = client
                .instantiate("events", &sheyth_e2e::alice(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<Events>();

            // when
            let call = call_builder.flip_with_inline_custom_event();
            let call_res = client
                .call(&sheyth_e2e::bob(), &call)
                .submit()
                .await
                .expect("flip_with_inline_custom_event failed");

            let contract_events = call_res.contract_emitted_events()?;

            // then
            assert_eq!(1, contract_events.len());

            let signature_topic =
                <InlineCustomFlipped as sheyth::env::Event>::SIGNATURE_TOPIC;

            assert_eq!(Some([17u8; 32]), signature_topic);

            Ok(())
        }
    }
}
