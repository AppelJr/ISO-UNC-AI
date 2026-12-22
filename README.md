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

The inspected SCAR verifier uses canonical JSON and SHA-256 record hashes with predecessor links. Its source explicitly limits the verifier's claims: it does not itself establish ML-DSA/PQC signature validity, hardware attestation, remote-feed authenticity, or immutable storage. Those require separately configured trust anchors, verifier backends, and independent evidence.

No ISO, IEC, NIST, IEEE, CSA STAR, FedRAMP, DoD, UN, or other certification is claimed by this README. Compliance status must be supported by the relevant authority's assessment and primary evidence.

## Governance principles

- Human authority and authorization are explicit.
- Identity, authorization, and provenance remain separate.
- High-risk decisions require reviewable evidence and meaningful human oversight.
- Privacy and data minimization apply to logs and audit exports.
- PASS is reserved for checks actually executed and verified.
- No repository merge, release, or deployment follows from documentation acceptance alone.

## Contributing

Proposals should include the exact requirement, source revision, implementation scope, tests, expected and actual results, evidence references, limitations, and authorization boundary. Do not represent proposed treaty language as an existing legal obligation.
