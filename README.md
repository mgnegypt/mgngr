<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg">
    <img alt="mgngr - a Rust MTProto library, phase 0" src="assets/banner-light.svg" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/mgnegypt/mgngr/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/mgnegypt/mgngr/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-blue"></a>
  <img alt="MSRV: Rust 1.101.0" src="https://img.shields.io/badge/MSRV-1.101.0-orange">
</p>

<p align="center"><a href="README.ar.md">العربية</a></p>

**mgngr** is an unofficial Rust library for Telegram, written directly on
MTProto and TL from the official protocol documentation, for both bots and
userbots. It is not affiliated with Telegram.

> **Honest status: phase 0.** This repository currently contains only the
> workspace skeleton (seven empty crates plus `xtask`) and
> documentation. CI runs on every pull request and on pushes to
> `main` (fmt, clippy with `-D warnings`, tests, cargo-deny). There is
> no working client yet, nothing is published on
> crates.io, and no performance numbers exist. Everything below that is
> not built yet is marked **planned**.

## Target API (planned, does not compile yet)

The example below is the intended shape of the public API from
[`docs/PLAN.md`](docs/PLAN.md). It is **planned**: it does not compile
against anything in this repository today.

```rust
// Planned target API - not implemented, does not compile yet.
let bot: Client<Bot> = Client::builder(api_id, api_hash)
    .session(SqliteSession::open("bot.session")?)
    .flood_wait(FloodWait::Auto { max: Duration::from_secs(60) })
    .parallel_transfers(8)
    .bot(&token)
    .await?;

// Raw API: any schema function, callable from day one (planned).
let config = bot.invoke(&tl::functions::help::GetConfig {}).await?;

// Helper API (planned).
bot.send_message(chat, "hello").await?;
```

## Features (all planned)

- **planned** - The full raw API: every function in the TL schema
  callable through `invoke`, with typed generated constructors and
  functions.
- **planned** - A smart engine on top of the raw layer: DC migration,
  FloodWait handling, peer cache, updates with gap recovery, and file
  transfers. The engine helps; it does not block anything beyond
  Telegram's own limits.
- **planned** - Bots and userbots with equal weight: `Client<Bot>` and
  `Client<User>` share the raw layer; only helpers are split.
- **planned** - Hand-written TL and MTProto (including IGE mode) from
  the official documentation; cryptographic primitives only from
  trusted crates. No MTProto library is read, copied, or depended on.
- **planned** - A sans-IO protocol core (`mgngr-proto`) with time and
  randomness injected, so protocol logic is deterministically testable
  and fuzzable.
- **planned** - Measured latency: the library's own overhead gets a
  budget and benchmarks before any speed claim is made. No numbers
  exist yet.

Out of scope for v1: secret chats, calls, PFS, the Bot HTTP API, and
matching any other library's API.

## Architecture

```text
crates/
  mgngr-tl-parser   schema parsing
  mgngr-tl          generated types + serialize/deserialize
  mgngr-proto       MTProto logic, no I/O, no tokio
  mgngr-net         transports, proxy, reconnect
  mgngr-engine      DCs, invoke, sessions, peers, updates, files
  mgngr             public API
  mgngr-bench       measurement and comparison (not published)
xtask/              code generation
```

Dependencies point one way only, bottom to top:
`tl -> proto -> net -> engine -> mgngr`, and `tl-parser` is used by
`xtask` alone. The workspace forbids `unsafe` code, uses edition 2024,
and pins Rust 1.101.0 as both toolchain and MSRV.

## Phases

Fixed scope table from [`docs/PLAN.md`](docs/PLAN.md). Live task status
lives in `tasks/`, not here. No phase starts before the previous
phase's gate passes with evidence.

| Phase | Scope |
|---|---|
| 0 | Foundation: repository, workspace skeleton, CI, README |
| 1 | TL: schema parser, code generation, roundtrip and fuzz gates |
| 2 | Proto: auth key creation, MTProto 2.0 encryption, service messages |
| 3 | Net: transports, reconnect, proxies, live test-DC gate |
| 4 | Engine: parallel invoke, migration, FloodWait, sessions, peers |
| 5 | Login: bot and user sign-in, 2FA, QR login |
| 6 | Updates: pts/qts/seq tracking, gap recovery, handlers |
| 7 | Files: parallel upload/download, CDN, resume |
| 8 | Helpers: messages, media, callbacks, entities, members, history |
| 9 | Hardening and release: security review, soak test, docs, 0.1.0 |

Current state: phase 0, skeleton only, as stated at the top.

## Running

Requires the pinned Rust 1.101.0 toolchain (`rust-toolchain.toml`
selects it automatically with rustup).

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check   # needs cargo-deny 0.22.3
```

There is nothing to run as a client yet; the commands above verify the
empty workspace locally, mirroring the commands CI runs on every
pull request and push to main.

## License

Apache-2.0, see [`LICENSE`](LICENSE).
