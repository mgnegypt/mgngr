//! Temporary harness for task 018's independent part.
//!
//! `src/pq_rsa.rs` is not declared in `lib.rs` yet: task 023
//! (PR #9) is editing `lib.rs` and the crate manifest in
//! parallel, and the agreed order is PR #9 first. Including the
//! module here makes CI compile and run its unit tests now;
//! when this branch syncs onto the merged PR #9, `lib.rs`
//! gains `pub mod pq_rsa;` and this harness is deleted.

#[allow(unused_imports)] // re-exports resolve `crate::` paths in the module
use mgngr_proto::{
    DcTarget, MAX_FINGERPRINTS, PQ_FACTOR_BUDGET, PQ_FACTOR_RESTARTS, ProtoError, RsaPublicKey,
    validate_server_keys,
};

#[path = "../src/pq_rsa.rs"]
mod pq_rsa;
