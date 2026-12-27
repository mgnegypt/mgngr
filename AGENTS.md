# AGENTS.md

Rules from PLAN.md sections 1, 2 and 6. The plan is the source of truth;
this file is the short form every agent reads first.

## Sources (section 1)
- Telegram official docs only for protocol facts (core.telegram.org,
  table in PLAN section 1). Schema `.tl` files are data and may be copied
  from the official source.
- Never read or copy code from Pyrogram, Kurigram, Telethon, grammers or
  any MTProto library, and never depend on one. Sole exception: grammers
  as a dependency of mgngr-bench only, without reading its code.
- Official clients (TDLib, Telegram Desktop) only when the spec is
  ambiguous, without copying, reason recorded in docs/DECISIONS.md.
- The old mgngram repository is not touched and nothing is copied from it.
- Write TL, MTProto and IGE mode by hand. AES, SHA, PBKDF2 and randomness
  come from trusted crates. Never write crypto primitives.
- Allowed dependencies are listed in PLAN section 1. Any addition needs a
  justification line in docs/DECISIONS.md.

## Architecture (section 2)
- Crate layout and dependency direction: tl -> proto -> net -> engine ->
  mgngr; mgngr-tl-parser is used by xtask only; mgngr-bench is not
  published.
- `#![forbid(unsafe_code)]`, edition 2024, latest stable pinned in
  rust-toolchain.toml and rust-version.
- Native async fn, no async-trait; public futures are Send.
- Client is a light Clone + Send + Sync handle. Secrets are zeroized.
- mgngr-proto is sans-IO: time and randomness are injected.
- Zero-copy with Bytes/BytesMut; IGE in place. Generated types: bytes is
  Bytes, string is ByteString (lossy on invalid UTF-8), large variants
  are boxed. This is decided before Phase 1 and does not change.
- All channels are bounded. Generated code is committed via
  `cargo xtask gen`; CI verifies it is current.
- No unwrap/expect/panic outside tests. Network data is untrusted.
- Latency budget (p99, message under 4KB, release, in-memory fake
  server): invoke to socket write under 1ms; frame arrival to handler
  start under 1ms with an empty queue. Breaking the budget blocks merge.
  TCP_NODELAY; no timer delays a user request to batch; acks ride on
  outgoing messages; read task never waits for user code; heavy work off
  the reactor; files on separate connections; SQLite on its own thread;
  FloodWait::Auto pauses only the affected request; every request carries
  queued/written/received/delivered timings in tracing.

## Agent work (section 6)
- Roles: Lead splits phases into tasks and owns docs/ and inter-crate
  contracts. Builder: one task in one crate. Reviewer: not the author,
  reviews against the spec, not the PR description. Live tester runs live
  gates and records results.
- One task = one branch = one small PR (about 600 hand-written lines as a
  guide). No two builders on the same crate at once.
- Status lives in tasks/NNN.md. No status updates in README except phase
  status at phase gates by the Lead (DECISIONS D2).
- Inter-crate contract changes need a separate Lead PR.
- "Done" claims carry the command that was run and its result.
- Ambiguous spec: ask or record the decision. No guessing.
- Agents talk directly; decisions go in docs/DECISIONS.md or tasks/NNN.md
  or they did not happen. Check docs/research/ before researching.
- No code before a research file docs/research/NNN.md (section 7).
- Secrets only from GitHub secrets / environment: MG_API_ID, MG_API_HASH,
  MG_BOT_TOKEN, MG_USER_SESSION. *.session and .env are gitignored.
- Live tests are manual workflows, never on outside PRs. Test DC only for
  handshake and getConfig; login/updates/files use a test bot and a
  dedicated account on production, Saved Messages or a test chat only.
- Definition of done: fmt --check, clippy --all-targets -D warnings and
  cargo test pass; success and failure tests; rustdoc on public API;
  research file exists and the reviewer opened its links.
- No phase starts before the previous phase gate passes with evidence.
