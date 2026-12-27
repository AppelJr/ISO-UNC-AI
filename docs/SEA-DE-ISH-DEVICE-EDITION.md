# SEA-DE — iSH Device Edition Contract

**Status:** Initial implementation proposal on a feature branch. Not production-authorized.  
**Execution target:** iSH-managed direct child processes.  
**Future target:** Native iOS integration only after a separate platform design and device verification.

## Authority and access

Human owner remains the final authority. SEA-DE consumes local operator intent; it is not an authority issuer. The four access domains are public catalog, personal owner, organization, and protected infrastructure. A domain is a scope label, not an authority level. Authority escalation is a separate axis: (0) local device owner/operator for their own resources; (1) organization authority for its own infrastructure; (2) sector coordination among participating organizations; (3) national/federated emergency authority within explicit legal and participation scope; (4) extraordinary sovereign-federation authority for the explicitly defined participating federation. A higher level cannot control arbitrary external infrastructure. This release implements none of those higher-level authority mechanisms; executable process control is restricted to the personal-owner domain.

Regulatory profiles (for example, applicable privacy, education, health, consumer, and regional data-protection requirements) constrain processing and evidence handling. A profile never grants identity, ownership, or authority. Applicability must be established by the governing policy system; this crate does not make legal applicability determinations.

## Quarantine: subject-not-judge

The supervisor terminates the direct child it launched when the operator enters the quarantine command. It records the quarantine event in SCAR. Subsequent launches for that subject are denied after the separate validator reports the subject as quarantined. There is no self-release path or unquarantine command in this release.

The validator is a separate executable process and is invoked before a subject starts. It checks ledger sequence, predecessor hashes, BLAKE3 record hashes, mandatory 5W1H fields, and quarantine state. The validator and writer currently share the Rust library's record/hash implementation; process separation must not be misrepresented as independent implementation or third-party assurance.

## Incident and SCAR contract

Each event requires who, what, when, where, why, and how; authorization reference and status; subject and access domain; regulatory profile labels; memory/network/file-change indicators; and a result. Missing mandatory text fields reject the event.

SCAR records use BLAKE3 and predecessor chaining. Appends use an exclusive writer lock, append mode, file `sync_all`, and parent-directory `sync_all`. The event's memory/network/file-change indicators are null when this runtime cannot observe them; null means unknown, never false. These are durability measures, not immutable/WORM guarantees or rollback resistance. The ledger contains no prompts, credentials, or model outputs by design.

## Fail-closed boundaries

- Keycloak is not configured or connected. Local authorization is explicitly recorded as unverified operator assertion. No remote or protected-infrastructure authority is exposed.
- TPM/Secure Enclave attestation is UNSUPPORTED in iSH; this release emits no hardware-attestation evidence.
- No global or federation shutdown operation exists.
- Only a direct child process launched by this supervisor is controlled. Descendant process groups and unrelated processes are not claimed as contained.
- Quarantine does not power off a device or stop certified life-safety systems.
- No recovery/unquarantine path is provided; that requires a separately authorized design.

## Integration map

- Sovereignty-AI-Gate remains the identity/authorization source.
- Sovereignty One Core remains the device-state/continuity source.
- Risk Engine remains the policy and independent-verification authority.
- SCAR remains the evidence ledger.
- Human owner retains final authority.

SEA-DE is a bounded consumer and must not create a competing authority system.


## iSH threat-model limitation

iSH provides a real subprocess boundary for exercising a supervisor against a child process. It does not, by itself, establish a hostile-code security boundary between two processes running under the same iSH UID. A hostile same-UID child may be able to signal the supervisor or alter files accessible to that UID. This implementation therefore demonstrates observable direct-child termination and a separate validator process; it does not claim tamper-proof quarantine against a malicious same-UID subject. A stronger release requires OS-enforced UID/capability separation or a native platform sandbox, plus independent device testing. Descendant process trees are not terminated by this release.
