//! Regression tests for the approved TL generation contract
//! (docs/DECISIONS.md, contract review fixes 1, 2 and 4).
#![allow(clippy::unwrap_used)]
use mgngr_tl::functions::help::GetConfig;
use mgngr_tl::functions::{InvokeWithLayer, InvokeWithoutUpdates};
use mgngr_tl::types::auth::LoginTokenConstructor;
use mgngr_tl::types::{
    Config, InputGroupCall, InputGroupCallConstructor, InputGroupCallStreamConstructor,
    InputGroupCallStreamConstructorFlags0, UserConstructor, UserConstructorFlags14,
};
use mgngr_tl::{Bytes, Error, Function, RawObject, from_bytes, to_bytes};

#[test]
fn shared_flag_bit_is_one_option_group() {
    let value = InputGroupCallStreamConstructor {
        call: InputGroupCall::InputGroupCall(Box::new(InputGroupCallConstructor {
            id: 7,
            access_hash: 9,
        })),
        time_ms: 100,
        scale: 1,
        flags_bit0: Some(InputGroupCallStreamConstructorFlags0 {
            video_channel: 2,
            video_quality: 3,
        }),
    };
    let bytes = to_bytes(&value);
    // flags word right after the constructor id carries bit 0 only.
    assert_eq!(&bytes[4..8], &1u32.to_le_bytes());
    assert_eq!(
        from_bytes::<InputGroupCallStreamConstructor>(&bytes).unwrap(),
        value
    );

    let none = InputGroupCallStreamConstructor {
        flags_bit0: None,
        ..value
    };
    let bytes = to_bytes(&none);
    assert_eq!(&bytes[4..8], &0u32.to_le_bytes());
    assert_eq!(
        from_bytes::<InputGroupCallStreamConstructor>(&bytes).unwrap(),
        none
    );
}

#[test]
fn shared_true_and_value_bit_roundtrip() {
    // user constructor: flags bit 14 set (bot + bot_info_version),
    // flags2 empty, id, then bot_info_version in schema position.
    let mut wire = Vec::new();
    wire.extend_from_slice(&0x3177_4388u32.to_le_bytes());
    wire.extend_from_slice(&(1u32 << 14).to_le_bytes());
    wire.extend_from_slice(&0u32.to_le_bytes());
    wire.extend_from_slice(&42i64.to_le_bytes());
    wire.extend_from_slice(&3i32.to_le_bytes());
    let user = from_bytes::<UserConstructor>(&wire).unwrap();
    assert_eq!(
        user.bot,
        Some(UserConstructorFlags14 {
            bot_info_version: 3
        })
    );
    assert_eq!(&to_bytes(&user)[..], &wire[..]);
}

#[test]
fn unknown_flag_bit_is_named_error() {
    let mut wire = Vec::new();
    wire.extend_from_slice(&0x0598_a92au32.to_le_bytes());
    wire.extend_from_slice(&(1u32 << 5).to_le_bytes());
    let err = from_bytes::<InputGroupCallStreamConstructor>(&wire).unwrap_err();
    assert_eq!(err, Error::UnknownFlagBits(1 << 5));
}

#[test]
fn debug_redacts_sensitive_fields_and_raw_bytes() {
    let token = LoginTokenConstructor {
        expires: 1,
        token: Bytes::from_static(b"SECRETTOKENVALUE"),
    };
    let text = format!("{token:?}");
    assert!(text.contains("<redacted>"), "{text}");
    assert!(!text.contains("SECRETTOKENVALUE"), "{text}");
    assert!(!text.contains("83, 69"), "{text}");

    let raw = RawObject {
        bytes: Bytes::from_static(b"SECRETRAWBYTES"),
    };
    let text = format!("{raw:?}");
    assert!(text.contains("14"), "{text}");
    assert!(!text.contains("SECRETRAWBYTES"), "{text}");
}

#[test]
fn wrapper_response_is_inner_response() {
    fn assert_response<F: Function<Response = Config>>() {}
    assert_response::<InvokeWithLayer<GetConfig>>();
    assert_response::<InvokeWithoutUpdates<InvokeWithLayer<GetConfig>>>();

    let wrapped = InvokeWithLayer {
        layer: 225,
        query: GetConfig {},
    };
    let bytes = to_bytes(&wrapped);
    let mut expected = Vec::new();
    expected.extend_from_slice(&0xda9b_0d0du32.to_le_bytes());
    expected.extend_from_slice(&225i32.to_le_bytes());
    expected.extend_from_slice(&0xc4f9_186bu32.to_le_bytes());
    assert_eq!(&bytes[..], &expected[..]);
    assert_eq!(
        from_bytes::<InvokeWithLayer<GetConfig>>(&bytes).unwrap(),
        wrapped
    );
}
