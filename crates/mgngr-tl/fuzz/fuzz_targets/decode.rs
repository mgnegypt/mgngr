#![no_main]
use libfuzzer_sys::fuzz_target;
use mgngr_tl::types::{Bool, InputPeer, Message, Updates};
use mgngr_tl::Deserialize;

fuzz_target!(|data: &[u8]| {
    let mut input = data;
    let _ = Bool::deserialize(&mut input);
    let mut input = data;
    let _ = InputPeer::deserialize(&mut input);
    let mut input = data;
    let _ = Message::deserialize(&mut input);
    let mut input = data;
    let _ = Updates::deserialize(&mut input);
});
