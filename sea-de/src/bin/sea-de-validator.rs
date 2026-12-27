use sea_de::{read_records, verify_record_hash};
use std::env;
use std::path::Path;

fn verify(path: &Path) -> Result<Vec<sea_de::ScarRecord>, String> {
    let records = read_records(path)?;
    let mut previous: Option<String> = None;
    for (index, record) in records.iter().enumerate() {
        let expected_sequence = index as u64 + 1;
        if record.sequence != expected_sequence {
            return Err(format!("SCAR sequence discontinuity: expected {expected_sequence}, got {}", record.sequence));
        }
        if record.previous_hash != previous {
            return Err(format!("SCAR predecessor mismatch at sequence {}", record.sequence));
        }
        verify_record_hash(record)?;
        previous = Some(record.hash.clone());
    }
    Ok(records)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let result = match args.get(1).map(String::as_str) {
        Some("verify-scar") if args.len() == 3 => verify(Path::new(&args[2])).map(|records| {
            println!("VALID records={} algorithm=BLAKE3", records.len());
        }),
        Some("subject-status") if args.len() == 4 => {
            let path = Path::new(&args[2]);
            let subject = &args[3];
            verify(path).map(|records| {
                let quarantined = records.iter().any(|r| {
                    r.event.subject_id == *subject && r.event.action == "quarantine_enforced"
                });
                println!("{}", if quarantined { "QUARANTINED" } else { "CLEAR" });
            })
        }
        _ => Err("usage: sea-de-validator verify-scar PATH | subject-status PATH SUBJECT_ID".to_string()),
    };
    if let Err(error) = result {
        eprintln!("VALIDATION_FAIL: {error}");
        std::process::exit(2);
    }
}
