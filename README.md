[![ISO-UNC-AI/Validate.yml](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/validate.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/validate.yml)
 [![Node.js CI](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/node.js.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/node.js.yml) [![Repository Watchdog](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/repository-watchdog.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/repository-watchdog.yml) [![SCAR — Sovereign Compliance Audit Record](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/SCAR.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/SCAR.yml) [![Pylint](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/pylint.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/pylint.yml) [![Python package](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/python-package.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/python-package.yml) 
# AI System Validator

ISO/UNC-AI governance and evidence-validation research project.

> **Status notice:** UNC-AI-2026 is a proposed convention draft maintained in this repository. It is not an adopted United Nations treaty, is not in force, and has no verified UN sponsor, UN-AIOEA institution, depositary acceptance, certification authority, or treaty enforcement mechanism. The project name and standards mappings do not imply UN endorsement or legal certification.

## What this repository contains

A developing validation suite and a proposed governance framework covering AI system inventory, risk classification, evidence handling, cryptographic integrity, incident response, and human oversight.

The validator's source, workflows, documentation, and evidence must be assessed independently. A workflow badge or source file is not proof that a control is effective or that an external certification has been granted.

## Project status

- **UNC-AI-2026:** Proposed negotiating draft; see [Consolidated Draft](docs/UNC-AI-2026_Consolidated_Treaty.md).
- **Legal authority:** Existing UN and international-law procedures are distinguished from proposed institutions in [Legal Basis](docs/LEGAL_BASIS.md).
- **Technical design:** See [Technical Annex](docs/TECHNICAL_ANNEX.md).
- **Implementation:** See [Implementation Roadmap](docs/IMPLEMENTATION_ROADMAP.md).
- **State engagement:** See [State Adoption Roadmap](docs/STATE_ADOPTION_ROADMAP.md).
- **Evidence:** See [Evidence Register](docs/EVIDENCE_REGISTER.md) and the SCAR genesis receipt in [evidence/scar/000001.json](evidence/scar/000001.json).

## Validator components

- `sys-validator.py` — Python validation engine.
- `validator.js` — JavaScript validation checks.
- `validator_logic.yaml` — validation module configuration.
- `tools/offline_tool_dispatcher.py` — bounded offline tool-dispatch component.
- `.github/workflows/` — automated repository checks.

## Evidence and assurance boundary

The inspected SCAR verifier predates the accepted BLAKE3 application-chain policy and is not conformant with the current Sovereignty hash boundary. Do not use that legacy verifier for new application-ledger writes or claim BLAKE3 runtime conformance until the implementation has been migrated and independently tested. New application SCAR chains must use the versioned BLAKE3 profile. The verifier also does not itself establish ML-DSA/PQC signature validity, hardware attestation, remote-feed authenticity, or immutable storage. Those require separately configured trust anchors, verifier backends, and independent evidence.

No ISO, IEC, NIST, IEEE, CSA STAR, FedRAMP, DoD, UN, or other certification is claimed by this README. Compliance status must be supported by the relevant authority's assessment and primary evidence.

## Governance principles

- Human authority and authorization are explicit.
- Identity, authorization, and provenance remain separate.
- High-risk decisions require reviewable evidence and meaningful human oversight.
- Privacy and data minimization apply to logs and audit exports.
- PASS is reserved for checks actually executed and verified.
- No repository merge, release, or deployment follows from documentation acceptance alone.

## Contributing

————————

🔁 System Validator Flow (Mermaid)


flowchart TD
    A[AI_System Validator<br>Threat_Feed + TPM Evaluation] --> B(Request Compliance Check)
    B --> C[Core Tests]

    C --> D1[Extended Tests (if applicable)]
    C --> D2[Hardware Attestation<br>Request Signature<br>Update Verify]

    D2 --> E[Signature Verified]
    E --> F[AI_System Validator Loop<br>Rechecks Threat Feeds + TPM]
    F --> A


————————

⚙️ Module Components

Component
Purpose
Threat_Feed
Real-time updated list of known threats and compromised hardware/firmware
TPM_Evaluator
Trusted Platform Module integrity checks
Core Tests
Standardized compliance and security tests across compute environments
Extended Tests
Extra checks enabled based on system type, risk profile, or role
Hardware Attestation
Encrypted request/response proof of hardware trustworthiness
Signature Update Vest
Ensures that validators are updated and verified cryptographically

————————

🔐 Legal & Compliance

This framework is intended for:
	•	Public AI infrastructure
	•	Governmental and enterprise oversight
	•	Open-source compliance initiatives
	•	Security-first development

✅ All tests are read-only, cryptographically signed, and verifiable.
❌ No user data is stored or transmitted without explicit authorization.

————————

📝 License
       AppelJr
sovereignty license 2.2.2
Licensor: The individual or legal entity that owns or is authorized to license the specific Covered Materials identified in the applicable repository ownership manifest.
2.2 Licensee: A person or organization exercising rights granted under this license.
2.3 Covered Materials: Source code, object code, documentation, schemas, designs, original models, original datasets, original workflows, and other materials expressly identified as licensed by the Licensor.
2.4 Repository: A source-control repository or other identified distribution location containing Covered Materials and potentially containing Third-Party Materials.
2.5 Third-Party Materials: Materials owned, controlled, or licensed by another person or organization, including upstream dependencies, external libraries, datasets, models, standards, and imported code.
2.6 Internal Use: Use by the Licensee and its authorized personnel within the Licensee’s own organization, without providing the Covered Materials or a commercial service based on them to an unrelated third party.
2.7 Noncommercial Use: Personal, educational, research, testing, evaluation, and other use that is not undertaken primarily for commercial advantage or monetary compensation.
2.8 Commercial Exploitation: Using Covered Materials in a business or revenue-generating activity, including commercial deployment, operation, integration, hosting, distribution, sale, resale, licensing, sublicensing, bundling, or provision of paid services.
2.9 Distribution Event: A documented event in which Covered Materials, or a material portion of them, are delivered, released, transferred, or made available outside the Licensee’s authorized internal environment.
2.10 Commercial Transaction: A sale, license, subscription, paid deployment, paid service, commercial distribution, or other transaction generating consideration attributable to Covered Materials.
2.11 Gross Attributable Revenue: Revenue actually received or receivable from a Commercial Transaction that is reasonably attributable to Covered Materials, calculated under the applicable Commercial Royalty Schedule.
2.12 Contribution: An identifiable original addition, modification, design, implementation, document, or other work for which authorship and provenance can be established.
2.13 SCAR: Sovereignty Contribution and Audit Record, the provenance and audit evidence mechanism used to record relevant changes, decisions, authorization, distribution, and commercial activity.
2.14 License Version: The exact published revision of this license, identified by its version number and cryptographic document digest.
————————

💬 Contact

	•	📧 nyallday1982@yahoo.com
	•	🌐 Repo: github.com/AppelJr/ISO-UNC-AI

————————

🔄 Contribution

This system is modular. Please submit PRs for:
	•	🔍 Updated test vectors
	•	🛡️ New compliance logic
	•	☣️ Verified threat feeds
	•	🔐 Secure signature patches

————————

🚧 Work In Progress

This is a living document and protocol.
Contributions, audits, and corrections are not only welcome — they’re required.

————————


## Device SCAR Evidence Update — 2026-12-15

A December 2026 iSH recovery session recorded a device-side Ed25519 evidence chain. The captured terminal evidence includes successful OpenSSH verification of the `scar-event.json` signature for signer `Derek` under namespace `scar`, plus a tamper test that rejected a modified event. The event and attribution receipt signatures were reported verified in the recovery session. The owner reports that final-seal signature verification was also executed earlier in shell history; the supplied final-seal excerpt captures the SHA3-512 digests and final status output, but not the verifier's `Good "scar" signature` line itself.

The following SHA3-512 values are preserved exactly as historical digests of the named final-seal artifacts. They are artifact digests—not SCAR/application-chain hashes, not SHA-256 workflow-file digests, and not replacements for the BLAKE3 application-chain profile. Do not rewrite or relabel them during BLAKE3 chain migration.

Final-seal manifest SHA3-512:

```text
2bea057829a468bd92f502bcd94bc44896c4d211ffea8caa86d27a67672c749cb0306353c278da80a501715ad5b6f4ec7e6d88a352db081ebfe1b4bcf0ce8471
```

Final-seal signature-file SHA3-512:

```text
cb85d1540363e30d1fb693a839d0b0995a054ae3abdf5166d79c962107d54633fef1e7b6c79c43f44d221f2ba002461fbda925209412fd8cee02797b0406c902
```

The recovery dump reports `operations.jsonl` as 21 valid JSON records, including the owner-requested shell-recovery event. These device-side signatures and digests establish evidence for the named artifacts only. They do **not** by themselves prove that this repository's runtime emits signed SCAR records, that a remote/Merkle anchor exists, or that the separate recovery delivery archive was completed. Preserve those distinctions in repository-specific implementation and release claims. The device recovery record also reports `commands.history` absent at its configured path and `scarlog.sh` not persisted; those remain open recovery-tooling items.
Proposals should include the exact requirement, source revision, implementation scope, tests, expected and actual results, evidence references, limitations, and authorization boundary. Do not represent proposed treaty language as an existing legal obligation.


## SEA-DE — iSH Device Edition

The initial SEA-DE Rust foundation is in [sea-de/](sea-de/), with the device contract in [docs/SEA-DE-ISH-DEVICE-EDITION.md](docs/SEA-DE-ISH-DEVICE-EDITION.md). It is scoped to a supervisor-managed direct child inside iSH. The operator can enter `quarantine` to terminate that child; later starts for the subject are denied by a separate validator executable after it verifies the BLAKE3 SCAR chain.

This is not device-wide iOS control, hostile same-UID process isolation, provider shutdown, or a global kill switch. The executable accepts only the `personal_owner` access domain. Organization/protected-infrastructure authority, Keycloak integration, recovery/unquarantine, TPM/Secure Enclave attestation, and global shutdown are not implemented. Local authorization is explicitly recorded as unverified operator assertion. Unknown memory/network/file-change observations are recorded as null, not falsely asserted as false. SCAR uses append, writer exclusion, file and directory `sync_all`; this is not WORM or rollback-proof storage.

The four access domains are scope labels, not authority grants. Regulatory profiles constrain policy and never confer authority. Existing Sovereignty-AI-Gate, Sovereignty One Core, Risk Engine, SCAR, and human-owner boundaries remain authoritative. See the SEA-DE contract for exact limitations and test scope.


## PENGUIN-49 package — 2026-12-28

The PENGUIN-49 v1.0.0 implementation is maintained as application code rather than inside `docs/`:

- Python package: `penguin49/`; install with `python -m pip install -e .`.
- Python tests: `tests/test_penguin49.py`.
- Rust crate: `rust/penguin49-ledger/`.
- User-facing package instructions: [PENGUIN-49 documentation](docs/README.md).

The package-placement correction moved the Python sources, tests, and Rust crate into their respective source locations, removed all six tracked `docs/*.cpython-313.pyc` artifacts, and added repository ignore rules for Python bytecode and local build artifacts. The historical source-drop commit remains in Git history.

**Verification status for commit `7d8c498303ccd7d31d3e21dae7806fee5868b8be`:** repository tree update confirmed on `main`; automated tests and runtime execution are pending the resulting GitHub Actions runs. This README does not claim a Python or Rust runtime PASS.

## Parallel-12 integration

The [local integration contract](integration/sovereignty-pipes/README.md) mirrors the canonical [Genesis company-pipes manifest](https://github.com/AppelJr/Genesis/blob/main/integration/sovereignty-pipes/company-pipes.json). This repository participates as one node in a shared twelve-member dependency graph—not as one dedicated execution pipeline per repository or part of a fixed sixty-pipeline model. Only task-required participants are invoked.

**Local role and current status:** ISO-UNC-AI supplies PENGUIN-49 session-integrity interviewing and evidence recording. PENGUIN-49 is not a truth detector, lie detector, calibration model, or authorization engine.

The registry is a contract, not runtime proof. Production activation remains fail-closed until task-bound authorization, credential isolation, egress policy, runtime tests, and recoverable SCAR evidence are verified.

## SCAR device-signature evidence — 2026-12-29

**Correction: the owner-provided device event is signed and its Ed25519 signature was successfully verified. It must not be described as unsigned, awaiting signature, or signature-unverified.**

Evidence supplied from the owner's iSH terminal:

- Evidence reference: `device-scar-001` (event timestamp `2026-12-11T14:03:00Z`).
- Signature: SSHSIG / Ed25519, namespace `scar`; detached signature file `event.json.sig`.
- Verification: `ssh-keygen -Y verify` returned `Good "scar" signature for Derek` with key fingerprint `SHA256:SJnfIL40HIANkOq52twnHOpAkPMvfVTppFPN8hfDRq0` — **PASS**.
- Event-byte digest: SHA-256 `5f871b11155e1c0f3240766b58960213644a63e1cdd99490f0ab5a86c5af8f25`; `sha256sum -c` returned `event.json: OK` — **PASS**.
- Bundle integrity: `bundle.sha256` verification returned OK for `event.json`, `event.json.sig`, `allowed_signers`, and `verification.txt` — **PASS**.

These results establish the signature and the listed SHA-256 file-integrity checks for the supplied device evidence. They do **not** establish other properties:

| Property | Evidence status |
|---|---|
| Device event Ed25519 signature | **SIGNED / VERIFIED — PASS** |
| Event and bundle SHA-256 integrity checks | **PASS** |
| Provider token/billing measurement | **PENDING_MEASUREMENT** (event payload) |
| Persistent SCAR ledger append/read-back | **NOT_ESTABLISHED** |
| BLAKE3 event hash / chain finalization | **NOT_ESTABLISHED** |
| Merkle inclusion proof | **NOT_ESTABLISHED** |
| ML-DSA-87 signature on this SCAR event | **NOT_ESTABLISHED** |
| ML-DSA-87 + Ed25519 dual-signature on this SCAR event | **NOT_ESTABLISHED** |

Do not transfer the Ed25519 PASS to ledger persistence, BLAKE3, Merkle, ML-DSA-87, or ULPA accounting. Conversely, do not downgrade this verified Ed25519 signature to `UNSIGNED` because those separate controls remain open. GateOne task-authorization ML-DSA-87 evidence is a distinct artifact and is not proof of ML-DSA-87 signing of this SCAR event.

Provenance note: this status records the owner's supplied terminal transcript; it is not a claim that this repository independently re-ran verification or that the event has been appended to a repository ledger. Preserve the original event bytes and signature unchanged.
