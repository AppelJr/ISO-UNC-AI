# UNC-AI-2026 Project Summary

**Project status:** Proposed convention and technical governance research package.  
**Treaty status:** Not adopted; not open for signature; not in force.  
**UN institutional status:** No UN-AIOEA establishment or UN endorsement is asserted.  
**Certification status:** No treaty-based certification authority or certification is claimed.

## Purpose

This repository develops a proposed international framework for accountable AI governance and a technical validation/evidence architecture that could support future standards, domestic implementation, and intergovernmental negotiation.

## Package contents

| Artifact | Function |
|---|---|
| `UNC-AI-2026_Consolidated_Treaty.md` | Proposed negotiating text, with institutional and legal conditions explicit |
| `LEGAL_BASIS.md` | Existing UN legal procedures versus proposed institutional options |
| `TECHNICAL_ANNEX.md` | Q-RAC/SCAR, cryptography, Trinity Sentinel, Binary Gate, privacy, and conformance requirements |
| `IMPLEMENTATION_ROADMAP.md` | Engineering work packages and evidence gates |
| `STATE_ADOPTION_ROADMAP.md` | State consultation, negotiation, adoption, and ratification pathway |
| `EVIDENCE_REGISTER.md` | Claim-by-claim status and verification requirements |
| `../evidence/scar/000001.json` | SCAR-compatible genesis receipt for the initial evidence-register artifact |

## Architecture lineage

The proposal maps to Sovereignty design concepts: Q-RAC as a candidate protocol related to sovlog/SCAR; Trinity Sentinel as a proposed risk-assessment and evidence-correlation subsystem; and Binary Gate as a human-authority and authorization principle. These relationships establish design lineage, not proof of deployed or validated controls.

## Evidence posture

The inspected repository SCAR verifier validates a canonical SHA-256 hash chain. It explicitly does not verify PQC signatures, hardware attestation, remote-feed authenticity, or immutable storage. Those claims remain unproven until separate implementations, trust anchors, tests, and independent verification exist.

No SIL level, treaty enforcement power, UN agency, certification, production readiness, or state adoption is inferred from documentation or source presence.

## Change control

This documentation package is being prepared on a dedicated branch from the pinned baseline `0bbdc75a77babefe802b897b55003f0e976f2ffb`. The branch does not authorize changes to `main`, merge, release, deployment, or representation to third parties as UN-endorsed.
