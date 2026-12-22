# Proposed Convention on Artificial Intelligence Governance and Oversight
## UNC-AI-2026 — Consolidated Negotiating Draft

> **Legal-status notice:** This is a privately authored proposal for intergovernmental consideration. It is not an adopted United Nations treaty, is not in force, has no deposited instruments of ratification, and does not establish a United Nations organ, specialized agency, court jurisdiction, certification authority, or enforcement power. The name “UNC-AI-2026” is a project designation, not a UN document symbol or Treaty Collection registration. Bracketed institutional and procedural choices require state negotiation and legal review.

**Draft status:** Consolidated proposal for consultation  
**Adoption date:** Not adopted  
**Signature:** Not open for signature  
**Entry into force:** Not in force  
**Proposed depositary:** To be agreed by negotiating States; designation of the UN Secretary-General is subject to acceptance and applicable UN procedures.

---

## Preamble

The States considering this Convention,

Recognizing the transformative potential and systemic risks of artificial intelligence systems;

Affirming the principles of the Charter of the United Nations, the Universal Declaration of Human Rights, the International Covenant on Civil and Political Rights, and the International Covenant on Economic, Social and Cultural Rights;

Acknowledging the need for international cooperation, interoperable safeguards, and accountable oversight;

Determined to promote AI systems that respect human dignity, fundamental rights, safety, privacy, democratic institutions, and the rule of law;

Seeking to establish a framework that can be implemented through national law and competent international cooperation;

Agree, subject to negotiation and adoption, as follows:

# Part I — Definitions and scope

## Article 1 — Definitions

For purposes of this proposed Convention:

1. **AI system** means a machine-based system that, for explicit or implicit objectives, infers from inputs how to generate outputs such as predictions, content, recommendations, or decisions that may influence physical or virtual environments.
2. **High-risk AI system** means an AI system presenting significant potential harm to health, safety, fundamental rights, the environment, democratic processes, or the rule of law, as determined under Appendix 2 and applicable domestic law.
3. **Q-RAC** means a proposed Quantum-Resistant Audit Chain protocol: a versioned, append-oriented evidence record system with defined cryptographic integrity, provenance, access, retention, and verification requirements. The term does not assert that any particular implementation is quantum-resistant, immutable, deployed, or certified.
4. **Certification authority** means a competent body recognized or accredited under the legal framework established by a State Party or by a future agreement among States Parties.
5. **Mutual legal assistance (MLA)** means cooperation between competent authorities under applicable treaties and domestic law for lawful investigation, evidence preservation, and enforcement.
6. **Incident** means a malfunction, security event, rights impact, safety event, or unexpected system behavior meeting thresholds established by implementing rules.
7. **Audit failure** means a substantiated failure to produce required evidence, evidence of material tampering or omission, obstruction of a lawfully authorized inspection, or material misrepresentation in an assessment.
8. **Systemic risk event** means an event meeting severity, scale, cross-border, or critical-infrastructure thresholds defined in an implementing annex. A single numerical threshold shall not replace context-specific risk assessment.

## Article 2 — Scope and jurisdiction

1. Each State Party shall implement this Convention within its jurisdiction, consistent with its constitutional framework and international obligations.
2. Each State Party shall define proportionate obligations for providers, deployers, operators, and other responsible actors.
3. Extraterritorial application shall be limited to jurisdictional bases recognized by international law and specified in domestic implementing legislation.
4. This Convention shall not itself confer jurisdiction on a national regulator over persons or conduct outside a State Party’s lawful jurisdiction.

# Part II — Core obligations

## Article 3 — Monitoring and evidence records

1. States Parties shall require proportionate monitoring of high-risk AI systems, including operational status, material decisions, safety events, human interventions, model/version identity, and relevant provenance.
2. Monitoring shall be risk-based and privacy-preserving. Collection of complete input-output content shall not be automatic where less intrusive evidence can meet the stated audit purpose.
3. Evidence records shall support:
   - integrity checking and tamper evidence;
   - trusted time or documented time-source provenance;
   - event ordering and cross-reference;
   - access control and authorization records;
   - retention, legal hold, and defensible deletion;
   - independent verification and export.
