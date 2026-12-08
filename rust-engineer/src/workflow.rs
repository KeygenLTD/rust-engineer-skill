//! Rust proje yaşam döngüsü: kabul kriterleri, karar günlüğü, zaman, denetim ve görsel kanıt.
//! Bağımlılıklar: std, Git; görsel kanıt için kullanıcı tarafından kurulan Chromium.
use std::{fs,io::Write,path::{Path,PathBuf},process::{Command,Stdio},thread,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
type Result<T> = std::result::Result<T,String>;

fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs())
}
fn text(s: &str) -> Result<&str> {
    if s.trim().is_empty() || s.contains(['\t','\r','\n','\0']) { return Err("expected nonempty single-line text".into()); }
    Ok(s)
}
fn id(s: &str) -> Result<&str> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') { return Err("ID must be lowercase letters, digits or hyphens".into()); }
    Ok(s)
}
fn directory(path: &Path) -> Result<()> {
    match fs::create_dir(path) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.to_string()),
    }
    let m = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !m.is_dir() || m.file_type().is_symlink() { return Err("unsafe state directory".into()); }
    Ok(())
}
fn create(path: &Path, body: &[u8]) -> Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| format!("{}: {e}",path.display()))?;
    f.write_all(body).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())
}
fn read(path: &Path) -> Result<String> {
    if !fs::symlink_metadata(path).map_err(|e| e.to_string())?.file_type().is_file() { return Err("unsafe state file".into()); }
    fs::read_to_string(path).map_err(|e| e.to_string())
}
fn git(root: &Path, args: &[&str]) -> Result<String> {
    crate::capture(root,"git",args).map(|s| s.trim_end().to_owned())
}
fn root_and_state(cwd: &Path) -> Result<(PathBuf,PathBuf)> {
    let root = PathBuf::from(git(cwd,&["rev-parse","--show-toplevel"])?);
    let dir = PathBuf::from(git(cwd,&["rev-parse","--absolute-git-dir"])?).join("rust-engineer");
    directory(&dir)?;
    Ok((root,dir))
}
struct Lock(PathBuf);
impl Drop for Lock { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }
fn lock(dir: &Path) -> Result<Lock> {
    // The lock lives outside the run directory so archival never releases it early.
    let path = dir.with_extension("lock");
    if dir.join("lock").exists() { return Err("older workflow lock exists; check the previous process before removing it".into()); }
    create(&path,b"locked\n")?;
    Ok(Lock(path))
}
fn active(dir: &Path) -> Result<String> { read(&dir.join("brief.txt")) }
fn deadline(dir: &Path) -> Result<Option<u64>> {
    let p = dir.join("deadline");
    if !p.exists() { return Ok(None); }
    Ok(Some(read(&p)?.trim().parse::<u64>().map_err(|_| "invalid deadline")?))
}
fn budget(dir: &Path) -> Result<Duration> {
    let secs = match deadline(dir)? {
        Some(end) => end.saturating_sub(now()?).min(1800),
        None => 1800,
    };
    if secs == 0 { return Err("deadline expired".into()); }
    Ok(Duration::from_secs(secs))
}
fn number(s: &str, max: u64) -> Result<u64> {
    let n = s.parse::<u64>().map_err(|_| "expected positive integer")?;
    if n == 0 || n > max { return Err(format!("number must be between 1 and {max}")); }
    Ok(n)
}

