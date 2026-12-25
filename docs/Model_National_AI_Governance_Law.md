> **Status correction (2026-12-22):** This is a proposed project document, not an official UN publication or an adopted treaty instrument. UN-AIOEA is a proposed institutional model and is not established by this repository. No UN certification, legal authority, or enforcement power is claimed. Scoring and mappings are illustrative until a valid legal instrument, competent authority, and independent assessment scheme exist. Mandatory rights, safety, authorization, and evidence-integrity failures must not be offset by aggregate points.

# MODEL NATIONAL AI GOVERNANCE BILL — DRAFT TEMPLATE
## Jurisdiction-Specific Legislative Proposal; Requires Enactment

**Legislative Template for National Implementation**

---

## PREAMBLE

An Act, enacted under the constitutional authority of [State], to establish national AI governance and oversight mechanisms, informed by the proposed UNC-AI-2026 framework and applicable international obligations. This model text has no legal force unless adopted through the State's legislative process.

---

## CHAPTER I – GENERAL PROVISIONS

### Section 1 – Legal Authority and Purpose

1. **Authority:** This Act derives its force from [constitutional provision and legislative enactment]. Technical frameworks become legally binding only to the extent expressly incorporated by this Act or valid regulations.

2. **Purpose:** To establish:
   - Comprehensive AI system oversight
   - Mandatory transparency and accountability mechanisms
   - Enforcement powers for AI governance
   - International cooperation frameworks
   - Protection of fundamental rights in AI contexts

3. **Supremacy:** Where conflicts arise between this Act and other legislation, this Act prevails regarding AI system governance.

### Section 2 – Definitions

For the purposes of this Act, terms shall have the meanings assigned in UNC-AI-2026 Article 1, and additionally:

1. **"National AI Oversight Authority (NAIOA)"** means the authority established under Section 11 of this Act.

2. **"Operator"** means any natural or legal person that deploys, uses, or benefits from an AI system within national jurisdiction.

3. **"Provider"** means any natural or legal person that develops, manufactures, or supplies an AI system.

4. **"Deployer"** means any natural or legal person that puts an AI system into service for intended purposes.

### Section 3 – Scope of Application

1. This Act applies to:
   - All AI systems operated within national territory
   - AI systems operated abroad by national entities
   - AI systems whose outputs affect persons within national jurisdiction

2. **Extraterritorial Application:** National entities operating AI systems abroad remain subject to this Act.

3. **Exceptions:** 
   - AI systems used exclusively for personal, non-commercial purposes
   - AI systems used solely for scientific research (with ethical approval)
   - National security systems (subject to separate oversight mechanisms)

---

## CHAPTER II – MANDATORY OBLIGATIONS

### Section 4 – Continuous Monitoring Requirements

All operators of AI systems SHALL implement:

1. **Continuous Output Monitoring:**
   - Real-time logging of AI decisions and outputs
   - Automated anomaly detection
   - Performance metric tracking
   - Bias and fairness monitoring

2. **Q-RAC Immutable Logging:**
   - Cryptographically secured audit trails
   - Tamper-evident mechanisms
   - Retention periods proportionate to documented purpose, necessity, and applicable law
   - Compliance with UNC-AI-2026 Article 2

3. **Data Recording Requirements:**
   - Opaque input/output references and required metadata; content only where necessary and lawful
   - Decision confidence scores
   - Human override events
   - Model versions and parameters
   - Training data lineage

**Penalty for Non-Compliance:** See Section 14.

### Section 5 – Cryptographic Standards

1. **Mandatory Standards:** All Q-RAC implementations SHALL use:
   - SHA3-512 or BLAKE3 for hashing
   - Argon2id for password-based key derivation only
   - ChaCha20-Poly1305 or AES-256-GCM for authenticated encryption\n   - ML-KEM (FIPS 203) for post-quantum key establishment, where required
   - ML-DSA (FIPS 204) and/or SLH-DSA (FIPS 205) for post-quantum digital signatures

2. **Post-Quantum Readiness:** Systems SHALL maintain algorithm agility to support cryptographic updates.

3. **Migration Timeline:** Deprecated algorithms SHALL be replaced within 18 months of NAIOA directive.

### Section 6 – Incident Reporting

1. **Immediate Reporting:** Operators SHALL report incidents to NAIOA within 24 hours of detection.

2. **Root Cause Analysis:** Complete RCA SHALL be submitted within 30 days, including:
   - Causal analysis
   - Affected populations
   - Remediation measures
   - Prevention mechanisms

3. **Public Disclosure:** NAIOA may require public disclosure of incidents affecting public interest, subject to privacy protections.

