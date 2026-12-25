> **Status correction (2026-12-22):** This is a proposed project document, not an official UN publication or an adopted treaty instrument. UN-AIOEA is a proposed institutional model and is not established by this repository. No UN certification, legal authority, or enforcement power is claimed. Scoring and mappings are illustrative until a valid legal instrument, competent authority, and independent assessment scheme exist. Mandatory rights, safety, authorization, and evidence-integrity failures must not be offset by aggregate points.

# PROPOSED NIST SP 800-53 / 800-207 CONTROL MAPPING
## Draft mapping from proposed UNC-AI-2026 provisions to NIST frameworks

**Version:** 1.0  
**Mapping Authority:** Project-maintained draft; no UN-AIOEA authority exists  
**NIST Standards Referenced:**
- NIST SP 800-53 Rev. 5 (Security and Privacy Controls)
- NIST SP 800-207 (Zero Trust Architecture)
- NIST AI Risk Management Framework (AI RMF 1.0)

---

## EXECUTIVE SUMMARY

This document provides a preliminary mapping between proposed UNC-AI-2026 provisions and NIST cybersecurity controls. A mapping is not evidence of implementation, effectiveness, legal incorporation, or certification, enabling:

1. **Unified Compliance:** Organizations can satisfy both treaty and NIST obligations simultaneously
2. **Control Reuse:** Existing NIST implementations can be leveraged for UNC-AI-2026 compliance
3. **Audit Efficiency:** Single control assessment satisfies multiple frameworks
4. **Risk Management:** Integrated approach to AI system security and governance

---

## MAPPING METHODOLOGY

### Mapping Categories

**DIRECT:** UNC-AI-2026 requirement directly corresponds to NIST control(s)  
**PARTIAL:** NIST control addresses part of UNC-AI-2026 requirement  
**ENHANCED:** UNC-AI-2026 requires additional measures beyond NIST baseline  
**NEW:** UNC-AI-2026 introduces requirement not covered by NIST

### Implementation Guidance

For each mapping:
- **UNC-AI Requirement:** Specific treaty article or provision
- **NIST Control(s):** Applicable control family and specific controls
- **Mapping Type:** DIRECT / PARTIAL / ENHANCED / NEW
- **Implementation Notes:** Practical guidance for unified compliance
- **Evidence Requirements:** What auditors will verify

---

## PART I – CORE OPERATIONAL CONTROLS

### 1. CONTINUOUS MONITORING

#### UNC-AI-2026 Article 2.1
**Requirement:** All AI systems SHALL implement continuous monitoring of outputs, decisions, and operations.

**NIST Mapping:**

| NIST Control | Control Name | Mapping Type | Notes |
|--------------|--------------|--------------|-------|
| **SI-4** | System Monitoring | DIRECT | Continuous monitoring of AI system operations |
| **SI-4(2)** | Automated Tools for Real-Time Analysis | DIRECT | Real-time AI output monitoring |
| **SI-4(5)** | System-Generated Alerts | DIRECT | Automated anomaly detection |
| **SI-4(23)** | Host-Based Devices | PARTIAL | Applied to AI inference endpoints |
| **CA-7** | Continuous Monitoring | DIRECT | Overall continuous monitoring strategy |
| **CA-7(1)** | Independent Assessment | ENHANCED | Requires third-party AI audit |

**Implementation Notes:**
- Deploy monitoring agents on all AI inference endpoints
- Configure real-time alerting for output anomalies
- Integrate AI-specific metrics (confidence scores, bias indicators)
- Establish baseline behavior profiles for AI systems

**Evidence Requirements:**
- Monitoring system configuration documentation
- Real-time alert logs showing AI-specific triggers
- Dashboards displaying AI output metrics
- Anomaly detection rule sets

---

### 2. IMMUTABLE AUDIT LOGGING (Q-RAC)

#### UNC-AI-2026 Article 2.2
**Requirement:** Monitoring data SHALL be recorded in Q-RAC ledgers with cryptographic integrity protection, tamper-evident mechanisms, granular timestamping, and 7-year retention.

