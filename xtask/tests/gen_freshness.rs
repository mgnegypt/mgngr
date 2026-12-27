//! Generated code freshness gate inside `cargo test --workspace`
#![allow(clippy::expect_used)]
//! (approved contract: gen --check enforced here plus workflow step).
#[test]
fn generated_code_is_fresh() {
    let status = std::process::Command::new(env!("CARGO"))
        .args(["run", "-q", "-p", "xtask", "--", "gen", "--check"])
        .status()
        .expect("run xtask gen --check");
    assert!(
        status.success(),
        "generated code stale: run cargo xtask gen"
    );
}
