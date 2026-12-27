//! Roundtrip and arbitrary-decode tests.
#![allow(clippy::unwrap_used)]
use mgngr_tl::types::{Bool, BoolTrueConstructor, InputPeer, InputPeerUserConstructor};
use mgngr_tl::{ByteString, Deserialize, from_bytes, to_bytes};
use proptest::prelude::*;

proptest! {
    #[test]
    fn primitive_roundtrip(value in any::<i64>(), text in ".{0,64}") {
        let bytes = to_bytes(&value);
        prop_assert_eq!(from_bytes::<i64>(&bytes).unwrap(), value);
        let text = ByteString::from(text);
        let bytes = to_bytes(&text);
        prop_assert_eq!(from_bytes::<ByteString>(&bytes).unwrap(), text);
    }

    #[test]
    fn generated_roundtrip(user_id in any::<i64>(), access_hash in any::<i64>()) {
        let peer = InputPeer::InputPeerUser(Box::new(InputPeerUserConstructor {
            user_id,
            access_hash,
        }));
        let bytes = to_bytes(&peer);
        prop_assert_eq!(from_bytes::<InputPeer>(&bytes).unwrap(), peer);
    }

    #[test]
    fn arbitrary_decode_never_panics(data in proptest::collection::vec(any::<u8>(), 0..512)) {
        let mut input: &[u8] = &data;
        let _ = Bool::deserialize(&mut input);
        let mut input: &[u8] = &data;
        let _ = InputPeer::deserialize(&mut input);
        let mut input: &[u8] = &data;
        let _ = Vec::<ByteString>::deserialize(&mut input);
        let mut input: &[u8] = &data;
        let _ = mgngr_tl::types::mtproto::MessageContainer::deserialize(&mut input);
        let mut input: &[u8] = &data;
        let _ = mgngr_tl::types::Updates::deserialize(&mut input);
    }
}

#[test]
fn bool_true_wire_id() {
    let value = Bool::BoolTrue(Box::new(BoolTrueConstructor {}));
    assert_eq!(&to_bytes(&value)[..], &[0xb5, 0x75, 0x72, 0x99]);
    assert_eq!(from_bytes::<Bool>(&to_bytes(&value)).unwrap(), value);
}

#[test]
fn msg_container_two_message_wire_vector() {
    use mgngr_tl::types::mtproto::{
        Message, MessageConstructor, MessageContainer, MsgContainerConstructor,
    };
    use mgngr_tl::{Bytes, RawObject};
    // Hand-built from schema/mtproto.tl: msg_container id, bare vector
    // count, then each bare message: msg_id, seqno, bytes, body.
    let body1: [u8; 4] = [0x15, 0xc4, 0xb5, 0x1c]; // ping-ish boxed id bytes preserved raw
    let body2: [u8; 8] = [0xdc, 0xf8, 0x1f, 0x73, 0, 0, 0, 0];
    let mut wire = Vec::new();
    wire.extend_from_slice(&0x73f1_f8dcu32.to_le_bytes());
    wire.extend_from_slice(&2i32.to_le_bytes());
    wire.extend_from_slice(&111i64.to_le_bytes());
    wire.extend_from_slice(&1i32.to_le_bytes());
    wire.extend_from_slice(&4i32.to_le_bytes());
    wire.extend_from_slice(&body1);
    wire.extend_from_slice(&222i64.to_le_bytes());
    wire.extend_from_slice(&3i32.to_le_bytes());
    wire.extend_from_slice(&8i32.to_le_bytes());
    wire.extend_from_slice(&body2);
    let decoded = from_bytes::<MessageContainer>(&wire).unwrap();
    let expected = MessageContainer::MsgContainer(Box::new(MsgContainerConstructor {
        messages: vec![
            Message::Message(Box::new(MessageConstructor {
                msg_id: 111,
                seqno: 1,
                bytes: 4,
                body: RawObject {
                    bytes: Bytes::copy_from_slice(&body1),
                },
            })),
            Message::Message(Box::new(MessageConstructor {
                msg_id: 222,
                seqno: 3,
                bytes: 8,
                body: RawObject {
                    bytes: Bytes::copy_from_slice(&body2),
                },
            })),
        ],
    }));
    assert_eq!(decoded, expected);
    assert_eq!(&to_bytes(&decoded)[..], &wire[..]);
}