**NIST Mapping:**

| NIST Control | Control Name | Mapping Type | Notes |
|--------------|--------------|--------------|-------|
| **AU-9** | Protection of Audit Information | DIRECT | Cryptographic protection of logs |
| **AU-9(2)** | Store on Separate Physical Systems/Components | PARTIAL | Q-RAC may use distributed ledger |
| **AU-9(3)** | Cryptographic Protection | DIRECT | Required cryptographic integrity |
| **AU-9(4)** | Access by Subset of Privileged Users | DIRECT | Restricted Q-RAC access |
| **AU-11** | Audit Record Retention | DIRECT | 7-year retention requirement |
| **AU-11(1)** | Long-Term Retrieval Capability | DIRECT | Ensures retrievability over 7 years |
| **SC-8(1)** | Cryptographic Protection (data in transit) | DIRECT | Q-RAC log transmission security |
| **SC-28** | Protection of Information at Rest | DIRECT | Q-RAC storage encryption |
| **SC-28(1)** | Cryptographic Protection | DIRECT | At-rest encryption for logs |

**Implementation Notes:**
- Implement blockchain or similar append-only ledger technology
- Use NIST-approved post-quantum cryptographic algorithms
- Configure automated timestamp verification
- Establish secure off-site backup for 7-year retention
- Implement role-based access control (RBAC) for Q-RAC

**Evidence Requirements:**
- Q-RAC architecture documentation
- Cryptographic algorithm specifications (SHA3-512, BLAKE3)
- Tamper-evidence test results
- Retention policy documentation
- Access control matrix for Q-RAC

---

### 3. INCIDENT RESPONSE

#### UNC-AI-2026 Article 4
**Requirement:** Incidents SHALL be flagged within 24 hours; root cause analysis completed within 30 days.

**NIST Mapping:**

| NIST Control | Control Name | Mapping Type | Notes |
|--------------|--------------|--------------|-------|
| **IR-4** | Incident Handling | DIRECT | Overall incident response framework |
| **IR-4(1)** | Automated Incident Handling Processes | ENHANCED | AI-specific incident automation |
| **IR-5** | Incident Monitoring | DIRECT | Real-time incident tracking |
| **IR-6** | Incident Reporting | DIRECT | 24-hour reporting requirement |
| **IR-6(1)** | Automated Reporting | DIRECT | Automated Q-RAC flagging |
| **IR-6(3)** | Supply Chain Coordination | PARTIAL | MLA notification mechanism |
| **IR-8** | Incident Response Plan | ENHANCED | AI-specific response procedures |

**Implementation Notes:**
- Develop AI incident classification taxonomy
- Configure automated detection and flagging systems
- Establish incident severity thresholds
- Create templates for 30-day RCA reports
- Define MLA escalation criteria and automation

**Evidence Requirements:**
- AI incident response plan
- Incident detection and flagging logs
- RCA reports with timestamps
- MLA notification records
- Incident metrics dashboard

---

### 4. CRYPTOGRAPHIC STANDARDS

#### UNC-AI-2026 Article 3
**Requirement:** Post-quantum cryptographic algorithms (SHA3-512, BLAKE3, Argon2id, ChaCha20, Dilithium/Falcon).

**NIST Mapping:**

| NIST Control | Control Name | Mapping Type | Notes |
|--------------|--------------|--------------|-------|
| **SC-12** | Cryptographic Key Establishment and Management | DIRECT | Post-quantum key management |
| **SC-12(2)** | Symmetric Keys | DIRECT | ChaCha20 key management |
| **SC-12(3)** | Asymmetric Keys | DIRECT | Dilithium/Falcon key management |
| **SC-13** | Cryptographic Protection | DIRECT | Algorithm implementation |
| **IA-7** | Cryptographic Module Authentication | DIRECT | Authenticated cryptographic operations |
| **SC-17** | Public Key Infrastructure Certificates | ENHANCED | Post-quantum PKI |

**Implementation Notes:**
- Inventory all cryptographic implementations
- Migrate to NIST-approved post-quantum algorithms
- Implement hybrid classical+PQ schemes during transition
- Validate FIPS 140-3 compliance for cryptographic modules
- Establish crypto-agility framework

