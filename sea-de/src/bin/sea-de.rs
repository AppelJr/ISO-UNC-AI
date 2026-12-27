use sea_de::{append_event, make_event, parse_domain, validator_executable};
use std::env;
use std::io::{self, BufRead};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

struct Options {
    scar: PathBuf,
    subject: String,
    domain: String,
    who: String,
    what: String,
    where_: String,
    why: String,
    how: String,
    authorization_ref: String,
    profiles: Vec<String>,
    command: Vec<String>,
}

fn value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index).cloned().ok_or_else(|| format!("missing value for {flag}"))
}

fn parse() -> Result<Options, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("supervise") {
        return Err("usage: sea-de supervise --scar PATH --subject ID --domain DOMAIN --who WHO --what WHAT --where WHERE --why WHY --how HOW --authorization-ref REF [--regulatory-profiles A,B] -- COMMAND [ARGS...]".to_string());
    }
    let mut scar = None;
    let mut subject = None;
    let mut domain = None;
    let mut who = None;
    let mut what = None;
    let mut where_ = None;
    let mut why = None;
    let mut how = None;
    let mut authorization_ref = None;
    let mut profiles = Vec::new();
    let mut command = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--" => {
                command = args[i + 1..].to_vec();
                break;
            }
            "--scar" => scar = Some(PathBuf::from(value(&args, &mut i, "--scar")?)),
            "--subject" => subject = Some(value(&args, &mut i, "--subject")?),
            "--domain" => domain = Some(value(&args, &mut i, "--domain")?),
            "--who" => who = Some(value(&args, &mut i, "--who")?),
            "--what" => what = Some(value(&args, &mut i, "--what")?),
            "--where" => where_ = Some(value(&args, &mut i, "--where")?),
            "--why" => why = Some(value(&args, &mut i, "--why")?),
            "--how" => how = Some(value(&args, &mut i, "--how")?),
            "--authorization-ref" => authorization_ref = Some(value(&args, &mut i, "--authorization-ref")?),
            "--regulatory-profiles" => {
                profiles = value(&args, &mut i, "--regulatory-profiles")?
                    .split(',')
                    .filter(|v| !v.trim().is_empty())
                    .map(|v| v.trim().to_string())
                    .collect();
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }
    let options = Options {
        scar: scar.ok_or("missing --scar")?,
        subject: subject.ok_or("missing --subject")?,
        domain: domain.ok_or("missing --domain")?,
        who: who.ok_or("missing --who")?,
        what: what.ok_or("missing --what")?,
        where_: where_.ok_or("missing --where")?,
        why: why.ok_or("missing --why")?,
        how: how.ok_or("missing --how")?,
        authorization_ref: authorization_ref.ok_or("missing --authorization-ref")?,
        profiles,
        command,
    };
    if options.command.is_empty() {
        return Err("a command is required after --".to_string());
    }
    let domain = parse_domain(&options.domain)?;
    if domain != sea_de::AccessDomain::PersonalOwner {
        return Err("this iSH release permits execution only in personal_owner scope; organization and protected scopes require their own authorization integration".to_string());
    }
    Ok(options)
}

fn validator_call(validator: &std::path::Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new(validator).args(args).output()
        .map_err(|e| format!("execute independent validator: {e}"))?;
    if !output.status.success() {
        return Err(format!("independent validator rejected request: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("SEA_DE_BLOCKED: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let options = parse()?;
    let validator = validator_executable()?;
    let scar_text = options.scar.to_str().ok_or("SCAR path must be valid UTF-8")?;
    let subject_status = validator_call(&validator, &["subject-status", scar_text, &options.subject])?;
    if subject_status == "QUARANTINED" {
        return Err("subject is quarantined; execution denied".to_string());
    }
    if subject_status != "CLEAR" {
        return Err("independent validator returned an unknown subject state".to_string());
    }

    let start_event = make_event(
        "process_start_requested", &options.subject, parse_domain(&options.domain)?,
        &options.who, &options.what, &options.where_, &options.why, &options.how,
        &options.authorization_ref, options.profiles.clone(),
        "launch intent recorded and fsynced; local authorization remains unverified",
    )?;
    append_event(&options.scar, &start_event)?;

    let mut child = Command::new(&options.command[0])
        .args(&options.command[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("launch controlled child process: {e}"))?;
    println!("SUPERVISED pid={} subject={}", child.id(), options.subject);
    println!("Type 'quarantine' and press Enter to terminate this child and persist quarantine.");

    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            match line {
                Ok(value) => {
                    if tx.send(value).is_err() { break; }
                }
                Err(_) => break,
            }
        }
    });

    loop {
        if let Some(status) = child.try_wait().map_err(|e| format!("observe child process: {e}"))? {
            let result = format!("child exited with {status}");
            let event = make_event(
                "process_completed", &options.subject, parse_domain(&options.domain)?,
                &options.who, &options.what, &options.where_, &options.why, &options.how,
                &options.authorization_ref, options.profiles.clone(), &result,
            )?;
            append_event(&options.scar, &event)?;
            println!("PROCESS_COMPLETED status={status}; SCAR fsync complete");
            return Ok(());
        }
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(line) if line.trim() == "quarantine" => {
                child.kill().map_err(|e| format!("terminate controlled child: {e}"))?;
                let status = child.wait().map_err(|e| format!("reap controlled child: {e}"))?;
                let event = make_event(
                    "quarantine_enforced", &options.subject, parse_domain(&options.domain)?,
                    &options.who, "Quarantine requested; supervised child terminated",
                    &options.where_, &options.why,
                    "Supervisor killed and reaped the direct child process; independent validator checked prior ledger state",
                    &options.authorization_ref, options.profiles.clone(),
                    &format!("QUARANTINED; child exit status {status}"),
                )?;
                append_event(&options.scar, &event)?;
                println!("QUARANTINED subject={}; direct child terminated; SCAR fsync complete", options.subject);
                break;
            }
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let status = child.wait().map_err(|e| format!("wait for controlled child: {e}"))?;
                let event = make_event(
                    "process_completed", &options.subject, parse_domain(&options.domain)?,
                    &options.who, &options.what, &options.where_, &options.why, &options.how,
                    &options.authorization_ref, options.profiles.clone(), &format!("child exited with {status}"),
                )?;
                append_event(&options.scar, &event)?;
                println!("PROCESS_COMPLETED status={status}; SCAR fsync complete");
                return Ok(());
            }
        }
    }
    Ok(())
}