4. Retention periods shall be specified by purpose, risk, and applicable law. A seven-year period may be adopted for defined high-risk evidence classes where necessity and proportionality are demonstrated; it shall not require indiscriminate retention of personal content.
5. Quarterly reporting may be required by implementing rules. Automated status changes shall be reviewable, reasoned, and subject to human appeal.

## Article 4 — Cryptographic and interoperability requirements

1. Implementing rules shall specify algorithms by function, standard, parameter set, version, and transition date.
2. Where applicable, the technical profile may include:
   - **Hashing:** SHA3-512 and/or BLAKE3 for integrity digests, with explicit domain separation and canonicalization rules;
   - **Password-derived keys:** Argon2id only for password-based derivation, with parameters and salt requirements;
   - **Authenticated encryption:** AES-256-GCM or ChaCha20-Poly1305 for confidentiality and integrity;
   - **Post-quantum signatures:** ML-DSA under FIPS 204 and/or SLH-DSA under FIPS 205;
   - **Post-quantum key establishment:** ML-KEM under FIPS 203, with an agreed parameter set such as ML-KEM-768.
3. Hashing, key derivation, encryption, signatures, and key establishment are distinct functions and shall not be represented as interchangeable.
4. Ed25519 may be used as a classical companion signature in a hybrid profile; it is not a post-quantum algorithm.
5. Algorithm agility shall include version negotiation, key identification, rotation, revocation, archival verification, downgrade resistance, and tested migration.
6. Migration deadlines shall be based on published threat assessments, standards status, interoperability testing, and the risk of premature or unsafe transition.

## Article 5 — Incident reporting and root-cause analysis

1. States Parties shall establish incident-severity thresholds and reporting channels for high-risk AI systems.
2. Operators shall preserve relevant evidence and notify competent authorities within a defined period after becoming aware of a reportable incident. A twenty-four-hour initial notification target may be used for critical events, with staged updates where facts remain incomplete.
3. A root-cause analysis shall be completed within a risk-appropriate period, with a thirty-day target where feasible, and shall identify causal factors, affected groups, remediation, prevention, and residual risk.
4. Cross-border notifications shall occur only through competent authorities and applicable legal cooperation mechanisms.

## Article 6 — Assessment and certification

1. States Parties may establish or recognize independent assessment and certification schemes for high-risk AI systems.
2. Assessment criteria may reference ISO/IEC 42001, ISO/IEC 23894, relevant IEEE standards, the NIST AI Risk Management Framework, and other appropriate instruments.
3. A reference to a standard does not by itself incorporate the standard into law or establish compliance. The applicable edition, scope, assessment method, and legal effect must be specified.
4. Certification shall require documentary and technical evidence, assessor competence, conflict-of-interest controls, surveillance, renewal, suspension, appeal, and public status information consistent with security and privacy law.
5. A numerical score shall not override a critical failure involving fundamental rights, safety, authorization, evidence integrity, or material deception.

# Part III — Cooperation and institutional arrangements

## Article 7 — Cooperation mechanism and possible international body

1. States Parties shall designate national focal points and establish a Conference of States Parties to review implementation, exchange information, adopt technical annexes, and coordinate capacity-building.
2. States Parties may establish an independent technical secretariat or oversight mechanism by express agreement, defining its mandate, governance, funding, privileges and immunities, accountability, and review.
3. The proposed name **United Nations AI Oversight and Enforcement Authority (UN-AIOEA)** is an institutional option for negotiation only. This draft does not establish UN-AIOEA and does not confer compulsory inspection, source-code access, sanction, procurement-ban, or deployment-prohibition powers on any existing UN body.
4. If States seek to create a United Nations specialized agency, the constitutive instrument and relationship with the United Nations must follow the applicable Charter process, including Articles 57 and 63 where relevant. Alternatively, States may create a separate treaty body or organization without representing it as a UN specialized agency.
5. Any inspection, information-production, or sanction power must be expressly grounded in the final treaty, accepted by the relevant States, and implemented with due process, necessity, proportionality, confidentiality, and judicial or independent review.