**Evidence Requirements:**
- Cryptographic algorithm inventory
- FIPS 140-3 validation certificates
- Key management procedures
- Post-quantum migration roadmap
- Algorithm agility test results

---

## PART II – ZERO TRUST ARCHITECTURE

#### UNC-AI-2026 Implicit Requirement
AI systems operating in distributed, cross-border environments require zero-trust security models.

**NIST SP 800-207 Mapping:**

| ZTA Principle | UNC-AI Application | Implementation |
|---------------|-------------------|----------------|
| **Never Trust, Always Verify** | All AI system interactions require authentication | Mutual TLS for AI API calls |
| **Least Privilege Access** | Role-based access to Q-RAC and AI controls | RBAC with just-in-time elevation |
| **Assume Breach** | AI systems designed with containment | Microsegmentation of AI workloads |
| **Verify Explicitly** | All data flows cryptographically verified | Digital signatures on AI inputs/outputs |
| **Continuous Authentication** | Session-based re-authentication | Adaptive authentication for AI operators |

**Implementation Controls:**

| NIST Control | Control Name | ZTA Application |
|--------------|--------------|-----------------|
| **AC-2** | Account Management | AI system service accounts |
| **AC-3** | Access Enforcement | Policy-based AI resource access |
| **AC-4** | Information Flow Enforcement | AI data flow controls |
| **AC-6** | Least Privilege | Minimal AI system permissions |
| **SC-7** | Boundary Protection | AI workload microsegmentation |
| **SC-7(5)** | Deny by Default / Allow by Exception | AI API gateway policies |

**Implementation Notes:**
- Deploy software-defined perimeter (SDP) for AI infrastructure
- Implement policy enforcement points (PEPs) at AI system boundaries
- Use policy decision points (PDPs) for context-aware access control
- Enable device fingerprinting for AI client authentication
- Implement continuous monitoring of AI system trust levels

---

## PART III – PRIVACY AND DATA PROTECTION

#### UNC-AI-2026 Article 9
**Requirement:** Privacy-preserving by default; cryptographic anonymization; data minimization; purpose binding; GDPR/ICCPR alignment.

**NIST Mapping:**

| NIST Control | Control Name | Mapping Type | Notes |
|--------------|--------------|--------------|-------|
| **Privacy Controls (Appendix J)** | | | |
| **IP-1** | Consent | ENHANCED | GDPR-level consent for AI processing |
| **IP-2** | Individual Access | DIRECT | Right to access AI decision records |
| **IP-3** | Redress | DIRECT | Complaint mechanisms |
| **IP-4** | Complaint Management | DIRECT | Grievance procedures |
| **AR-1** | Governance and Privacy Program | ENHANCED | AI-specific privacy governance |
| **AR-2** | Privacy Impact and Risk Assessment | DIRECT | AI privacy impact assessments |
| **AR-3** | Privacy Requirements for Contractors and Service Providers | DIRECT | Supply chain privacy |
| **AR-4** | Privacy Monitoring and Auditing | DIRECT | Privacy-preserving log audits |
| **AR-5** | Privacy Awareness and Training | PARTIAL | AI privacy training |
| **DM-1** | Minimization of Personally Identifiable Information | DIRECT | Data minimization requirement |
| **DM-2** | Data Retention and Disposal | DIRECT | Purpose-bound retention |
| **DM-3** | Minimization of PII Used in Testing, Training, and Research | ENHANCED | AI training data minimization |
| **DI-1** | Data Quality | PARTIAL | Accuracy for AI inputs |
| **DI-2** | Data Integrity and Data Integrity Board | DIRECT | AI data integrity verification |

**Implementation Notes:**
- Implement differential privacy techniques for AI training
- Deploy homomorphic encryption for privacy-preserving inference
- Use secure multi-party computation (SMPC) for federated learning
- Configure purpose-binding metadata in Q-RAC
- Establish privacy-preserving record linkage (PPRL)

