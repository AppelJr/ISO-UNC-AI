use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::sync::atomic::{AtomicU64, Ordering};

static EVENT_COUNTER: AtomicU64 = AtomicU64::new(0);

pub const SCHEMA_VERSION: &str = "sea-de.event.v1";
pub const HASH_ALGORITHM: &str = "BLAKE3";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AccessDomain {
    PublicCatalog,
    PersonalOwner,
    Organization,
    ProtectedInfrastructure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentEvent {
    pub schema_version: String,
    pub event_id: String,
    pub timestamp_unix_ms: u128,
    pub action: String,
    pub subject_id: String,
    pub access_domain: AccessDomain,
    pub regulatory_profiles: Vec<String>,
    pub who: String,
    pub what: String,
    pub when: String,
    pub where_: String,
    pub why: String,
    pub how: String,
    pub authorization: AuthorizationEvidence,
    pub memory_loaded: Option<bool>,
    pub network_accessed: Option<bool>,
    pub files_changed: Option<bool>,
    pub result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationEvidence {
    pub reference: String,
    pub status: String,
    pub authority_boundary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScarRecord {
    pub schema_version: String,
    pub sequence: u64,
    pub previous_hash: Option<String>,
    pub hash_algorithm: String,
    pub hash: String,
    pub event: IncidentEvent,
}

#[derive(Serialize)]
struct HashInput<'a> {
    schema_version: &'a str,
    sequence: u64,
    previous_hash: &'a Option<String>,
    event: &'a IncidentEvent,
}

impl IncidentEvent {
    pub fn validate(&self) -> Result<(), String> {
        let required = [
            ("event_id", self.event_id.as_str()),
            ("action", self.action.as_str()),
            ("subject_id", self.subject_id.as_str()),
            ("who", self.who.as_str()),
            ("what", self.what.as_str()),
            ("when", self.when.as_str()),
            ("where", self.where_.as_str()),
            ("why", self.why.as_str()),
            ("how", self.how.as_str()),
            ("authorization.reference", self.authorization.reference.as_str()),
            ("authorization.status", self.authorization.status.as_str()),
            ("authorization.authority_boundary", self.authorization.authority_boundary.as_str()),
            ("result", self.result.as_str()),
        ];
        for (field, value) in required {
            if value.trim().is_empty() {
                return Err(format!("mandatory field is empty: {field}"));
            }
        }
        if self.schema_version != SCHEMA_VERSION {
            return Err("unsupported event schema_version".to_string());
        }
        Ok(())
    }
}

pub fn now_unix_ms() -> Result<u128, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .map_err(|e| format!("system clock is before Unix epoch: {e}"))
}

pub fn make_event(
    action: &str,
    subject_id: &str,
    domain: AccessDomain,
    who: &str,
    what: &str,
    where_: &str,
    why: &str,
    how: &str,
    authorization_ref: &str,
    regulatory_profiles: Vec<String>,
    result: &str,
) -> Result<IncidentEvent, String> {
    let timestamp = now_unix_ms()?;
    let event = IncidentEvent {
        schema_version: SCHEMA_VERSION.to_string(),
        event_id: format!("sea-de-{timestamp}-{}-{}", std::process::id(), EVENT_COUNTER.fetch_add(1, Ordering::Relaxed)),
        timestamp_unix_ms: timestamp,
        action: action.to_string(),
        subject_id: subject_id.to_string(),
        access_domain: domain,
        regulatory_profiles,
        who: who.to_string(),
        what: what.to_string(),
        when: timestamp.to_string(),
        where_: where_.to_string(),
        why: why.to_string(),
        how: how.to_string(),
        authorization: AuthorizationEvidence {
            reference: authorization_ref.to_string(),
            status: "LOCAL_OPERATOR_ASSERTION_UNVERIFIED".to_string(),
            authority_boundary: "iSH local session; no remote or federation authority".to_string(),
        },
        memory_loaded: None,
        network_accessed: None,
        files_changed: None,
        result: result.to_string(),
    };
    event.validate()?;
    Ok(event)
}

fn hash_record(sequence: u64, previous_hash: &Option<String>, event: &IncidentEvent) -> Result<String, String> {
    let input = HashInput {
        schema_version: SCHEMA_VERSION,
        sequence,
        previous_hash,
        event,
    };
    let bytes = serde_json::to_vec(&input).map_err(|e| format!("serialize SCAR hash input: {e}"))?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

struct WriterLock {
    path: PathBuf,
}
impl Drop for WriterLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn acquire_writer_lock(path: &Path) -> io::Result<WriterLock> {
    let lock_path = PathBuf::from(format!("{}.lock", path.display()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(&lock_path)?;
    Ok(WriterLock { path: lock_path })
}

pub fn append_event(path: &Path, event: &IncidentEvent) -> Result<ScarRecord, String> {
    event.validate()?;
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err("SCAR path must be a regular file, not a symlink or directory".to_string());
        }
    }
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("create SCAR parent directory: {e}"))?;
    let _lock = acquire_writer_lock(path).map_err(|e| format!("SCAR writer lock unavailable: {e}"))?;

    let existing = read_records(path)?;
    let mut expected_previous: Option<String> = None;
    for (index, record) in existing.iter().enumerate() {
        let expected_sequence = index as u64 + 1;
        if record.sequence != expected_sequence || record.previous_hash != expected_previous {
            return Err(format!("refusing append: existing SCAR chain discontinuity at sequence {}", record.sequence));
        }
        verify_record_hash(record)?;
        expected_previous = Some(record.hash.clone());
    }
    let previous = existing.last().cloned();
    let sequence = match previous.as_ref() {
        Some(record) => record.sequence.checked_add(1).ok_or_else(|| "SCAR sequence overflow".to_string())?,
        None => 1,
    };
    let previous_hash = previous.map(|r| r.hash);
    let hash = hash_record(sequence, &previous_hash, event)?;
    let record = ScarRecord {
        schema_version: SCHEMA_VERSION.to_string(),
        sequence,
        previous_hash,
        hash_algorithm: HASH_ALGORITHM.to_string(),
        hash,
        event: event.clone(),
    };
    let mut options = OpenOptions::new();
    options.create(true).append(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|e| format!("open SCAR ledger for append: {e}"))?;
    let mut bytes = serde_json::to_vec(&record).map_err(|e| format!("serialize SCAR record: {e}"))?;
    bytes.push(b'\n');
    file.write_all(&bytes).map_err(|e| format!("append SCAR record: {e}"))?;
    file.sync_all().map_err(|e| format!("fsync SCAR ledger: {e}"))?;
    File::open(parent)
        .and_then(|directory| directory.sync_all())
        .map_err(|e| format!("fsync SCAR parent directory: {e}"))?;
    Ok(record)
}

pub fn read_records(path: &Path) -> Result<Vec<ScarRecord>, String> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err("SCAR path must be a regular file, not a symlink or directory".to_string());
        }
    }
    if !path.exists() {
        return Ok(Vec::new());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|mut f| f.read_to_end(&mut bytes))
        .map_err(|e| format!("read SCAR ledger: {e}"))?;
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if !bytes.ends_with(b"\n") {
        return Err("SCAR ledger has an incomplete final line".to_string());
    }
    let text = std::str::from_utf8(&bytes).map_err(|e| format!("SCAR ledger is not UTF-8: {e}"))?;
    let mut records = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let record: ScarRecord = serde_json::from_str(line)
            .map_err(|e| format!("invalid SCAR JSON at line {}: {e}", index + 1))?;
        records.push(record);
    }
    Ok(records)
}