### Section 7 – Certification Requirements

1. **Mandatory Certification:** The following AI systems SHALL obtain certification before deployment:
   - All High-Risk AI Systems (per UNC-AI-2026 Appendix 2)
   - AI systems processing personal data of >1,000 individuals
   - AI systems deployed in critical infrastructure
   - Autonomous systems operating in public spaces

2. **Certification Process:**
   - Application to NAIOA or recognized Certification Authority
   - Technical audit and compliance assessment
   - Scoring per UNC-AI-2026 Appendix 1
   - Issuance of certificate valid for 12 months

3. **Renewal:** Certification SHALL be renewed annually upon satisfactory re-assessment.

4. **Public Registry:** All certifications SHALL be published in NAIOA's public registry.

### Section 8 – International Cooperation

1. **MLA Obligations:** Operators SHALL cooperate with international mutual legal assistance requests without obstruction.

2. **Cross-Border Deployment:** AI systems deployed across borders SHALL:
   - Obtain certification in each jurisdiction
   - Comply with harmonized international standards
   - Participate in joint audits as required

3. **Data Sharing:** Cross-border data exchanges SHALL comply with:
   - UNC-AI-2026 Article 9 privacy requirements
   - National data protection laws
   - Applicable international treaties

---

## CHAPTER III – PRIVACY AND HUMAN RIGHTS

### Section 9 – Privacy-Preserving Requirements

1. **Default Privacy Protection:** All AI monitoring and logging SHALL implement:
   - Cryptographic anonymization or pseudonymization
   - Data minimization
   - Purpose limitation
   - Zero-knowledge proofs where feasible

2. **Personal Data Disclosure:** Personal data from AI logs MAY ONLY be disclosed when:
   - Judicial authorization exists
   - Disclosure is strictly necessary
   - Disclosure is logged and purpose-bound
   - Affected individuals are notified (unless prohibited)

3. **Compliance Standards:**
   - GDPR (if applicable)
   - National data protection legislation
   - OECD Privacy Guidelines
   - ICCPR Articles 17 & 19

### Section 10 – Rights of Individuals

Individuals have the right to:

1. **Transparency:** Know when AI systems are used in decisions affecting them
2. **Explanation:** Receive meaningful information about AI decision logic
3. **Human Review:** Request human oversight of automated decisions
4. **Correction:** Request correction of inaccurate data
5. **Complaint:** Lodge complaints with NAIOA or Data Protection Authority
6. **Judicial Remedy:** Pursue court action for rights violations

---

## CHAPTER IV – INSTITUTIONAL FRAMEWORK

### Section 11 – National AI Oversight Authority (NAIOA)

1. **Establishment:** A National AI Oversight Authority is hereby established as an independent regulatory body.

2. **Independence:** NAIOA SHALL operate free from political interference, with budget autonomy and fixed-term leadership appointments.

3. **Governance:**
   - Director appointed by [relevant mechanism] for 5-year term
   - Advisory board including technical experts, ethicists, civil society
   - Annual reporting to [legislature]

### Section 12 – Powers of NAIOA

NAIOA is empowered to:

1. **Licensing and Certification:**
   - Grant, suspend, or revoke AI system certifications
   - Accredit certification authorities
   - Maintain public registry

2. **Inspection and Audit:**
   - Conduct unannounced inspections
   - Require production of Q-RAC logs
   - Access source code and training data (with confidentiality protections)
   - Interview technical personnel

3. **Enforcement:**
   - Issue compliance orders
   - Impose administrative fines
   - Order operational shutdowns
   - Refer criminal matters to prosecutors

4. **International Cooperation:**
   - Interface with UN-AIOEA
   - Process MLA requests
   - Participate in joint international audits
   - Contribute to global standards development

5. **Guidance and Support:**
   - Publish technical guidance
   - Provide compliance assistance
   - Offer sandbox environments for innovation
   - Support small and medium enterprises

---

## CHAPTER V – PROHIBITED CONDUCT

### Section 13 – Unlawful Activities

The following are prohibited:

1. **Operating uncertified AI systems** (where certification is required)
2. **Tampering with Q-RAC logs** or audit trails
3. **Withholding data** required for MLA or NAIOA inspections
4. **Deploying AI systems after certification revocation**
5. **Deploying AI systems** during probationary status outside approved restrictions
6. **Obstructing inspections** or audits
7. **Making false statements** in certification applications
8. **Operating AI systems** that violate fundamental rights
9. **Circumventing technical safeguards** required by this Act
10. **Deploying autonomous weapons** without fail-safe mechanisms (if Optional Protocol III adopted)

---

## CHAPTER VI – PENALTIES AND ENFORCEMENT