**Evidence Requirements:**
- Privacy impact assessment for AI systems
- Data flow diagrams showing anonymization points
- Technical privacy controls documentation
- GDPR compliance mapping
- Data subject rights fulfillment procedures

---

## PART IV – SUPPLY CHAIN RISK MANAGEMENT

#### UNC-AI-2026 Article 1.4 & Implicit Requirements
**Requirement:** Supply chain transparency; third-party component disclosure; training data provenance.

**NIST Mapping:**

| NIST Control | Control Name | Mapping Type | Notes |
|--------------|--------------|--------------|-------|
| **SR-1** | Policy and Procedures | ENHANCED | AI supply chain policy |
| **SR-2** | Supply Chain Risk Management Plan | DIRECT | AI-specific SCRM |
| **SR-3** | Supply Chain Controls and Processes | ENHANCED | AI component controls |
| **SR-4** | Provenance | DIRECT | Training data and model provenance |
| **SR-5** | Acquisition Strategies, Tools, and Methods | PARTIAL | AI procurement requirements |
| **SR-6** | Supplier Assessments and Reviews | DIRECT | AI vendor assessments |
| **SR-11** | Component Authenticity | ENHANCED | Model and data authenticity |
| **SR-12** | Component Disposal | PARTIAL | AI model lifecycle management |

**AI-Specific Supply Chain Controls:**

| AI Component | NIST Control | UNC-AI Requirement |
|--------------|--------------|-------------------|
| Training Data | SR-4, DM-3 | Provenance documentation |
| Pre-trained Models | SR-11 | Authenticity verification |
| Third-party APIs | SR-6 | Vendor risk assessment |
| AI Libraries/Frameworks | SR-3 | SBOM generation |
| Cloud AI Services | SR-2 | Service-level agreements |

**Implementation Notes:**
- Generate Software Bill of Materials (SBOM) for AI systems
- Document training data sources and licenses
- Verify digital signatures on pre-trained models
- Conduct vendor security assessments for AI service providers
- Implement model cards and datasheets

**Evidence Requirements:**
- AI system SBOM
- Training data provenance documentation
- Third-party component risk assessments
- Model authenticity verification records
- Supply chain monitoring dashboards

---

## PART V – COMPREHENSIVE CONTROL MATRIX

### Complete UNC-AI-2026 to NIST Mapping

| UNC-AI Requirement | NIST Control(s) | Mapping Type | Implementation Priority |
|-------------------|-----------------|--------------|------------------------|
| **Article 2.1** - Continuous Monitoring | SI-4, SI-4(2), SI-4(5), CA-7 | DIRECT | HIGH |
| **Article 2.2** - Q-RAC Logging | AU-9, AU-9(3), AU-11, SC-8(1), SC-28(1) | DIRECT | HIGH |
| **Article 2.3** - Log Content Requirements | AU-3, AU-12 | ENHANCED | HIGH |
| **Article 3.1** - Post-Quantum Crypto | SC-12, SC-13, IA-7 | DIRECT | HIGH |
| **Article 3.2** - Algorithm Agility | SC-12(1), CP-13 | ENHANCED | MEDIUM |
| **Article 4.1** - 24-Hour Incident Flagging | IR-6, IR-6(1) | DIRECT | HIGH |
| **Article 4.2** - 30-Day RCA | IR-4, IR-4(1) | ENHANCED | HIGH |
| **Article 4.3** - MLA Triggers | IR-6(3) | NEW | MEDIUM |
| **Article 5** - Certification | CA-2, CA-2(1), CA-2(2) | PARTIAL | HIGH |
| **Article 6** - Cross-Border Cooperation | SC-7(13), SC-7(20) | NEW | MEDIUM |
| **Article 7** - UN-AIOEA Enforcement | PM-1, PM-2 | NEW | MEDIUM |
| **Article 9.1** - Privacy by Default | IP-1, DM-1, AR-2 | ENHANCED | HIGH |
| **Article 9.2** - Anonymization | DM-1, DM-3, SC-28 | ENHANCED | HIGH |
| **Article 9.3** - Data Minimization | DM-1 | DIRECT | HIGH |
| **Article 9.4** - Zero-Knowledge Proofs | SC-12(2), SC-13 | NEW | LOW |
| **Article 9.6** - Data Subject Rights | IP-2, IP-3, IP-4 | DIRECT | HIGH |
| **Supply Chain Transparency** | SR-1 through SR-12 | ENHANCED | MEDIUM |
| **High-Risk Classification** | RA-1, RA-2, RA-3 | ENHANCED | HIGH |

