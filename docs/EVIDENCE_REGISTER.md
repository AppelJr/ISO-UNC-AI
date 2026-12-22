# UNC-AI-2026 Evidence Register

**Document status:** Controlled project evidence register  
**Convention status:** Proposed text for intergovernmental negotiation; not an adopted or in-force treaty  
**Repository:** AppelJr/ISO-UNC-AI  
**Pinned audit baseline:** 0bbdc75a77babefe802b897b55003f0e976f2ffb  
**Working branch:** docs/unc-ai-2026-proposal-evidence-baseline

## Evidence rules

This register distinguishes design intent, implementation evidence, independent verification, and legal authority. A document, diagram, source-code fragment, workflow badge, or self-authored report is not by itself proof that a control is effective.

Allowed dispositions:

- **PASS** — the stated check was actually performed and its acceptance criteria were met.
- **FAIL** — the check was performed and its acceptance criteria were not met.
- **NOT_RUN** — no execution evidence exists for the check.
- **UNPROVEN** — a claim lacks sufficient independent evidence.
- **BLOCKED** — a required prerequisite prevents the check.
- **NOT_APPLICABLE** — a documented rationale establishes that the check does not apply.
- **STALE** — evidence no longer describes the current artifact or operating state.

A status applies only to the exact claim and scope stated. It must not be generalized to an entire system, certification, jurisdiction, or treaty.

## Genesis record

| Field | Value |
|---|---|
| Register artifact | This file: `docs/EVIDENCE_REGISTER.md` |
| Creation baseline | Commit `0bbdc75a77babefe802b897b55003f0e976f2ffb` |
| Creation receipt | `evidence/scar/000001.json` |
| Receipt semantics | SCAR-compatible SHA-256 hash-chain genesis record; records the register's initial content digest and Git object identifier |
| Signature status | NOT_SIGNED — no ML-DSA or Ed25519 signature is claimed by this bootstrap receipt |
| Independent verification | To be recorded only after the receipt and artifact are fetched and recomputed |
| Immutability | NOT_ESTABLISHED — Git history and hash chaining are tamper-evident under stated assumptions, not immutable storage by themselves |

The genesis receipt is deliberately stored separately. Embedding a file's own final digest inside that same file would change the file and invalidate the digest. The separate receipt records the initial register artifact without creating a self-referential hash.

## Claims and evidence

| ID | Claim | Current disposition | Evidence required to advance |
|---|---|---|---|
| LEG-001 | UNC-AI-2026 is an adopted or in-force United Nations treaty. | **UNPROVEN**; this repository contains a proposed draft only. | Official adoption record, authentic treaty text, signature/depositary record, and entry-into-force evidence. |
| LEG-002 | UN-AIOEA exists as a UN specialized agency with compulsory enforcement powers. | **UNPROVEN**; proposed institutional design only. | Constitutive instrument, valid UN institutional action or separate intergovernmental agreement, mandate, governance, budget, and operational evidence. |
| LEG-003 | The UN Secretary-General has accepted the depositary role for UNC-AI-2026. | **UNPROVEN**. | Official depositary notification or Treaty Collection record. |
| LEG-004 | The ICJ has compulsory jurisdiction over every dispute described in the draft. | **UNPROVEN**; jurisdiction depends on a valid basis of state consent. | Final jurisdiction clause and applicable consent instruments under the ICJ Statute. |
| ENG-001 | Q-RAC is an operational, quantum-resistant, immutable ledger. | **UNPROVEN** as a system-level claim. | Versioned protocol, deployed implementation, key lifecycle, PQC verification, external anchoring, truncation/replay tests, retention and recovery evidence, independent review. |
| ENG-002 | The repository SCAR verifier validates a SHA-256 record hash chain. | **SOURCE_PRESENT; RUNTIME_NOT_RUN** for this branch. The inspected verifier describes this limited behavior. | Run positive and negative tests on the exact branch commit; preserve logs and verifier version. |
| ENG-003 | SCAR records are PQC-signed and hardware-attested. | **UNPROVEN** by the inspected verifier; it explicitly does not claim PQC signatures or hardware attestation. | Configured trust anchors, ML-DSA signature verification, hardware quote verification, revocation/freshness checks, independent test evidence. |
| ENG-004 | SCAR storage is immutable. | **UNPROVEN**. Append-only application behavior is not equivalent to immutable/WORM storage. | External trust anchor, access-control proof, retention lock, privileged deletion tests, independent audit. |
| SAF-001 | Trinity Sentinel truth-probe logic reliably detects deception. | **UNPROVEN**. Token-count heuristics do not establish deception detection. | Validated construct, representative ground-truth dataset, preregistered protocol, calibration, false-positive/negative analysis, independent replication. |
| SAF-002 | Trinity/YUVA-9V satisfies a functional-safety integrity level or certified shutdown behavior. | **UNPROVEN**. | Complete safety lifecycle file, hazard analysis, schematics, requirements traceability, failure-rate derivations, fault injection, environmental testing, independent certification. |
| GOV-001 | The certification scoring matrix establishes certification. | **UNPROVEN**. It is a proposed scoring design, not an accredited certification scheme. | Competent accreditation framework, auditor qualification, mandatory non-compensatory gates, validated sampling, appeals and surveillance process. |
| GOV-002 | NIST/ISO/IEEE mappings prove compliance with those frameworks. | **UNPROVEN**. Mapping is not implementation evidence or certification. | Exact control revisions, implementation evidence, assessor procedures, effectiveness testing, residual-risk acceptance. |
| PRIV-001 | Seven-year input/output retention is compatible with privacy-by-default in every case. | **UNPROVEN** and potentially overbroad. | Purpose-specific legal basis, necessity analysis, minimization, retention schedule, access controls, deletion/hold rules, data-subject safeguards. |
| CRY-001 | The draft's original algorithm list is a correct PQC profile. | **FAIL** as written; it mixes hash, KDF, AEAD, and signature functions and uses non-standardized legacy names. | Corrected profile using standardized algorithm names and explicit cryptographic roles, parameter sets, migration and interoperability tests. |

## Verification ledger

Each new verification entry must identify:

- exact repository, branch, commit, path, and artifact digest;
- verifier name, version, source revision, command, environment, and timestamp;
- test inputs, expected outcome, actual outcome, and retained output;
- independent verifier identity and authorization basis;
- limitations, exclusions, and unresolved findings.

Do not convert **SOURCE_PRESENT**, **HASHED**, or **SELF_TEST_PASS** into **PRODUCTION_READY**, **CERTIFIED**, **PQC_VERIFIED**, or **IMMUTABLE**.

## Change control

This register is append-oriented. Corrections must preserve prior entries and identify the superseded record. A later commit does not retroactively change the provenance of an earlier artifact. The SCAR receipt is a separate evidence artifact; its hash-chain status, signature status, and storage immutability must always be reported independently.
