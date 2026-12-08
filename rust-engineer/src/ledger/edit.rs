//! TSV defterinin yazma, gerçek komut yürütme ve geçmiş kayıtları.
//! Bağımlılıklar: Rust std ve Git. Yalnız güvenilen proje komutlarını çalıştırın.

use super::*;
use std::collections::BTreeMap;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

const HISTORY: &str = "ts\tid\tevent\tcommit\thash\tnote\tresult";
fn cell(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}
fn now() -> Result<String> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs().to_string())
}
fn head(root: &Path) -> Result<String> {
    let out = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(root).output().map_err(|e| e.to_string())?;
    if !out.status.success() { return Err("a Git commit is required".into()); }
    Ok(String::from_utf8(out.stdout).map_err(|e| e.to_string())?.trim().to_owned())
}
fn create_dir(root: &Path, rel: &str) -> Result<PathBuf> {
    let path = root.join(rel);
    match fs::create_dir(&path) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.to_string()),
    }
    let path = checked_path(root, rel)?;
    if !path.is_dir() { return Err("verification path is not a directory".into()); }
    Ok(path)
}
struct Lock(PathBuf);
impl Drop for Lock {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}
fn lock(root: &Path) -> Result<Lock> {
    let path = create_dir(root, "verify")?.join(".rust-engineer.lock");
    fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e| format!("ledger locked: {e}; remove stale lock only after checking no writer runs"))?;
    Ok(Lock(path))
}
fn write_rows(root: &Path, rows: &[Row]) -> Result<()> {
    let path = checked_path(root, "verify/ledger.tsv")?;
    let tmp = root.join("verify/.ledger.tmp");
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e| e.to_string())?;
    let result = (|| -> std::io::Result<()> {
        writeln!(file, "{HEADER}")?;
        for row in rows { writeln!(file, "{}", row.fields.join("\t"))?; }
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, &path)
    })();
    if result.is_err() { let _ = fs::remove_file(tmp); }
    result.map_err(|e| e.to_string())
}
pub(super) fn history(root: &Path, row: &Row, event: &str, note: &str) -> Result<()> {
    let path = checked_path(root, "verify/history.tsv")?;
    let mut file = fs::OpenOptions::new().append(true).open(path).map_err(|e| e.to_string())?;
    writeln!(file, "{}\t{}\t{}\t{}\t{}\t{}\t{}", now()?, row.field(0), event, head(root)?, row.field(11), cell(note), row.field(8)).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())
}
fn init(root: &Path) -> Result<()> {
    let _guard = lock(root)?;
    for (name, header) in [("ledger.tsv", HEADER), ("history.tsv", HISTORY)] {
        let path = root.join("verify").join(name);
        match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => { writeln!(f, "{header}").map_err(|e| e.to_string())?; f.sync_all().map_err(|e| e.to_string())?; }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => { checked_path(root, &format!("verify/{name}"))?; }
            Err(e) => return Err(e.to_string()),
        }
    }
    create_dir(root, "verify/red")?;
    println!("initialized verification ledger");
    Ok(())
}
fn flags(args: &[String], allowed: &[&str]) -> Result<BTreeMap<String, String>> {
    if args.len() % 2 != 0 { return Err("flags need values".into()); }
    let mut out = BTreeMap::new();
    for pair in args.chunks_exact(2) {
        if !allowed.contains(&pair[0].as_str()) || pair[1].trim().is_empty() || pair[1].contains(['\t','\r','\n','\0']) || out.insert(pair[0].clone(), pair[1].clone()).is_some() {
            return Err(format!("invalid or repeated option {}", pair[0]));
        }
    }
    Ok(out)
}
fn value<'a>(f: &'a BTreeMap<String,String>, key: &str) -> Result<&'a str> {
    f.get(key).map(String::as_str).ok_or_else(|| format!("missing {key}"))
}
fn valid_id(id: &str) -> bool {
    id.as_bytes().first().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn validate(root: &Path, row: &Row) -> Result<String> {
    if !valid_id(row.field(0)) || !KINDS.contains(&row.field(1)) || row.field(2).trim().chars().count() < 12 || row.field(3).split(',').any(|p| !safe_rel(p)) {
        return Err("invalid property id, kind, description or coverage".into());
    }
    if row.field(1) != "waived" && (!LEVELS.contains(&row.field(6)) || row.field(5).is_empty()) {
        return Err("invalid level or command".into());
    }
    hash_covers(root, row)
}
fn reset(row: &mut Row) {
    row.fields[8] = "unchecked".into();
    for field in &mut row.fields[9..12] { field.clear(); }
}
fn run(root: &Path, row: &mut Row) -> Result<bool> {
    if row.field(1) == "waived" { return Err("cannot run a waiver".into()); }
    let before = validate(root, row)?;
    let commit = head(root)?;
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let arg = if cfg!(windows) { "/C" } else { "-c" };
    println!("RUN {}", row.field(5));
    let out = Command::new(shell).args([arg, row.field(5)]).current_dir(root).env_remove("NODE_TEST_CONTEXT").output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    print!("{stdout}"); eprint!("{stderr}");
    let after = hash_covers(root, row)?;
    let fail = stdout.lines().chain(stderr.lines()).any(|line| {
        line.strip_prefix("FAIL").is_some_and(|s| s.starts_with(char::is_whitespace) && !s.trim().is_empty()) ||
        (row.field(6) == "exhaustive" && (line == "BOUNDED" || line.starts_with("BOUNDED ")))
    });
    let passed = out.status.success() && !fail && crate::evidence::passed(&format!("{stdout}\n{stderr}")) && before == after && head(root)? == commit;
    row.fields[8] = if passed { "holds" } else { "broken" }.into();
    row.fields[9] = now()?;
    row.fields[10] = commit;
    row.fields[11] = after;
    history(root, row, "run", &format!("exit {}", out.status))?;
    Ok(passed)
}
pub(super) fn dispatch(root: &Path, args: &[String]) -> Result<()> {
    let sub = args.first().map(String::as_str).ok_or("missing subcommand")?;
    if sub == "init" && args.len() == 1 { return init(root); }
    let _guard = lock(root)?;
    let mut rows = read_rows(root)?;
    if sub == "history" {
        if args.len() > 2 { return Err("history [ID]".into()); }
        let raw = fs::read_to_string(checked_path(root, "verify/history.tsv")?).map_err(|e| e.to_string())?;
        for line in raw.lines() {
            if args.len() == 1 || line.split('\t').nth(1) == Some(args[1].as_str()) || line == HISTORY { println!("{line}"); }
        }
        return Ok(());
    }
    if sub == "add" || sub == "waive" {
        let id = args.get(1).ok_or("missing property ID")?;
        if rows.iter().any(|row| row.field(0) == id) { return Err("duplicate property ID".into()); }
        let f = flags(&args[2..], if sub == "add" { &["--kind","--property","--covers","--command","--level"] } else { &["--covers","--why"] })?;
        let mut fields = vec![String::new();12];
        fields[0] = id.clone();
        fields[1] = if sub == "waive" { "waived" } else { value(&f,"--kind")? }.into();
        if sub == "add" && fields[1] == "waived" { return Err("use waive with a reason".into()); }
        fields[2] = value(&f, if sub == "waive" { "--why" } else { "--property" })?.into();
        fields[3] = value(&f,"--covers")?.into();
        if sub == "add" {
            fields[5] = value(&f,"--command")?.into();
            fields[6] = value(&f,"--level")?.into();
            fields[7] = format!("verify/red/{id}.txt");
        }
        fields[8] = if sub == "waive" { "waived" } else { "unchecked" }.into();
        let mut row = Row { fields };
        row.fields[4] = validate(root,&row)?;
        history(root,&row,sub,row.field(2))?;
        rows.push(row);
        return write_rows(root,&rows);
    }
    if sub == "mutate" {
        let id = args.get(1).ok_or("missing property ID")?;
        let f = flags(&args[2..], &["--file", "--find", "--replace", "--replace-red"])?;
        let row = rows.iter().find(|row| row.field(0) == id).ok_or("unknown property")?;
        let replace_red = match f.get("--replace-red").map(String::as_str) { None => false, Some("yes") => true, _ => return Err("--replace-red accepts yes".into()) };
        return super::mutation::measure(root, row, value(&f,"--file")?, value(&f,"--find")?, value(&f,"--replace")?, replace_red);
    }
    if sub == "run" {
        if args.len() > 2 { return Err("run [ID]".into()); }
        let mut count = 0;
        let mut failed = false;
        for row in &mut rows {
            if row.field(1) == "waived" || args.get(1).is_some_and(|id| id != row.field(0)) { continue; }
            count += 1;
            match run(root,row) {
                Ok(pass) => failed |= !pass,
                Err(e) => { row.fields[8] = "broken".into(); eprintln!("{e}"); failed = true; }
            }
        }
        if count == 0 { return Err("no matching property".into()); }
        write_rows(root,&rows)?;
        if failed { return Err("property check failed".into()); }
        return Ok(());
    }
    let id = args.get(1).ok_or("missing property ID")?;
    let index = rows.iter().position(|row| row.field(0) == id).ok_or("unknown property")?;
    let row = &mut rows[index];
    match sub {
        "sync" => {
            let f = flags(&args[2..], &["--note"])?;
            let note = value(&f,"--note")?;
            let hash = validate(root,row)?;
            if note.chars().count() < 12 || row.field(1) == "waived" || row.field(8) != "holds" || row.field(11) != hash { return Err("sync requires a current passing run and review note".into()); }
            row.fields[4] = hash;
            history(root,row,"sync",note)?;
        }
        "amend" => {
            let f = flags(&args[2..], &["--evidence","--property","--covers","--command","--level"])?;
            let evidence = value(&f,"--evidence")?;
            if evidence.chars().count() < 12 || f.len() < 2 || row.field(1) == "waived" { return Err("amend requires changed fields and evidence".into()); }
            for (key,i) in [("--property",2),("--covers",3),("--command",5),("--level",6)] {
                if let Some(s) = f.get(key) { row.fields[i] = s.clone(); }
            }
            row.fields[4] = validate(root,row)?;
            reset(row);
            history(root,row,"amend",evidence)?;
        }
        "retire" => {
            let f = flags(&args[2..], &["--why"])?;
            let why = value(&f,"--why")?;
            if why.chars().count() < 12 { return Err("retirement requires a reason".into()); }
            history(root,row,"retire",why)?;
            rows.remove(index);
        }
        _ => return Err("unknown ledger edit command".into()),
    }
    write_rows(root,&rows)
}