---

## PART VI – IMPLEMENTATION ROADMAP

### Phase 1: Immediate (0-3 Months)

**Focus:** Critical security and monitoring controls

1. **Deploy Continuous Monitoring**
   - Controls: SI-4, CA-7
   - Deliverable: Real-time AI output monitoring
   - Evidence: Monitoring dashboards

2. **Implement Q-RAC Logging**
   - Controls: AU-9, AU-11
   - Deliverable: Immutable audit logs
   - Evidence: Log integrity verification

3. **Establish Incident Response**
   - Controls: IR-4, IR-6
   - Deliverable: AI incident response plan
   - Evidence: Incident handling procedures

### Phase 2: Short-Term (3-6 Months)

**Focus:** Cryptographic hardening and privacy

1. **Deploy Post-Quantum Crypto**
   - Controls: SC-12, SC-13
   - Deliverable: PQ algorithm implementation
   - Evidence: Cryptographic inventory

2. **Implement Privacy Controls**
   - Controls: DM-1, AR-2, IP-1
   - Deliverable: Privacy-preserving AI operations
   - Evidence: Privacy impact assessments

3. **Supply Chain Documentation**
   - Controls: SR-4, SR-6
   - Deliverable: AI component SBOM
   - Evidence: Provenance records

### Phase 3: Medium-Term (6-12 Months)

**Focus:** Certification and cross-border operations

1. **Achieve Certification**
   - Controls: CA-2, CA-7
   - Deliverable: UNC-AI-2026 certification
   - Evidence: Audit reports scoring ≥80

2. **Enable MLA Cooperation**
   - Controls: IR-6(3), SC-7(13)
   - Deliverable: Cross-border coordination
   - Evidence: MLA exchange records

3. **Zero Trust Implementation**
   - Controls: AC-2, AC-3, SC-7
   - Deliverable: ZTA for AI systems
   - Evidence: Architecture diagrams

### Phase 4: Long-Term (12-24 Months)

**Focus:** Continuous improvement and optimization

1. **Algorithm Agility**
   - Controls: SC-12(1), CP-13
   - Deliverable: Crypto migration capability
   - Evidence: Migration test results

2. **Advanced Privacy Techniques**
   - Controls: SC-13 (extended)
   - Deliverable: Homomorphic encryption, SMPC
   - Evidence: Privacy-preserving computation

3. **International Standards Alignment**
   - Controls: Multiple
   - Deliverable: ISO/IEC + NIST + UNC-AI unified compliance
   - Evidence: Cross-framework audit

---

## PART VII – AUDIT GUIDANCE

### Using This Mapping for Compliance Audits

**For Organizations:**
1. Inventory existing NIST control implementations
2. Identify gaps against UNC-AI-2026 using this mapping
3. Prioritize HIGH priority mappings
4. Implement missing or ENHANCED controls
5. Document unified compliance evidence

**For Auditors:**
1. Request NIST SP 800-53 System Security Plan (SSP)
2. Cross-reference with UNC-AI-2026 requirements using this mapping
3. Verify ENHANCED controls meet treaty-specific requirements
4. Assess NEW controls unique to UNC-AI-2026
5. Score per UNC-AI-2026 Appendix 1 certification matrix

### Evidence Cross-Walk

| UNC-AI Evidence | NIST Evidence | Location |
|-----------------|---------------|----------|
| Q-RAC logs | AU-9 audit logs | Log management system |
| Incident RCA reports | IR-4 incident reports | Incident tracking system |
| Cryptographic specifications | SC-12/13 crypto documentation | Security architecture docs |
| Privacy impact assessments | AR-2 PIA reports | Privacy program documentation |
| Supply chain SBOM | SR-4 provenance records | Asset management system |
| Certification scores | CA-2 assessment reports | Governance, Risk, Compliance (GRC) platform |

