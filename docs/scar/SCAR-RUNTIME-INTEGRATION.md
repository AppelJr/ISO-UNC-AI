# SCAR runtime integration status

**Status: PARTIALLY IMPLEMENTED · DEVICE RUNTIME NOT CONNECTED · DURABILITY NOT PROVEN**

## Existing repository behavior
- Canonical JSON record hashes and predecessor links use SHA-256.
- The evidence validator verifies Ed25519 signatures when an out-of-band trust store is supplied.
- GitHub Actions emits a run-scoped artifact. That artifact is not the canonical ledger.

## Explicit non-claims
The repository does not establish BLAKE3 compatibility, ML-DSA/SLH-DSA/Falcon verification, owner-controlled durable append, fsync/crash consistency, concurrent-writer exclusion, rollback resistance, remote anchoring, immutable storage, device runtime integration, or per-I/O-turn ULPA accounting.

## Required runtime contract
1. Device/runtime-originated events are the source of session and I/O-turn records.
2. Each record contains 5W1H, authorization, memory/network/file-change indicators, result, session ID, and turn ID where applicable.
3. A real BLAKE3 implementation is mandatory; absence is a hard failure, never a SHA-256 fallback.
4. Appends are serialized, checked against prior state, written to an owner-controlled append-only store, and flushed before success is reported.
5. Hashing and signing are separate. Neither proves the truth of event assertions.
6. An independent verifier checks chain, signer trust, sequence, algorithm identifiers, and storage/anchor evidence.
7. ULPA accounting correlates to every I/O turn and session; monetary values use fixed-point USD. Missing cost evidence remains unresolved.

## Release gate
Do not mark runtime integration PASS until a device-originated event is appended, flushed, independently verified, tamper-tested, and correlated to its ULPA row. Until then report NOT_RUN / UNPROVEN.
