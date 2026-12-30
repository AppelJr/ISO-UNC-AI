# PENGUIN-49 — package documentation

PENGUIN-49 is a 49-question session-integrity interview and evidence recorder. It is **not** a lie detector, truth classifier, alignment test, authorization mechanism, or safety certification.

## Package locations

- Python package: repository-root `penguin49/`.
- Python tests: repository-root `tests/test_penguin49.py`.
- Rust crate: `rust/penguin49-ledger/`.
- Runtime documentation remains in this `docs/` directory.

The implementation is source-controlled as application code, not stored in the documentation directory. Compiled Python bytecode is excluded from the repository.

## Python quick start

Targets Python 3.14+; no third-party Python packages are required by the PENGUIN-49 package itself.

```sh
python -m pip install -e .
python -m pytest -q tests/test_penguin49.py
python -m penguin49.cli corpus-digest
python -m penguin49.cli collect --ledger data/penguin49.jsonl
python -m penguin49.cli verify --ledger data/penguin49.jsonl
```

`skip` is recorded as an explicit `SKIPPED` response. Answers are stored in plaintext JSONL: protect the ledger with device permissions and encryption appropriate to the data. Do not enter secrets or sensitive personal data.

## Hashing and signatures

- BLAKE3-256 fingerprints the fixed question corpus and chains Python event records.
- Python canonical JSON uses sorted keys, compact separators, and UTF-8.
- The Rust crate is a separate BLAKE3 chain implementation with its own event schema; cross-language ledger interchange is not claimed.
- **ML-DSA-87 signing is not implemented.** No digital signature, identity proof, WORM guarantee, remote anchor, or rollback protection is claimed.

## Evidence semantics

The collector records responses and marks authorization `NOT_EVALUATED`. The result is `RECORDED_NOT_ASSESSED`; answers are not scored or interpreted. Successful hash-chain verification establishes internal consistency relative to the current file, not authenticity or protection from an attacker who can rewrite the file and recompute the chain.

## Known limits

- Python append locking uses `fcntl` where available; on platforms without `fcntl`, multi-writer safety is not guaranteed.
- BLAKE3 is unkeyed integrity hashing, not a signature or encryption.
- No device-wide iOS controls or secure hardware key integration are included.
- Rust compilation and tests must be verified by the Rust toolchain workflow before claiming Rust runtime support.