---

## PART VIII – CONTROL TAILORING GUIDANCE

### Baseline Selection

**AI System Risk Classification → NIST Baseline**

| UNC-AI Risk Level | NIST Baseline | Rationale |
|-------------------|---------------|-----------|
| High-Risk AI (Appendix 2) | HIGH or above | Critical systems require maximum controls |
| Medium-Risk AI | MODERATE | Standard enterprise controls |
| Low-Risk AI | LOW | Foundational controls |

### Tailoring Considerations

**ENHANCED Controls:** UNC-AI-2026 requires additional measures
- Example: AU-11 retention extended from 1 year (NIST) to 7 years (UNC-AI)
- Implementation: Configure log retention policies to meet 7-year requirement

**NEW Controls:** UNC-AI-2026 introduces novel requirements
- Example: MLA cross-border notification (no direct NIST equivalent)
- Implementation: Establish custom control mapped to IR-6(3) with extensions

**RELAXED Controls:** (None - UNC-AI-2026 never weakens NIST baselines)

---

## PART IX – REFERENCE ARCHITECTURE

### Unified NIST + UNC-AI Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    AI SYSTEM PERIMETER                   │
│                (Zero Trust Architecture)                  │
│                                                           │
│  ┌────────────────────────────────────────────────────┐  │
│  │           AI INFERENCE LAYER                       │  │
│  │  - Continuous Monitoring (SI-4)                    │  │
│  │  - Output Logging to Q-RAC (AU-9, AU-11)          │  │
│  │  - Anomaly Detection (SI-4(5))                    │  │
│  └────────────────────────────────────────────────────┘  │
│                          ▲                                │
│                          │                                │
│  ┌────────────────────────────────────────────────────┐  │
│  │     CRYPTOGRAPHIC PROTECTION LAYER                 │  │
│  │  - Post-Quantum Signatures (SC-12, SC-13)         │  │
│  │  - ChaCha20 Encryption (SC-28(1))                 │  │
│  │  - SHA3-512 Hashing (AU-9(3))                     │  │
│  └────────────────────────────────────────────────────┘  │
│                          ▲                                │
│                          │                                │
│  ┌────────────────────────────────────────────────────┐  │
│  │          Q-RAC IMMUTABLE LEDGER                    │  │
│  │  - Append-Only Storage (AU-9)                      │  │
│  │  - 7-Year Retention (AU-11)                        │  │
│  │  - Distributed Backup (CP-9)                       │  │
│  │  - Tamper-Evident Mechanism (AU-9(3))             │  │
│  └────────────────────────────────────────────────────┘  │
│                          ▲                                │
│                          │                                │
│  ┌────────────────────────────────────────────────────┐  │
│  │       INCIDENT RESPONSE & MLA LAYER                │  │
│  │  - 24-Hour Flagging (IR-6(1))                      │  │
│  │  - 30-Day RCA (IR-4)                               │  │
│  │  - Cross-Border Notification (IR-6(3))            │  │
│  └────────────────────────────────────────────────────┘  │
│                          ▲                                │
│                          │                                │
│  ┌────────────────────────────────────────────────────┐  │
│  │         PRIVACY & DATA PROTECTION LAYER            │  │
│  │  - Anonymization (DM-1, DM-3)                      │  │
│  │  - Data Minimization (DM-1)                        │  │
│  │  - Purpose Binding (AR-4)                          │  │
│  │  - Data Subject Rights (IP-2, IP-3)                │  │
│  └────────────────────────────────────────────────────┘  │
│                                                           │
└─────────────────────────────────────────────────────────┘
              ▲                              ▲
              │                              │
    ┌─────────┴────────┐        ┌──────────┴─────────┐
    │  NAIOA Audits    │        │  UN-AIOEA MLA      │
    │  (CA-2, CA-7)    │        │  (International)   │
    └──────────────────┘        └────────────────────┘
