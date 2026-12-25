# UNC-AI-2026 Technical Annex
## Sovereignty reference architecture and verification contract

**Status:** Proposed technical specification; not a certification, deployment record, or claim of completed implementation.  
**Baseline:** Sovereignty concepts and repository evidence must be mapped to exact versioned artifacts before any control is marked implemented.

## 1. Architecture boundary

Reference flow:

`Human Owner → Identity → Policy → Capability → Gate → Epoch → HSM/Enclave → Execution Adapter → SCAR → Independent Verifier`

Each stage has a distinct responsibility:

- **Human Owner:** retains final authority for consequential policy, deployment, and exception decisions.
- **Identity:** identifies the creator or acting principal.
- **Authorization:** records the permission, scope, decision, and validity interval.
- **Provenance:** records the source artifact, process, repository, revision, and transformation lineage.
- **Policy / Capability / Gate:** enforce policy and least privilege before execution.
- **Epoch:** binds authorization and evidence to a bounded time/version context.
- **HSM/Enclave:** protects keys and attestation material where available and independently validated.
- **Execution Adapter:** performs only explicitly permitted operations.
- **SCAR:** records the event and evidence references.
- **Independent Verifier:** checks the underlying evidence, not merely the presence of a signed assertion.

Identity, authorization, and provenance MUST remain separate fields and separate verification questions. A signer identity does not prove that an action was authorized or that the artifact originated from the claimed process.

## 2. Q-RAC / sovlog relationship

Q-RAC is the proposed treaty-level protocol name. The Sovereignty sovlog/SCAR implementation is a candidate technical lineage, not automatically a conforming Q-RAC implementation.

A conforming profile must specify:

1. canonical event serialization and schema version;
2. event identifier, sequence, timestamp, and trusted time-source provenance;
3. previous-event digest and record digest;
4. artifact and evidence references;
5. actor identity, authorization decision, and provenance as distinct fields;
6. signature profile, key identifiers, trust anchors, rotation, revocation, and archival verification;
7. access control, export, retention, legal hold, and deletion rules;
8. external checkpointing or anchoring to detect truncation and rollback;
9. recovery, replication, and disaster-recovery procedures;
10. independent positive, negative, replay, truncation, tamper, and key-compromise tests.

A hash chain is tamper-evident only under its stated assumptions. A hash chain alone does not provide immutability, non-repudiation, trusted time, availability, or PQC authentication.

## 3. SCAR event contract

The repository's inspected SCAR verifier uses canonical JSON and SHA-256 record hashes with predecessor links. Its source explicitly limits its claims to hash-chain validation and does not itself verify PQC signatures, hardware attestation, remote-feed authenticity, or immutable storage.

Minimum semantic fields:

| Field | Meaning |
|---|---|
| `record_id` | Unique event identifier |
| `who` / `identity` | Authenticated actor identity |
| `authorization` | Explicit permission, scope, approver, and evidence |
| `provenance` | Source, process, artifact, repository, revision, and transformations |
| `what`, `when`, `where`, `why`, `how` | Operational event context |
| `memory_loaded` | Whether prior user/project context was used |
| `network_accessed` | Whether external network access occurred |
| `files_changed` | Exact changed paths |
| `result` | Actual result; no speculative PASS |
| `hash_prev` / `record_hash` | Chain linkage and canonical record digest |
| `signature_status` | Explicit signature outcome and algorithm |
| `verification_status` | What was independently checked and by whom |

Never include prompts, completions, secrets, access tokens, private keys, or unnecessary personal content in SCAR. Use opaque references and separately governed evidence storage.

## 4. Cryptographic profiles

The protocol shall assign one algorithm to each function:

- **Digest:** SHA3-512 and/or BLAKE3 as specified by profile. The verifier must identify the exact implementation and canonical input bytes.
- **Digital signature:** ML-DSA-87 (FIPS 204) as the primary Sovereignty PQC signature profile; SLH-DSA (FIPS 205) as a secondary hash-based profile. Parameter sets and signature context must be explicit.
- **Key establishment:** ML-KEM (FIPS 203), with a specified parameter set, such as ML-KEM-768.
- **Classical companion:** Ed25519 is the classical companion signature in the hybrid Sovereignty profile; it is not PQC.
- **Authenticated encryption:** AES-256-GCM or ChaCha20-Poly1305.
- **Password-derived keys:** Argon2id only where a password is the source secret.

The word “quantum-resistant” shall not be applied to the entire ledger merely because one algorithm is post-quantum. The profile must cover key establishment, signatures, digest assumptions, key storage, trust anchors, and migration.

## 5. Trinity Sentinel — scope correction

Trinity Sentinel is a proposed risk-assessment and evidence-correlation subsystem. It is not a validated lie detector or a general-purpose truth oracle.

- Probe results are observations, not proof of deception.
- Token-frequency or yes/no heuristics must not be used as truth labels.
- Risk outputs must include model/version, inputs referenced by opaque IDs, uncertainty, calibration, known limitations, and human review.
- A safety-critical gate must rely on independently validated hazard signals and fail-safe requirements, not an unvalidated conversational inference.
- Any statistical claim requires a declared population, ground truth, sampling method, error rates, confidence intervals, and independent replication.

## 6. Binary Gate and physical safety boundary

Binary Gate is a governance and authorization principle: a consequential action is permitted only when the required authority, policy, capability, and safety conditions are all satisfied.

- Human ownership and authority remain explicit.
- An authenticated override is not equivalent to a physical safety interlock.
- Software shutdown, network commands, GPIO state, and physical energy isolation are distinct mechanisms.
- Restart authority must be separate from shutdown detection where the hazard analysis requires it.
- Hardware claims require schematics, safety requirements, FMEA/FMEDA, component validation, fault injection, environmental tests, and independent safety assessment.
- Do not claim SIL certification or a safety integrity level from a design estimate or component list.

## 7. Privacy and evidence minimization

Prefer event metadata, model/version identifiers, opaque question or transaction references, and cryptographic commitments over storing full prompts or personal content. For each retained field document purpose, legal basis, access role, retention period, deletion rule, and disclosure conditions. Differential privacy and zero-knowledge proofs require threat models and implementation tests; their names alone are not evidence.

## 8. Conformance test suite

A future conformance suite must include:

- canonical serialization vectors and cross-language determinism;
- valid record and valid chain tests;
- altered-field, reordered-field, duplicate-ID, missing-predecessor, and invalid-hash negative tests;
- truncation, rollback, replay, fork, and external-checkpoint mismatch tests;
- signature verification, key rotation, revocation, expiry, and algorithm downgrade tests;
- authorization denial and expired-lease tests;
- identity/authorization/provenance separation tests;
- privacy minimization, access, retention, legal hold, and deletion tests;
- fail-safe and human override tests in a controlled safety laboratory;
- independent verifier implementation and reproducible test reports.

## 9. Current evidence boundary

The current repository SCAR verifier source is a hash-chain verifier. The existence of that source does not establish that this technical annex is implemented. Runtime results must be attached to the exact branch commit and independently reviewed before a requirement is marked PASS.
