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
    let path = dir.join("lock");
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
        _ => return Err("project start BRIEF | require ID DESCRIPTION -- PROGRAM ARGS... | status | finish".into()),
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
            let url=&args[1];
            if !(url.starts_with("https://")||url.starts_with("http://")) {return Err("HTTP(S) URL required".into());}
            let width=number(&args[3],7680)?;
            let height=number(&args[4],7680)?;
            let profile=crate::output_dir()?;
            let screenshot=dir.join("logs").join(format!("shot-{}-{}x{}.png",SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos(),width,height));
            let argv=vec![args[2].clone(),"--headless".into(),"--disable-gpu".into(),"--mute-audio".into(),format!("--user-data-dir={}",profile.display()),format!("--window-size={width},{height}"),format!("--screenshot={}",screenshot.display()),url.clone()];
            let result=execute(&root,&dir.join("logs"),"screenshot",&argv,budget(&dir)?);
            let _=fs::remove_dir_all(profile);
            result?;
            let image=fs::read(&screenshot).map_err(|e|e.to_string())?;
            if !image.starts_with(b"\x89PNG\r\n\x1a\n")||image.len()<24{return Err("browser did not create a PNG".into());}
            let actual_w=u32::from_be_bytes(image[16..20].try_into().map_err(|_|"PNG width")?);
            let actual_h=u32::from_be_bytes(image[20..24].try_into().map_err(|_|"PNG height")?);
            if u64::from(actual_w)!=width || u64::from(actual_h)!=height {return Err("screenshot dimensions differ".into());}
            println!("Screenshot saved: {} (visual inspection required)",screenshot.display());
            Ok(())
        }
        _=>Err("invalid workflow command; run --help".into()),
    }
}