```

---

## APPENDIX A – CONTROL FAMILY SUMMARY

| NIST Family | UNC-AI Applicability | Key Controls |
|-------------|---------------------|--------------|
| **AC** - Access Control | HIGH | AC-2, AC-3, AC-4, AC-6 |
| **AU** - Audit and Accountability | CRITICAL | AU-3, AU-9, AU-11, AU-12 |
| **CA** - Assessment, Authorization, and Monitoring | HIGH | CA-2, CA-7 |
| **CP** - Contingency Planning | MEDIUM | CP-9, CP-13 |
| **IA** - Identification and Authentication | HIGH | IA-7 |
| **IR** - Incident Response | CRITICAL | IR-4, IR-5, IR-6 |
| **PM** - Program Management | MEDIUM | PM-1, PM-2 |
| **RA** - Risk Assessment | HIGH | RA-1, RA-2, RA-3 |
| **SC** - System and Communications Protection | CRITICAL | SC-7, SC-8, SC-12, SC-13, SC-28 |
| **SI** - System and Information Integrity | CRITICAL | SI-4 |
| **SR** - Supply Chain Risk Management | HIGH | SR-1 through SR-12 |
| **Privacy** - Appendix J | HIGH | All privacy controls |

---

## APPENDIX B – ACRONYMS AND DEFINITIONS

| Acronym | Definition |
|---------|------------|
| AEAD | Authenticated Encryption with Associated Data |
| FIPS | Federal Information Processing Standards |
| GRC | Governance, Risk, and Compliance |
| MLA | Mutual Legal Assistance |
| NIST | National Institute of Standards and Technology |
| PDP | Policy Decision Point |
| PEP | Policy Enforcement Point |
| PIA | Privacy Impact Assessment |
| PII | Personally Identifiable Information |
| PKI | Public Key Infrastructure |
| PPRL | Privacy-Preserving Record Linkage |
| PQ | Post-Quantum |
| Q-RAC | Quantum-Resistant Audit Chain |
| RBAC | Role-Based Access Control |
| RCA | Root Cause Analysis |
| SBOM | Software Bill of Materials |
| SCRM | Supply Chain Risk Management |
| SDP | Software-Defined Perimeter |
| SMPC | Secure Multi-Party Computation |
| SSP | System Security Plan |
| ZTA | Zero Trust Architecture |

---

## APPENDIX C – IMPLEMENTATION TOOLS

### Recommended Open-Source Tools

| UNC-AI Requirement | NIST Control | Tool Recommendations |
|-------------------|--------------|---------------------|
| Q-RAC Logging | AU-9, AU-11 | Hyperledger Fabric, OpenTimestamps |
| Continuous Monitoring | SI-4 | Prometheus, Grafana, ELK Stack |
| Incident Response | IR-4, IR-6 | TheHive, MISP, Cortex |
| Cryptographic Operations | SC-12, SC-13 | OpenSSL 3.0+, liboqs (Open Quantum Safe) |
| Privacy Controls | DM-1, AR-2 | Differential Privacy libraries, PySyft |
| Supply Chain SBOM | SR-4 | SPDX Tools, CycloneDX, Syft |
| Zero Trust | AC-3, SC-7 | Open Policy Agent, Istio Service Mesh |

---

## DOCUMENT CONTROL

**Version History:**

| Version | Date | Changes | Author |
|---------|------|---------|--------|
| 1.0 | 2026-02-05 | Initial mapping release | UN-AIOEA Technical Standards |

**Review Cycle:** Annual  
**Next Review:** 2027-02-05

**Approval:**
- ☐ UN-AIOEA Director
- ☐ NIST AI RMF Lead
- ☐ ISO/IEC JTC 1/SC 42 Liaison

---

**END OF NIST CONTROL MAPPING**

**Status:** ✅ Comprehensive | ✅ Actionable | ✅ Auditor-Ready | ✅ Implementation-Focused

This mapping enables unified compliance with UNC-AI-2026 and NIST cybersecurity frameworks, reducing implementation burden and providing clear audit trails.
