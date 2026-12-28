use fs2::FileExt;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs::{File, OpenOptions}, io::{Read, Write, Seek, SeekFrom}, path::Path};

const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Serialize, Deserialize)]
pub struct Event {
    pub schema: String,
    pub sequence: u64,
    pub previous_hash: String,
    pub payload: Value,
    pub event_hash: String,
}

fn canonical<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    // serde_json's default map representation is ordered; preserve this contract in schema v1.
    serde_json::to_vec(value).map_err(|e| e.to_string())
}

fn event_hash(previous: &str, schema: &str, sequence: u64, payload: &Value) -> Result<String, String> {
    let mut body = serde_json::Map::new();
    body.insert("schema".into(), Value::String(schema.into()));
    body.insert("sequence".into(), Value::from(sequence));
    body.insert("previous_hash".into(), Value::String(previous.into()));
    body.insert("payload".into(), payload.clone());
    let mut bytes = hex_decode(previous)?;
    bytes.extend(canonical(&Value::Object(body))?);
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    if s.len() != 64 { return Err("previous hash must be 32-byte hex".into()); }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2], 16).map_err(|e| e.to_string())).collect()
}

pub fn append(path: &Path, payload: Value) -> Result<Event, String> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let mut file = OpenOptions::new().create(true).read(true).append(true).open(path).map_err(|e| e.to_string())?;
    file.lock_exclusive().map_err(|e| e.to_string())?;
    file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut existing = String::new(); file.read_to_string(&mut existing).map_err(|e| e.to_string())?;
    let mut previous = GENESIS.to_string(); let mut sequence = 1u64;
    for line in existing.lines() {
        let old: Event = serde_json::from_str(line).map_err(|e| format!("invalid existing event: {e}"))?;
        if old.sequence != sequence || old.previous_hash != previous { return Err("existing chain sequence/link mismatch".into()); }
        let expected = event_hash(&old.previous_hash, &old.schema, old.sequence, &old.payload)?;
        if old.event_hash != expected { return Err("existing event hash mismatch".into()); }
        previous = old.event_hash; sequence += 1;
    }
    let schema = "penguin49.rust-event/1.0";
    let hash = event_hash(&previous, schema, sequence, &payload)?;
    let event = Event { schema: schema.into(), sequence, previous_hash: previous, payload, event_hash: hash };
    let mut line = canonical(&event)?; line.push(b'\n');
    file.write_all(&line).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() { File::open(parent).and_then(|f| f.sync_all()).map_err(|e| e.to_string())?; }
    file.unlock().map_err(|e| e.to_string())?;
    Ok(event)
}

pub fn verify(path: &Path) -> Result<u64, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let mut text = String::new(); file.read_to_string(&mut text).map_err(|e| e.to_string())?;
    let mut previous = GENESIS.to_string(); let mut sequence = 1u64;
    for (index, line) in text.lines().enumerate() {
        let event: Event = serde_json::from_str(line).map_err(|e| format!("line {}: {e}", index + 1))?;
        if event.sequence != sequence || event.previous_hash != previous { return Err(format!("line {}: sequence/link mismatch", index + 1)); }
        let expected = event_hash(&event.previous_hash, &event.schema, event.sequence, &event.payload)?;
        if event.event_hash != expected { return Err(format!("line {}: hash mismatch", index + 1)); }
        previous = event.event_hash; sequence += 1;
    }
    Ok(sequence - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blake3_empty_vector() {
        assert_eq!(blake3::hash(b"").to_hex().as_str(),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262");
    }
    #[test]
    fn append_then_verify_and_detect_tamper() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("events.jsonl");
        let payload = serde_json::json!({"result":"NOT_RUN","event_type":"TEST"});
        let event = append(&path, payload).unwrap();
        assert_eq!(event.sequence, 1);
        assert_eq!(verify(&path).unwrap(), 1);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text = text.replace("NOT_RUN", "FAIL");
        std::fs::write(&path, text).unwrap();
        assert!(verify(&path).is_err());
    }
}