// Real foreground subprocesses. Output is captured in separate regular files to avoid pipe deadlocks.
// Unix process groups allow cancellation of descendants that stay in the same process group.
fn execute(root: &Path, dir: &Path, label: &str, argv: &[String], limit: Duration) -> Result<PathBuf> {
    let tool = argv.first().ok_or("missing executable")?;
    if tool.starts_with('-') { return Err("invalid executable".into()); }
    let log = dir.join(format!("{label}-{}-{}",now()?,SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos()));
    directory(&log)?;
    let stdout = fs::OpenOptions::new().create_new(true).write(true).open(log.join("stdout.txt")).map_err(|e| e.to_string())?;
    let stderr = fs::OpenOptions::new().create_new(true).write(true).open(log.join("stderr.txt")).map_err(|e| e.to_string())?;
    let mut command = Command::new(tool);
    command.args(&argv[1..]).current_dir(root).stdin(Stdio::null()).stdout(stdout).stderr(stderr);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().map_err(|e| format!("cannot execute {tool}: {e}"))?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            create(&log.join("exit.txt"),status.to_string().as_bytes())?;
            println!("{label}: {status}; logs {}",log.display());
            if !status.success() { return Err(format!("{label} failed")); }
            return Ok(log);
        }
        if start.elapsed() >= limit {
            #[cfg(unix)]
            {
                let _ = Command::new("kill").args(["-KILL","--",&format!("-{}",child.id())]).status();
            }
            let _ = child.kill();
            let _ = child.wait();
            create(&log.join("exit.txt"),b"timeout")?;
            return Err(format!("{label} timed out; logs {}",log.display()));
        }
        thread::sleep(Duration::from_millis(50));
    }
}
fn after_dash(args: &[String], index: usize) -> Result<&[String]> {
    if args.get(index).map(String::as_str) != Some("--") || args.len() <= index+1 { return Err("expected -- PROGRAM ARGS...".into()); }
    Ok(&args[index+1..])
}
fn requirements(dir: &Path) -> Result<Vec<(String,Vec<String>)>> {
    let mut rows = Vec::new();
    let req = dir.join("requirements");
    for entry in fs::read_dir(&req).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().into_string().map_err(|_| "invalid requirement filename")?;
        let key = name.strip_suffix(".tsv").ok_or("unexpected requirement file")?;
        id(key)?;
        let data = read(&entry.path())?;
        let fields: Vec<String> = data.trim_end_matches('\n').split('\t').map(str::to_owned).collect();
        if fields.len() < 2 || fields.iter().any(|v| text(v).is_err()) { return Err("invalid requirement".into()); }
        rows.push((key.to_owned(),fields));
    }
    rows.sort_by(|a,b| a.0.cmp(&b.0));
    Ok(rows)
}
fn project(root: &Path,dir: &Path,args: &[String]) -> Result<()> {
    match args.get(1).map(String::as_str) {
        Some("start") if args.len()==3 => {
            if !root.join("Cargo.toml").is_file() { return Err("start from the Git/Cargo workspace root".into()); }
            let brief = text(&args[2])?;
            directory(&dir.join("requirements"))?;
            directory(&dir.join("logs"))?;
            create(&dir.join("brief.txt"),brief.as_bytes())?;
            println!("Project started: {brief}");
        }
        Some("archive") if args.len()==2 => {
            active(dir)?;
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
            let archive = dir.with_file_name(format!("rust-engineer-archive-{stamp}"));
            if archive.exists() { return Err("archive already exists".into()); }
            fs::rename(dir, &archive).map_err(|e| e.to_string())?;
            println!("Archived: {}", archive.display());
        }
        Some("require") if args.len()>=6 => {
            active(dir)?;
            let key = id(&args[2])?;
            let description = text(&args[3])?;
            let command = after_dash(args,4)?;
            for arg in command { text(arg)?; }
            let record = format!("{description}\t{}\n",command.join("\t"));
            create(&dir.join("requirements").join(format!("{key}.tsv")),record.as_bytes())?;
        }
        Some("status") if args.len()==2 => {
            println!("Brief: {}",active(dir)?);
            for (key,fields) in requirements(dir)? { println!("{key}: {}",fields[0]); }
            println!("Commit: {}",git(root,&["rev-parse","HEAD"])?);
            println!("Local state: {}",dir.display());
        }
        Some("finish") if args.len()==2 => {
            let brief = active(dir)?;
            let commit = crate::git_head(root)?;
            let rows = requirements(dir)?;
            if rows.is_empty() { return Err("no acceptance criteria".into()); }
            crate::ledger::release_gate(root)?;
            let mut report = format!("# Acceptance report\n\nCommit: {commit}\n\nBrief: {brief}\n\n");
            for (key,fields) in rows {
                let log = execute(root,&dir.join("logs"),&key,&fields[1..],budget(dir)?)?;
                let observed = format!("{}\n{}", read(&log.join("stdout.txt"))?, read(&log.join("stderr.txt"))?);
                if !crate::evidence::passed(&observed) { return Err(format!("acceptance {key} emitted no positive test evidence")); }
                report.push_str(&format!("- PASS {key}: {} (logs: {})\n",fields[0],log.display()));
            }
            crate::check(root)?;
            if crate::git_head(root)? != commit { return Err("candidate changed during acceptance checks".into()); }
            crate::ledger::release_gate(root)?;
            report.push_str("\nAcceptance checks and recorded ledger passed. Not deployment, release-tool, or independent-review certification.\n");
            let output=dir.join(format!("finish-{commit}-{}.md",SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos()));
            create(&output,report.as_bytes())?;
            println!("{report}\nSaved: {}",output.display());
        }
        _ => return Err("project start BRIEF | require ID DESCRIPTION -- PROGRAM ARGS... | status | finish | archive".into()),
    }
    Ok(())
}
fn clock(dir:&Path,args:&[String]) -> Result<()> {
    let file=dir.join("deadline");
    match args.get(1).map(String::as_str) {
        Some("set") if args.len()==3 => {
            let end=now()?.checked_add(number(&args[2],604800)?).ok_or("deadline overflow")?;
            create(&file,end.to_string().as_bytes())?;
            println!("Deadline Unix seconds: {end}");
        }
        Some("status") if args.len()==2 => match deadline(dir)? {
            Some(end)=>println!("Seconds remaining: {}",end.saturating_sub(now()?)),
            None=>println!("No deadline"),
        },
        Some("clear") if args.len()==2 => {
            if file.exists() { read(&file)?; fs::remove_file(file).map_err(|e| e.to_string())?; }
        }
        _ => return Err("clock set SECONDS | status | clear".into()),
    }
    Ok(())
}
pub fn dispatch(cwd:&Path,args:&[String])->Result<()> {
    let (root,dir)=root_and_state(cwd)?;
    let _guard=lock(&dir)?;
    match args[0].as_str() {
        "project"=>project(&root,&dir,args),
        "clock"=>clock(&dir,args),
        "log" if args.len()==4=>{
            active(&dir)?;
            let line=format!("{}\t{}\t{}\t{}\n",now()?,text(&args[1])?,text(&args[2])?,text(&args[3])?);
            let p=dir.join("decisions.tsv");
            if p.exists(){read(&p)?;}
            let mut f=fs::OpenOptions::new().create(true).append(true).open(p).map_err(|e|e.to_string())?;
            f.write_all(line.as_bytes()).map_err(|e|e.to_string())?;
            f.sync_all().map_err(|e|e.to_string())
        }
        "review"=>{
            active(&dir)?;
            let argv=after_dash(args,1)?;
            let log=execute(&root,&dir.join("logs"),"review",argv,budget(&dir)?)?;
            let findings=read(&log.join("stdout.txt"))?;
            if findings.trim().is_empty(){return Err("reviewer produced no findings".into());}
            println!("{findings}\nReview output recorded; independence and verdict require human/agent inspection.");
            Ok(())
        }
        "watchdog"=>{
            active(&dir)?;
            let interval=number(args.get(1).ok_or("missing interval seconds")?,3600)?;
            let argv=after_dash(args,2)?;
            let end=deadline(&dir)?.ok_or("watchdog requires a deadline")?;
            if end<=now()? {return Err("deadline expired".into());}
            loop {
                let remaining=end.saturating_sub(now()?);
                if remaining==0 {break;}
                execute(&root,&dir.join("logs"),"watchdog",argv,Duration::from_secs(remaining.min(1800)))?;
                let remaining=end.saturating_sub(now()?);
                if remaining==0 {break;}
                thread::sleep(Duration::from_secs(interval.min(remaining)));
            }
            println!("Watchdog reached deadline.");
            Ok(())
        }
        "shots" if args.len()==5=>{
            active(&dir)?;
            let screenshot = screenshot(&root, &dir, &args[1], &args[2], number(&args[3],7680)?, number(&args[4],7680)?)?;
            println!("Screenshot saved: {} (visual inspection required)",screenshot.display());
            Ok(())
        }
        "matrix" if args.len()>=4=>{
            active(&dir)?;
            if args.len()>15 { return Err("at most 12 viewport sizes per matrix".into()); }
            let mut sizes = Vec::new();
            for size in &args[3..] {
                let (w,h)=size.split_once('x').ok_or("viewport must be WIDTHxHEIGHT")?;
                let pair=(number(w,7680)?,number(h,7680)?);
                if sizes.contains(&pair) { return Err("duplicate viewport".into()); }
                sizes.push(pair);
            }
            let mut gallery=String::from("# Browser evidence\n\nActual screenshots; visual inspection is still required.\n");
            for (width,height) in sizes {
                let image=screenshot(&root,&dir,&args[1],&args[2],width,height)?;
                let name=image.file_name().and_then(|s|s.to_str()).ok_or("invalid screenshot name")?;
                gallery.push_str(&format!("\n## {width} x {height}\n\n![{width} x {height}]({name})\n"));
            }
            let out=dir.join("logs").join(format!("matrix-{}.md",stamp()?));
            create(&out,gallery.as_bytes())?;
            println!("Gallery: {}",out.display());
            Ok(())
        }
        "panel" => panel(&root,&dir,args),
        "repair" => repair(&root,&dir,args),
        "compare" => compare(&root,&dir,args),
        _=>Err("invalid workflow command; run --help".into()),
    }
}

