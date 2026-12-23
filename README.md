[![ISO-UNC-AI Validate](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/validate.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/validate.yml) [![Python package](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/python-package.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/python-package.yml) [![Pylint](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/pylint.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/pylint.yml) [![SCAR — Sovereign Compliance Audit Record](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/SCAR.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/SCAR.yml) [![Repository Watchdog](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/repository-watchdog.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/repository-watchdog.yml) [![Node.js CI](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/node.js.yml/badge.svg)](https://github.com/AppelJr/ISO-UNC-AI/actions/workflows/node.js.yml) 
# AI System Validator

ISO-UNC-AI compliant AI system validation suite.

## What It Does

Validates AI systems across five modules: core tests, extended tests,
hardware attestation, threat feed cross-reference, and signature update
vest. Fail-closed by design — any module failure halts validation.

## Structure

- `sys-validator.py` — Python validation engine
- `validator.js` — JavaScript client-side checks
- `log-schema.js` — structured log output schema
- `SYSTEM_VALIDATOR.md` — compliance flowchart
- `validator_logic.yaml` — module stack definition
- `docs/` — extended documentation
- `templates/` — vendor disclosure and evidence manifest templates
- `.github/workflows/validate.yml` — CI validation workflow

## Compliance

- ISO/IEC 27037 (Evidence Handling)
- IEC 61508 (Functional Safety)
- NIST SP 800-53 PE-10 (Emergency Shutoff)
- UNC-AI-2026 Optional Protocol III

## License

MIT + Secure-Use Clause. See LICENSE.md.

## Operator

AppelJr / Ara — ISO-UNC-AI



🧠 AI System Validator Compliance Process (Standard Protocol)

This process outlines the universal threat detection and system compliance validation model used for AI and compute nodes. It is designed for transparent, lawful inspection and broad community auditing.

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

Final-seal manifest SHA3-512:

```text
2bea057829a468bd92f502bcd94bc44896c4d211ffea8caa86d27a67672c749cb0306353c278da80a501715ad5b6f4ec7e6d88a352db081ebfe1b4bcf0ce8471
```

Final-seal signature-file SHA3-512:

```text
cb85d1540363e30d1fb693a839d0b0995a054ae3abdf5166d79c962107d54633fef1e7b6c79c43f44d221f2ba002461fbda925209412fd8cee02797b0406c902
```

The recovery dump reports `operations.jsonl` as 21 valid JSON records, including the owner-requested shell-recovery event. These device-side signatures and digests establish evidence for the named artifacts only. They do **not** by themselves prove that this repository's runtime emits signed SCAR records, that a remote/Merkle anchor exists, or that the separate recovery delivery archive was completed. Preserve those distinctions in repository-specific implementation and release claims. The device recovery record also reports `commands.history` absent at its configured path and `scarlog.sh` not persisted; those remain open recovery-tooling items.
