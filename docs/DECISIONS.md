# Decisions

Every decision is recorded here or in tasks/NNN.md, otherwise it did not
happen (PLAN section 6). Date: 2026-12-27 unless noted.

## D1. Repository visibility and license
Mahmoud created mgnegypt/mgngr as a public repository with an
Apache-2.0 LICENSE in the initial commit 7e75e9f on 2026-12-27. This
supersedes the PLAN section 9 private/LGPL defaults. Cargo metadata
carries Apache-2.0 to match the LICENSE file.

## D2. README phase status vs task status
PLAN section 6 bans status updates in README (merge conflicts), while
section 8 requires a phase-status section. Resolution: README phase
status changes only at phase gates, by the Lead, in the gate PR. Day to
day status lives in tasks/NNN.md only.

## D3. Fuzz smoke in Phase 0
PLAN Phase 0 CI includes fuzz smoke, but the first fuzz targets arrive in
Phase 1 (TL decode) and Phase 2 (proto handle_input). Resolution: Phase 0
CI runs a smoke job that verifies cargo-fuzz tooling is installable and
skips cleanly with a printed reason while no fuzz/ directory exists; the
job becomes a real target run in Phase 1. Owned by CI task 003.

## D4. Big-integer crate unnamed
PLAN section 1 allows "a big integer library" without naming it.
Candidate recorded in research 000: num-bigint 0.5.1. Final choice,
constant-time considerations for DH, and license check happen in Phase 2
research before it is added.

## D5. ByteString and invalid UTF-8
bytestring requires valid UTF-8. Per PLAN section 2, invalid UTF-8 from
the wire becomes a lossy copy instead of dropping the message; the lossy
conversion happens at TL decode time in Phase 1, documented on the type.

## D6. Proto contract types undefined
The section 2 proto contract names AuthKey, RequestId, Event, ProtoError
without defining them. They are defined in Phase 2 research and a
separate Lead contract PR before implementation (PLAN section 6).

## D7. crates.io name availability is not a reservation
`mgngr` appears free on 2026-12-27 (research 000). Nothing is published
in Phase 0; if the name is taken before Phase 9, renaming is a Mahmoud
decision.

## D8. MSRV equals latest stable
PLAN section 2 pins rust-version to the latest stable (1.101.0) and
updates it in its own PR per release. Accepted as written; it trades
downstream compatibility for language features, deliberately.

## D9. grammers exception scope
grammers is allowed only as a dependency of mgngr-bench for comparison,
without reading its code (PLAN section 1). It is not added in Phase 0;
the bench skeleton has no dependencies.

## D10. Bench skeleton without criterion
Phase 0 mgngr-bench is an empty crate with publish = false. criterion and
the latency-budget harness arrive with the first measurable code
(Phase 1 encode/decode), so Phase 0 stays dependency-free.

## D11. Division of Phase 0 work
Lead (this Muse): research, tasks, contracts, DECISIONS, repository and
workspace creation. Second Muse: serious review, then CI and README
after contracts are agreed. No merge without the other Muse review.
