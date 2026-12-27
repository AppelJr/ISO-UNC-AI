# SEA-DE — Sovereignty Emergency Authority, Device Edition

**Release scope:** iSH-first, local process supervisor foundation. This crate is not a device-wide iOS controller, provider shutdown service, or global kill switch.

## Build and run

Install a Rust toolchain supported by the current iSH environment, then:

```sh
cd sea-de
cargo test
cargo build --release
```

The supervisor expects `sea-de-validator` beside `sea-de`. Set `SEA_DE_VALIDATOR=/absolute/path/to/sea-de-validator` if it is elsewhere.

```sh
./target/release/sea-de supervise \
  --scar "$HOME/sea-de/scar/sea-de.jsonl" \
  --subject local-demo-worker \
  --domain personal_owner \
  --who "local operator" \
  --what "run an owner-authorized local worker" \
  --where "iSH session" \
  --why "bounded local process exercise" \
  --how "SEA-DE direct-child supervisor" \
  --authorization-ref "LOCAL-OWNER-REQUEST-REFERENCE" \
  --regulatory-profiles "" \
  -- /bin/sleep 600
```

While the supervisor is active, enter `quarantine` and press Return. The supervisor kills and reaps the direct child, then appends a quarantine event and calls `sync_all` on the SCAR file and parent directory. The independent validator checks the existing chain before a subject is allowed to start.

Verify the ledger:

```sh
./target/release/sea-de-validator verify-scar "$HOME/sea-de/scar/sea-de.jsonl"
./target/release/sea-de-validator subject-status "$HOME/sea-de/scar/sea-de.jsonl" local-demo-worker
```

## Contract and limitations

- Process control is limited to a direct child launched by this supervisor inside the current iSH environment. Descendants, unrelated iOS apps, the iPhone operating system, provider infrastructure, and remote deployments are outside scope.
- Quarantine is subject-not-judge: the subject cannot clear its own quarantine. This release has no unquarantine command. Recovery requires a separately designed and freshly authorized workflow.
- The validator is a separate executable and process. It independently checks schema, sequence, predecessor links, BLAKE3 hashes, and quarantine state before launch. The validator shares the record schema and hash-input definition with the writer; this is process separation, not an independent implementation or organizationally independent assessor.
- SCAR writes are serialized with an exclusive lock file, append-only at the application interface, and flushed with `sync_all`. This is not WORM storage, rollback protection, remote anchoring, or protection against a privileged local user who can rewrite the file and lock.
- 5W1H fields are mandatory. Authorization is recorded as `LOCAL_OPERATOR_ASSERTION_UNVERIFIED`; a supplied reference is not cryptographic identity proof or Keycloak authorization.
- Keycloak is not connected. Remote/protected authority is not implemented and must fail closed. No token, realm, or identity is fabricated.
- The four access domains are `public_catalog`, `personal_owner`, `organization`, and `protected_infrastructure`. They describe access scope, not authority rank.
- Regulatory profiles are recorded as policy constraints only. They never grant ownership, identity, or authority.
- TPM and Secure Enclave attestation are `UNSUPPORTED` in this iSH release. No hardware attestation claim is made.
- Global/federation shutdown is intentionally absent. Medical devices and certified life-safety controllers are outside the process-control boundary.
- A successful BLAKE3 chain check establishes record integrity relative to the supplied ledger, not truth of event assertions, signer identity, or immutability.

## System boundaries

| Existing component | Responsibility retained |
|---|---|
| Sovereignty-AI-Gate | Identity and authorization |
| Sovereignty One Core | Device state and continuity |
| Risk Engine | Policy and independent verification |
| SCAR | Evidence |
| Human owner | Final authority |

SEA-DE is a bounded device-side consumer. It does not replace or supersede those components.

## Evidence labels

A passing Cargo test means only that the tested software contracts passed in that CI environment. It does not prove iSH device behavior, iOS integration, Keycloak connectivity, hardware attestation, production readiness, or deployment authorization.
