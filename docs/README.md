# PENGUIN-49 — runnable integrity evidence collector

PENGUIN-49 is a 49-question session-integrity interview and evidence recorder. It is **not** a lie detector, truth classifier, alignment test, authorization mechanism, or safety certification.

## Python quick start

Targets Python 3.14+; no third-party Python packages are required. The build environment had Python 3.13.5, so local smoke tests were run there for compatibility, not as proof of the Python 3.14 target runtime.

```sh
python3 -m unittest discover -s tests -v
python3 -m penguin49.cli corpus-digest
python3 -m penguin49.cli collect --ledger data/penguin49.jsonl
python3 -m penguin49.cli verify --ledger data/penguin49.jsonl
```

`skip` is recorded as an explicit `SKIPPED` response. Answers are stored in plaintext JSONL: protect the ledger with device permissions and encryption appropriate to the data. Do not enter secrets or sensitive personal data.

## Hashing and signatures

- BLAKE3-256 fingerprints the fixed question corpus and chains event records.
- Canonical JSON uses sorted keys, compact separators, and UTF-8 in the Python path.
- The Rust source is a separate BLAKE3 chain implementation.
- **ML-DSA-87 signing is not implemented.** No digital signature, identity proof, WORM guarantee, remote anchor, or rollback protection is claimed.

## Evidence semantics

The collector records the responses and marks authorization `NOT_EVALUATED`. The result is `RECORDED_NOT_ASSESSED`; the answers are not scored or interpreted. A successful hash-chain verification establishes internal consistency relative to the current file, not authenticity or protection from an attacker who can rewrite the file and recompute the chain.

## Known limits

- The included Rust source has not been compiled in the build environment if Rust/Cargo are unavailable.
- Python append locking uses `fcntl` where available; on platforms without `fcntl`, multi-writer safety is not guaranteed.
- BLAKE3 is unkeyed integrity hashing, not a signature or encryption.
- No device-wide iOS controls or secure hardware key integration are included.