fn stamp() -> Result<u128> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos())
}
struct BrowserProfile(PathBuf);
impl Drop for BrowserProfile {
    fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); }
}
fn screenshot(root:&Path,dir:&Path,url:&str,browser:&str,width:u64,height:u64)->Result<PathBuf> {
    if !(url.starts_with("https://")||url.starts_with("http://")) {return Err("HTTP(S) URL required".into());}
    let limit=budget(dir)?;
    let profile=BrowserProfile(crate::output_dir()?);
    let screenshot=dir.join("logs").join(format!("shot-{}-{}x{}.png",stamp()?,width,height));
    let argv=vec![browser.to_owned(),"--headless".into(),"--disable-gpu".into(),"--mute-audio".into(),format!("--user-data-dir={}",profile.0.display()),format!("--window-size={width},{height}"),format!("--screenshot={}",screenshot.display()),url.to_owned()];
    execute(root,&dir.join("logs"),"screenshot",&argv,limit)?;
    let image=fs::read(&screenshot).map_err(|e|e.to_string())?;
    if !image.starts_with(b"\x89PNG\r\n\x1a\n")||image.len()<24{return Err("browser did not create a PNG".into());}
    let actual_w=u32::from_be_bytes(image[16..20].try_into().map_err(|_|"PNG width")?);
    let actual_h=u32::from_be_bytes(image[20..24].try_into().map_err(|_|"PNG height")?);
    if u64::from(actual_w)!=width || u64::from(actual_h)!=height {return Err("screenshot dimensions differ".into());}
    Ok(screenshot)
}