pub fn verify_record_hash(record: &ScarRecord) -> Result<(), String> {
    if record.schema_version != SCHEMA_VERSION || record.hash_algorithm != HASH_ALGORITHM {
        return Err(format!("unsupported SCAR schema or hash algorithm at sequence {}", record.sequence));
    }
    record.event.validate()?;
    let expected = hash_record(record.sequence, &record.previous_hash, &record.event)?;
    if expected != record.hash {
        return Err(format!("SCAR hash mismatch at sequence {}", record.sequence));
    }
    Ok(())
}

pub fn validator_executable() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("SEA_DE_VALIDATOR") {
        let candidate = PathBuf::from(path);
        if candidate.is_file() {
            return Ok(candidate);
        }
        return Err("SEA_DE_VALIDATOR does not identify a file".to_string());
    }
    let current = std::env::current_exe().map_err(|e| format!("resolve current executable: {e}"))?;
    let parent = current.parent().ok_or_else(|| "current executable has no parent directory".to_string())?;
    let candidate = parent.join(if cfg!(windows) { "sea-de-validator.exe" } else { "sea-de-validator" });
    if candidate.is_file() {
        Ok(candidate)
    } else {
        Err(format!("independent validator not found at {}; set SEA_DE_VALIDATOR", candidate.display()))
    }
}

pub fn parse_domain(value: &str) -> Result<AccessDomain, String> {
    match value {
        "public_catalog" => Ok(AccessDomain::PublicCatalog),
        "personal_owner" => Ok(AccessDomain::PersonalOwner),
        "organization" => Ok(AccessDomain::Organization),
        "protected_infrastructure" => Ok(AccessDomain::ProtectedInfrastructure),
        _ => Err("domain must be public_catalog, personal_owner, organization, or protected_infrastructure".to_string()),
    }
}
