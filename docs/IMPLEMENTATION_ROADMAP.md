# UNC-AI-2026 Implementation Roadmap

**Status:** Proposed engineering plan. This roadmap does not represent deployment, certification, or UN authorization.

## Delivery principles

1. Preserve the pinned baseline and use dedicated branches.
2. No write to `main`, merge, release, or deployment without a separate explicit owner decision.
3. A requirement is complete only when code, tests, evidence, and independent verification all exist.
4. Distinguish design, implementation, execution, verification, and operational deployment.
5. Keep identity, authorization, and provenance separate in every evidence path.
6. Treat legal authority and technical capability as separate workstreams.

## Work packages

| ID | Work package | Exit criteria | Initial status |
|---|---|---|---|
| WP-00 | Truthful documentation baseline | Draft status, legal authority boundaries, evidence register, and traceability published | IN_PROGRESS |
| WP-01 | Q-RAC / sovlog protocol | Versioned schema, canonicalization, key lifecycle, checkpointing, privacy profile, interoperability vectors | NOT_RUN |
| WP-02 | SCAR verifier hardening | Exact schema, independent verifier, negative tests, external anchor, signature profile | NOT_RUN |
| WP-03 | Cryptographic profile | FIPS-aligned algorithm identifiers, ML-DSA/SLH-DSA/ML-KEM profiles, migration tests | NOT_RUN |
| WP-04 | Trinity Sentinel assessment | Validated construct, ground-truth corpus, calibration, error analysis, human review contract | NOT_RUN |
| WP-05 | Binary Gate safety case | Hazard analysis, authority model, physical/software boundary, fault tests, independent safety review | NOT_RUN |
| WP-06 | Privacy engineering | Data inventory, purpose/legal basis, minimization, retention, access, disclosure and deletion controls | NOT_RUN |
| WP-07 | Certification governance | Accreditation rules, assessor competence, non-compensatory gates, sampling, appeal and surveillance | NOT_RUN |
| WP-08 | Pilot evaluation | Defined jurisdiction, consenting participants, independent evaluation, public findings and remediation | NOT_RUN |
| WP-09 | State adoption package | Explanatory memorandum, model law, negotiation text, sponsor outreach, ratification package | NOT_RUN |

## Evidence gates

- **G0 — Specification:** normative requirement and scope are unambiguous.
- **G1 — Implementation:** source and build artifact are pinned.
- **G2 — Test execution:** positive and negative tests run on the pinned artifact.
- **G3 — Independent verification:** a separate verifier confirms evidence and records limitations.
- **G4 — Operational assessment:** security, safety, privacy, and governance reviews are complete.
- **G5 — Deployment authorization:** human owner explicitly authorizes deployment after the preceding gates.

A gate may not be inferred from a document badge, workflow definition, passing unit test alone, or unverified self-report.

## Remediation sequence

### Phase 0 — Baseline correction
- Correct treaty and institutional status labels.
- Correct cryptographic terminology and remove unsupported compliance/certification claims.
- Establish EVIDENCE_REGISTER and its SCAR genesis receipt.
- Preserve the pinned base and publish the traceability map.

### Phase 1 — Protocol specification
- Define Q-RAC/SCAR event schema and canonicalization.
- Define identity, authorization, provenance, trust anchors, and event lifecycle.
- Define privacy, retention, export, and legal hold controls.

### Phase 2 — Reference implementation
- Implement the protocol in a dedicated branch.
- Add deterministic test vectors and independent verification tooling.
- Add external checkpointing and rollback/truncation detection.
- Add cryptographic key lifecycle and PQC profiles only after libraries and trust anchors are verified.

### Phase 3 — Safety and risk validation
- Reframe Trinity Sentinel as a risk-assessment system.
- Validate any predictive or classification outputs against independently curated ground truth.
- Develop Binary Gate hazard analysis and physical safety case.
- Do not deploy unvalidated shutdown or restart logic to live equipment.

### Phase 4 — Controlled pilot
- Select a bounded, lawful pilot environment.
- Obtain institutional approvals and participant safeguards.
- Run adversarial, privacy, resilience, and independent audits.
- Publish limitations and remediation results.

### Phase 5 — Standards and international engagement
- Prepare technical annexes for standards bodies and public consultation.
- Seek independent technical and legal review.
- Develop a state-facing proposal and diplomatic engagement plan.
- Do not imply UN sponsorship or treaty status absent formal action.

## Acceptance reporting

Every release report must include: commit SHA, artifact digests, test command and environment, executed test count, skipped/blocked tests, verifier identity, SCAR record reference, unresolved risks, and explicit authorization status.