// Compare pre-existing clean Git worktrees. No branch is merged, overwritten, or created.
// The same real acceptance command list is run for each candidate.
// Read-only reviewer panel on a clean committed tree. The commands are trusted, not sandboxed.
fn panel(root: &Path, dir: &Path, args: &[String]) -> Result<()> {
    active(dir)?;
    let argv = after_dash(args, 1)?;
    let reviewers: Vec<_> = argv.split(|v| v == ":::").collect();
    if reviewers.len() < 2 || reviewers.len() > 8 || reviewers.iter().any(|r| r.is_empty()) {
        return Err("panel requires 2 to 8 commands separated by :::".into());
    }
    let commit = crate::git_head(root)?;
    let mut report = format!("# Reviewer panel\n\nCommit: {commit}\n\nReview outputs are untrusted; independence and conclusions require inspection.\n");
    let mut failed = false;
    for (i, reviewer) in reviewers.iter().enumerate() {
        let label = format!("reviewer-{}", i + 1);
        match execute(root, &dir.join("logs"), &label, reviewer, budget(dir)?) {
            Ok(log) => {
                let body = read(&log.join("stdout.txt"))?;
                if body.trim().is_empty() { failed = true; report.push_str(&format!("\n{label}: empty output\n")); }
                else { report.push_str(&format!("\n## {label}\n\n{body}\n\nLogs: {}\n", log.display())); }
            }
            Err(e) => { failed = true; report.push_str(&format!("\n{label}: {e}\n")); }
        }
        if crate::git_head(root).as_deref() != Ok(commit.as_str()) {
            return Err("reviewer modified the candidate; panel blocked".into());
        }
    }
    let output = dir.join("logs").join(format!("panel-{}.md", stamp()?));
    create(&output, report.as_bytes())?;
    println!("{report}\nSaved: {}", output.display());
    if failed { return Err("one or more reviewers failed".into()); }
    Ok(())
}