### Section 14 – Administrative Penalties

1. **Fine Structure:**
   - Tier 1 (Minor violations): Up to €10,000 or 0.5% of annual turnover
   - Tier 2 (Serious violations): Up to €100,000 or 2% of annual turnover
   - Tier 3 (Severe violations): Up to €10 million or 4% of annual turnover
   - Tier 4 (Systemic violations): Up to €20 million or 6% of annual turnover

2. **Aggravating Factors:**
   - Intentional violations
   - Repeated violations
   - Failure to cooperate with investigations
   - Harm to vulnerable populations

3. **Mitigating Factors:**
   - Self-reporting
   - Proactive remediation
   - Cooperation with authorities
   - First-time offenses

### Section 15 – Criminal Liability

1. **Criminal Offenses:**
   - **Willful operation** of high-risk AI without certification: Up to 5 years imprisonment
   - **Intentional tampering** with safety-critical AI logs: Up to 7 years imprisonment
   - **Obstruction** of emergency shutdown orders: Up to 3 years imprisonment

2. **Corporate Criminal Liability:** Legal persons may be held criminally liable for offenses committed by their representatives.

### Section 16 – Operational Shutdown

1. **Emergency Powers:** NAIOA may order immediate shutdown of AI systems that:
   - Pose imminent threat to public safety
   - Violate fundamental rights at scale
   - Operate without required certification
   - Fail to comply with remediation orders

2. **Due Process:** Shutdown orders may be challenged in court within 72 hours, with expedited judicial review.

---

## CHAPTER VII – APPEALS AND REMEDIES

### Section 17 – Right to Appeal

1. All NAIOA decisions may be appealed to [designated court] within 30 days.

2. Appeals SHALL be heard on an expedited basis.

3. Pending appeal, NAIOA decisions remain in effect unless stayed by court order.

### Section 18 – Judicial Review

Courts may:
- Review NAIOA decision-making for lawfulness
- Order NAIOA to reconsider decisions
- Award damages for unlawful actions
- Issue injunctions against AI deployments

---

## CHAPTER VIII – TRANSITIONAL AND FINAL PROVISIONS

### Section 19 – Transitional Provisions

1. **Grace Period:** Existing AI systems have 12 months from Act entry into force to obtain certification.

2. **Legacy Systems:** AI systems deployed before [Act entry date] may continue operation during grace period but SHALL implement monitoring and logging immediately.

### Section 20 – Regulations

1. The [relevant Minister/Authority] may issue regulations to:
   - Specify technical implementation details
   - Update cryptographic standards
   - Adjust certification procedures
   - Establish fee schedules

2. Regulations SHALL be consistent with UNC-AI-2026 and subject to legislative oversight.

### Section 21 – International Alignment

1. NAIOA SHALL monitor international developments and recommend legislative updates to maintain alignment with:
   - UNC-AI-2026 amendments
   - ISO/IEC standards updates
   - NIST framework revisions
   - UN-AIOEA guidance

### Section 22 – Entry into Force

This Act enters into force on [date], 90 days after publication.

---

## ANNEX A – CERTIFICATION SCORE ESCALATION

| **Status**        | **Score** | **Operator Obligations**                     |
|-------------------|-----------|----------------------------------------------|
| Fully Certified   | ≥80       | Annual renewal; normal operations permitted  |
| Conditional       | 60–79     | Quarterly audits; 12-month remediation plan  |
| Probationary      | 40–59     | Monthly reporting; restricted deployment     |
| Non-Compliant     | <40       | Operations prohibited; sanctions imposed     |

---

## ANNEX B – HIGH-RISK AI CATEGORIES (NATIONAL SCHEDULE)

In addition to UNC-AI-2026 Appendix 2, the following are designated high-risk:

1. [National critical infrastructure specific categories]
2. [National security-related AI (separate oversight)]
3. [Healthcare diagnostic and treatment AI]
4. [Educational assessment and admission AI]
5. [Social welfare and benefits determination AI]

---

## LEGISLATIVE HISTORY

**Drafted:** [Date]  
**Introduced:** [Date]  
**Committee Review:** [Date]  
**Passed:** [Date]  
**Promulgated:** [Date]

---

## CERTIFICATION

This Model Law provides a comprehensive framework for national implementation of UNC-AI-2026, ensuring:

✅ Full treaty compliance  
✅ Enforceable domestic mechanisms  
✅ Protection of fundamental rights  
✅ International cooperation capability  
✅ Regulatory clarity and legal certainty

**Status:** Ready for legislative adoption with jurisdiction-specific modifications.

---

**END OF MODEL NATIONAL LAW**