## Article 8 — Secretariat, dispute resolution, and review

1. The Conference of States Parties may establish a secretariat and a public registry of treaty status, designated authorities, assessment schemes, and privacy-protected implementation reports.
2. Technical disputes may be referred to an independent expert panel under procedures adopted by the Conference of States Parties.
3. Inter-State disputes concerning interpretation or application shall first be addressed through negotiation or another peaceful means chosen by the parties.
4. Arbitration may be available where the disputing States have consented to it.
5. The International Court of Justice may hear a dispute only where a valid basis of jurisdiction exists, including consent expressed in accordance with the ICJ Statute. This draft does not create universal or compulsory ICJ jurisdiction over all States or disputes.
6. Decisions, findings, and sanctions shall be reasoned, proportionate, reviewable, and published subject to legitimate confidentiality and rights protections.

## Article 9 — Data protection, privacy, and human rights

1. Implementation shall respect applicable international human-rights obligations, including privacy and freedom of expression.
2. Monitoring and MLA exchanges shall apply data minimization, purpose limitation, access controls, security safeguards, retention limits, and accountability.
3. Pseudonymization, cryptographic commitments, zero-knowledge proofs, and differential privacy may be used where appropriate; none shall be described as anonymization or privacy protection without a threat model and validation.
4. Personal data may be disclosed only under a lawful basis, for a specified and necessary purpose, with appropriate authorization and logging.
5. Individuals shall have access to information about material AI decisions affecting them, subject to narrowly tailored lawful restrictions; they shall be able to seek human review, correction, lodge complaints, and pursue effective remedies.
6. Where multiple applicable privacy rules govern, the applicable conflict-of-law rules and the highest legally required protection shall be respected. This clause does not automatically displace domestic or regional law.

# Part IV — Assessment status and remediation

## Article 10 — Assessment outcomes

1. The following illustrative score bands may be used by an assessment scheme:
   - **80–100:** Meets the numerical threshold, subject to all mandatory gates;
   - **60–79:** Conditional assessment and time-bound remediation;
   - **40–59:** Material deficiencies requiring restricted use or enhanced supervision under applicable law;
   - **Below 40:** Fails the numerical threshold.
2. No score shall establish certification unless all mandatory gates pass.
3. Mandatory gates shall include, at minimum, lawful authority, human-rights safeguards, safety case where applicable, evidence integrity, security controls, incident response, and independent assessor competence.
4. Suspension or prohibition of operation may be imposed only by a competent authority under applicable law, with due process and review. This Convention draft does not itself issue such orders.
5. Emergency measures shall be necessary, proportionate, time-limited, documented, and reviewable.

# Part V — Optional protocols

## Optional Protocol I — Advanced technical standards

States Parties accepting this Protocol may adopt technical annexes covering test methods, audit evidence, interoperability, model provenance, supply-chain controls, and assessor qualifications. Technical annexes shall not silently expand treaty powers or reduce rights protections.

## Optional Protocol II — Post-quantum migration

1. Parties accepting this Protocol shall maintain a cryptographic inventory and migration plan.
2. Migration shall proceed through tested hybrid operation, controlled replacement of vulnerable functions, and periodic interoperability review.
3. Each phase shall define algorithm identifiers, key lifecycle, revocation, downgrade protection, archival verification, and rollback criteria.
4. No phase shall be considered complete solely because an algorithm name appears in documentation.

## Optional Protocol III — Human override and fail-safe behavior

1. High-risk autonomous systems shall provide a human intervention mechanism appropriate to the hazard and operational context.
2. Response-time requirements shall be derived from hazard analysis and validated under representative fault conditions; a universal five-second limit shall not substitute for a safety case.
3. Override authority, authentication, separation of duties, and recovery authority shall be defined before deployment.
4. Safe-state behavior shall be independently tested. Where physical safety depends on a hardware interlock, software status or remote commands shall not be represented as a substitute for the required physical safety mechanism.
5. Shutdown and restart shall be logged, but a shutdown command shall not be allowed to create a greater hazard than the condition it is intended to mitigate.