// Bounded, opt-in repair loop. The selected external tool receives the failed check log directory.
// It may edit the workspace, but must not change HEAD or the registered acceptance commands.
// No automatic commit, push, or deployment.
fn repair(root: &Path, dir: &Path, args: &[String]) -> Result<()> {
    active(dir)?;
    let attempts = number(args.get(1).ok_or("missing attempts")?, 10)?;
    let argv = after_dash(args, 2)?;
    let rows = requirements(dir)?;
    if rows.is_empty() { return Err("no acceptance criteria".into()); }
    let commit = crate::git_head(root)?;
    let session = dir.join("logs").join(format!("repair-{}", stamp()?));
    directory(&session)?;
    for round in 0..=attempts {
        if git(root, &["rev-parse", "HEAD"])? != commit {
            return Err("repair changed HEAD; review manually".into());
        }
        let logs = session.join(format!("round-{round}"));
        directory(&logs)?;
        let mut failures = 0;
        for (key, fields) in &rows {
            match execute(root, &logs, key, &fields[1..], budget(dir)?) {
                Ok(log) => {
                    let stdout = read(&log.join("stdout.txt"))?;
                    let stderr = read(&log.join("stderr.txt"))?;
                    if !crate::evidence::passed(&format!("{stdout}\n{stderr}")) {
                        failures += 1;
                        println!("BLOCKED {key}: no positive test evidence");
                    }
                }
                Err(_) => failures += 1,
            }
        }
        if requirements(dir)? != rows || git(root, &["rev-parse", "HEAD"])? != commit {
            return Err("acceptance criteria or commit changed during repair".into());
        }
        if failures == 0 {
            crate::check(root)?;
            if requirements(dir)? != rows || git(root, &["rev-parse", "HEAD"])? != commit {
                return Err("candidate changed during final check".into());
            }
            println!("Acceptance and Cargo checks passed after {round} repair attempts. Changes remain uncommitted; regenerate property evidence and run finish/release separately.");
            return Ok(());
        }
        if round == attempts { return Err(format!("repair budget exhausted; logs {}", session.display())); }
        // The command receives one absolute path, not a shell-expanded prompt.
        let mut command = argv.to_vec();
        command.push(logs.to_str().ok_or("non-UTF-8 repair log path")?.to_owned());
        execute(root, &session, "repair-agent", &command, budget(dir)?)?;
    }
    Err("repair exhausted".into())
}

fn compare(root:&Path,dir:&Path,args:&[String])->Result<()> {
    active(dir)?;
    let mut pairs=args[1..].chunks_exact(2);
    if !pairs.remainder().is_empty() || pairs.len()<2 || pairs.len()>8 { return Err("compare LABEL PATH LABEL PATH [LABEL PATH...] (2 to 8 candidates)".into()); }
    let rows=requirements(dir)?;
    if rows.is_empty() {return Err("no acceptance criteria".into());}
    let common=git(root,&["rev-parse","--path-format=absolute","--git-common-dir"])?;
    let root=root.canonicalize().map_err(|e|e.to_string())?;
    let mut candidates=Vec::new();
    for pair in &mut pairs {
        let label=id(&pair[0])?.to_owned();
        let path=root.join(&pair[1]).canonicalize().map_err(|e|e.to_string())?;
        if path==root || candidates.iter().any(|(l,p,_)|l==&label||p==&path) {return Err("candidates must be distinct worktrees outside the primary working directory".into());}
        if PathBuf::from(git(&path,&["rev-parse","--show-toplevel"])?).canonicalize().map_err(|e|e.to_string())?!=path || git(&path,&["rev-parse","--path-format=absolute","--git-common-dir"])?!=common {return Err("candidate must be a worktree of the same repository".into());}
        let commit=crate::git_head(&path)?;
        candidates.push((label,path,commit));
    }
    let mut report=String::from("# Candidate comparison\n\nIdentical acceptance commands; no automatic winner, merge, or independent model judgment.\n");
    let mut failed=false;
    for (label,path,commit) in candidates {
        report.push_str(&format!("\n## {label} — {commit}\n"));
        for (key,fields) in &rows {
            let result=execute(&path,&dir.join("logs"),&format!("{label}-{key}"),&fields[1..],budget(dir)?);
            match result {
                Ok(log)=>{
                    let observed = format!("{}\n{}", read(&log.join("stdout.txt"))?, read(&log.join("stderr.txt"))?);
                    if crate::evidence::passed(&observed) { report.push_str(&format!("- PASS {key}: {} (logs: {})\n",fields[0],log.display())); }
                    else { failed=true; report.push_str(&format!("- FAIL {key}: no positive test evidence\n")); }
                },
                Err(error)=>{failed=true;report.push_str(&format!("- FAIL {key}: {error}\n"));}
            }
        }
        if crate::git_head(&path).as_deref()!=Ok(commit.as_str()) { failed=true;report.push_str("- BLOCKED: candidate changed during checks\n"); }
    }
    let out=dir.join("logs").join(format!("compare-{}.md",stamp()?));
    create(&out,report.as_bytes())?;
    println!("{report}\nSaved: {}",out.display());
    if failed {return Err("at least one candidate failed acceptance".into());}
    Ok(())
}
