# Compliance and Validation Overview

> **Status:** Research mapping and draft assessment guidance only. This document does not establish certification, legal compliance, or a safety integrity level.

## Standards and frameworks referenced

| Framework | Intended use | Evidence status |
|---|---|---|
| ISO/IEC 27037 | Digital evidence handling reference | Mapping only; conformity not assessed here |
| IEC 61508 | Functional safety reference where applicable | No SIL claim; safety case and independent assessment required |
| NIST SP 800-53 | Security/privacy control reference | Mapping only; control effectiveness not established |
| NIST AI RMF | AI risk-management framework | Alignment requires control-by-control evidence |
| ISO/IEC 42001 | AI management-system reference | No certification claimed |
| ISO/IEC 23894 | AI risk-management guidance | No certification claimed |
| UNC-AI-2026 | Proposed convention draft | Not adopted or in force |

## Validation pipeline

The repository describes validation stages including core checks, extended checks, hardware-attestation interfaces, threat-feed references, and signature-update checks. The presence of a stage in documentation or configuration does not prove that it ran or that it validates the underlying fact.

Each result must identify the exact source revision, environment, command, test inputs, expected outcome, actual outcome, evidence artifact, and verifier.

## Evidence artifacts

Validation outputs should be recorded using the repository's evidence schema and SCAR mechanism. The currently inspected SCAR verifier checks canonical SHA-256 record hashes and predecessor links only. It does not establish PQC signature validity, hardware quote validity, immutable storage, or certification.

## Status vocabulary

Use PASS only for an executed check with retained evidence. Otherwise use FAIL, NOT_RUN, BLOCKED, UNPROVEN, NOT_APPLICABLE, or STALE as appropriate.