# Appendix 1 — Illustrative assessment matrix

| Domain | Maximum points | Example evidence |
|---|---:|---|
| Registration and classification | 20 | Inventory, system boundaries, risk classification, supply-chain provenance |
| Cryptographic implementation | 25 | Algorithm profile, key lifecycle, signature verification, migration tests |
| Incident management | 25 | Detection evidence, notification records, RCA, remediation effectiveness |
| Reporting and transparency | 15 | Reports, disclosure controls, status history, appeals |
| International cooperation | 15 | Lawful request handling, joint assessment participation, response records |
| **Total** | **100** | |

Scoring shall use defined sampling, confidence, severity, and evidence-quality rules. Critical failures are non-compensatory and cannot be offset by points in other domains.

# Appendix 2 — High-risk categories

1. Biometric identification and categorization.
2. Critical infrastructure management.
3. Educational and vocational training assessment.
4. Employment, worker management, and access to self-employment.
5. Access to essential private and public services.
6. Law enforcement, including predictive policing and evidence assessment.
7. Migration, asylum, and border-control management.
8. Administration of justice and democratic processes.
9. Autonomous weapons systems, subject to applicable international humanitarian law.
10. Financial-services creditworthiness and risk assessment.

## Article 11 — Entry into force

1. This Convention shall enter into force ninety days after the deposit of the thirtieth instrument of ratification, acceptance, approval, or accession, provided that the depositary has accepted the function and the final treaty specifies this threshold.
2. For each State consenting to be bound after entry into force, the Convention shall enter into force for that State thirty days after deposit of its instrument, unless the final treaty provides otherwise.
3. These thresholds are negotiating options only until adopted in a final instrument.

## Article 12 — Amendments and technical annexes

1. Any State Party may propose an amendment by written notification to the depositary or secretariat designated by the final treaty.
2. The Conference of States Parties shall determine the procedure for consideration and adoption. A two-thirds majority may be used if agreed in the final text.
3. An amendment shall enter into force only in accordance with the acceptance threshold and procedure specified in the final treaty.
4. Technical annexes may be updated by the Conference of States Parties under a defined procedure. An annex update shall not expand substantive obligations, enforcement powers, or rights limitations without the consent required for a treaty amendment.

## Article 13 — Reservations

1. The final Convention shall specify whether reservations are permitted and the procedure for their formulation and objection.
2. No reservation may be permitted where it is incompatible with the object and purpose of the Convention, subject to the applicable law of treaties.
3. Reservations, objections, and withdrawals of reservations shall be notified and made publicly available by the agreed depositary.

## Article 14 — Withdrawal

1. A State Party may withdraw by written notification to the depositary, with effect twelve months after receipt unless the final treaty specifies another period.
2. Withdrawal shall not affect obligations or liabilities accrued before its effective date.
3. Ongoing investigations, lawful evidence-preservation duties, and cooperation obligations shall continue only to the extent required by the Convention, another applicable agreement, or domestic law.
4. Any transitional treatment of certificates issued before withdrawal must be specified in the final treaty and domestic implementing law; this draft does not confer automatic post-withdrawal international recognition.

# Final provisions — Drafting options for negotiation

1. **Entry into force:** States may select a threshold such as thirty instruments of ratification, acceptance, approval, or accession, followed by a specified period. The threshold is a negotiating proposal, not an existing fact.
2. **Amendments:** The final text shall specify adoption, acceptance, and entry-into-force rules for amendments and technical annexes.
3. **Reservations:** The final text shall define whether reservations are permitted and the procedure for objections.
4. **Withdrawal:** The final text shall specify notice, effective date, and treatment of pending investigations and accrued obligations.
5. **Depositary:** The negotiating States shall agree on a depositary. Any designation of the UN Secretary-General is subject to the Secretary-General's acceptance and applicable procedures.
6. **Registration:** Registration under Article 102 of the UN Charter is a subsequent legal act and is not achieved by labeling a draft or repository entry as registered.

**End of proposed negotiating draft.**
