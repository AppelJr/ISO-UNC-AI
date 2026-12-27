use sea_de::{append_event, make_event, parse_domain, AccessDomain};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_path() -> PathBuf {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("sea-de-contract-{nonce}.jsonl"))
}

fn event(action: &str, subject: &str) -> sea_de::IncidentEvent {
    make_event(
        action, subject, AccessDomain::PersonalOwner,
        "test-operator", "exercise SEA-DE contract", "test environment",
        "contract verification", "automated integration test",
        "TEST-ONLY-UNVERIFIED", vec!["test-profile".to_string()], "test result",
    ).unwrap()
}

#[test]
fn validator_accepts_hash_chained_records_and_reports_subject_state() {
    let path = temp_path();
    append_event(&path, &event("quarantine_enforced", "subject-a")).unwrap();
    append_event(&path, &event("observation", "subject-b")).unwrap();

    let validator = env!("CARGO_BIN_EXE_sea-de-validator");
    let verify = Command::new(validator).args(["verify-scar", path.to_str().unwrap()]).output().unwrap();
    assert!(verify.status.success(), "{}", String::from_utf8_lossy(&verify.stderr));
    assert!(String::from_utf8_lossy(&verify.stdout).contains("VALID records=2"));

    let status = Command::new(validator).args(["subject-status", path.to_str().unwrap(), "subject-a"]).output().unwrap();
    assert!(status.status.success());
    assert_eq!(String::from_utf8_lossy(&status.stdout).trim(), "QUARANTINED");

    let clear = Command::new(validator).args(["subject-status", path.to_str().unwrap(), "subject-b"]).output().unwrap();
    assert!(clear.status.success());
    assert_eq!(String::from_utf8_lossy(&clear.stdout).trim(), "CLEAR");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn validator_rejects_tampered_record() {
    let path = temp_path();
    append_event(&path, &event("observation", "subject-c")).unwrap();
    let mut text = std::fs::read_to_string(&path).unwrap();
    text = text.replace("test-operator", "forged-operator");
    std::fs::write(&path, text).unwrap();

    let validator = env!("CARGO_BIN_EXE_sea-de-validator");
    let result = Command::new(validator).args(["verify-scar", path.to_str().unwrap()]).output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("hash mismatch"));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn mandatory_5w1h_fields_fail_closed() {
    let mut incident = event("observation", "subject-d");
    incident.why.clear();
    assert!(incident.validate().unwrap_err().contains("why"));
}

#[test]
fn access_domains_are_exact_and_regulatory_profiles_are_not_authority() {
    assert_eq!(parse_domain("personal_owner").unwrap() as u8, AccessDomain::PersonalOwner as u8);
    assert!(parse_domain("global_authority").is_err());
}

#[test]
fn supervisor_terminates_child_and_quarantine_blocks_restart() {
    let path = temp_path();
    let binary = env!("CARGO_BIN_EXE_sea-de");
    let mut process = Command::new(binary)
        .args([
            "supervise", "--scar", path.to_str().unwrap(),
            "--subject", "supervised-subject",
            "--domain", "personal_owner",
            "--who", "integration-test-operator",
            "--what", "exercise supervised child",
            "--where", "CI process sandbox",
            "--why", "verify direct-child quarantine",
            "--how", "send quarantine command over supervisor stdin",
            "--authorization-ref", "TEST-ONLY-UNVERIFIED",
            "--", "/bin/sleep", "30",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process.stdin.take().unwrap().write_all(b"quarantine\n").unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("QUARANTINED"));

    let blocked = Command::new(binary)
        .args([
            "supervise", "--scar", path.to_str().unwrap(),
            "--subject", "supervised-subject",
            "--domain", "personal_owner",
            "--who", "integration-test-operator",
            "--what", "attempt restart",
            "--where", "CI process sandbox",
            "--why", "verify quarantine latch",
            "--how", "invoke supervisor after quarantine",
            "--authorization-ref", "TEST-ONLY-UNVERIFIED",
            "--", "/bin/true",
        ])
        .output()
        .unwrap();
    assert_eq!(blocked.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("subject is quarantined"));
    std::fs::remove_file(path).unwrap();
}
