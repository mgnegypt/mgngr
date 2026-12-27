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
    }
}

#[test]
fn bool_true_wire_id() {
    let value = Bool::BoolTrue(Box::new(BoolTrueConstructor {}));
    assert_eq!(&to_bytes(&value)[..], &[0xb5, 0x75, 0x72, 0x99]);
    assert_eq!(from_bytes::<Bool>(&to_bytes(&value)).unwrap(), value);
}
