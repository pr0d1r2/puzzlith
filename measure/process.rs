//! Measures as allowlisted processes (D12, V1, V10): JSON in on stdin,
//! values out on stdout, the executable pinned by its SHA-256, run with a
//! cleared environment in a fresh working directory, under a timeout.

use super::{Context, Measure, Output, Registry};
use crate::eval::Value;
use crate::exact::Rational;
use crate::syntax::ast::Name;
use crate::syntax::{print_fill, print_given};
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The scheduling priority a measure process starts at (V8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// Nice 19, and on macOS `PRIO_DARWIN_BG`, set before exec.
    Background,
    /// The caller's own priority (`--foreground`).
    Foreground,
}

/// One allowlisted executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessMeasure {
    /// The name it is allowlisted under, sent as the request's `measure`.
    pub name: Name,
    /// The executable.
    pub path: String,
    /// Its SHA-256, lowercase hex; checked before every run.
    pub sha256: String,
    /// Seconds before it is killed and refused.
    pub timeout: u64,
    /// The priority it starts at.
    pub priority: Priority,
}

/// An I/O result with its error as text.
fn sys<T>(r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

/// Lowers process `pid` to nice 19, and on macOS to `PRIO_DARWIN_BG` (V8).
/// It runs before the request is written, so the worker, blocked on its
/// stdin, has done nothing yet. A failure means the child already exited,
/// which its exit status reports; priority never changes a result.
fn background(pid: u32) {
    // SAFETY: `setpriority` takes plain integers and touches no memory.
    unsafe {
        #[cfg(target_os = "macos")]
        libc::setpriority(libc::PRIO_DARWIN_PROCESS, pid, libc::PRIO_DARWIN_BG);
        libc::setpriority(libc::PRIO_PROCESS, pid, 19);
    }
}

/// SHA-256 of a file, lowercase hex.
pub fn sha256_hex(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn input(v: &Value) -> Json {
    match v {
        Value::Elem(n) => json!({ "elem": n.0 }),
        Value::Func(n) => json!({ "func": n.0 }),
        Value::Num(q) => json!({ "num": q.to_string() }),
        Value::Real(i) => json!({ "real": [i.lo(), i.hi()] }),
    }
}

/// Value `place` (from 1) of a response.
fn output(place: usize, v: &Json) -> Result<Output, String> {
    if let Some(text) = v.get("exact").and_then(Json::as_str) {
        return Rational::parse(text)
            .map(Output::Exact)
            .map_err(|e| format!("value {place}: `{text}`: {e}"));
    }
    v.get("float")
        .and_then(Json::as_f64)
        .map(Output::Float)
        .ok_or_else(|| format!("value {place}: {v} has neither `exact` nor `float`"))
}

/// Reads `pipe` to its end on its own thread; a failed read gives nothing.
fn drain<R: std::io::Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut p) = pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    })
}

/// The last non-blank line of `bytes`, cut to 200 characters (V11).
fn last_line(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes);
    let line = text.lines().rev().find(|l| !l.trim().is_empty())?;
    Some(line.trim().chars().take(200).collect())
}

/// `n` and `word`, plural unless `n` is 1.
fn count(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

/// A fresh, empty working directory for one run.
fn workdir() -> Result<std::path::PathBuf, String> {
    static RUNS: AtomicU64 = AtomicU64::new(0);
    let k = RUNS.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("puzzle-measure-{}-{k}", std::process::id()));
    sys(std::fs::create_dir_all(&dir))?;
    Ok(dir)
}

impl ProcessMeasure {
    /// Runs the executable once on `request`, returning its stdout.
    fn call(&self, request: &str) -> Result<Vec<u8>, String> {
        if sha256_hex(&self.path)? != self.sha256 {
            return Err(
                "the executable changed: its sha256 no longer matches the allowlist".to_owned(),
            );
        }
        let dir = workdir()?;
        let child = Command::new(&self.path)
            .env_clear()
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let mut child = sys(child).map_err(|e| format!("cannot start: {e}"))?;
        if self.priority == Priority::Background {
            background(child.id());
        }
        // Stdout and stderr drain on their own threads, so a measure that
        // answers before reading all its input cannot stall on a full pipe.
        let (stdout, stderr) = (drain(child.stdout.take()), drain(child.stderr.take()));
        // A measure that exits before reading its request closes the pipe;
        // its exit status decides, not the write.
        let _ = child
            .stdin
            .take()
            .map(|mut s| s.write_all(request.as_bytes()));
        let start = Instant::now();
        let status = loop {
            if let Some(status) = sys(child.try_wait())? {
                break status;
            }
            if start.elapsed() > Duration::from_secs(self.timeout) {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_dir_all(&dir);
                return Err(format!("timed out after {} s", self.timeout));
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        // A read that failed leaves no output, which then fails as non-JSON.
        let out = stdout.join().unwrap_or_default();
        let err = stderr.join().unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        if !status.success() {
            let how = status.code().map_or_else(
                || "was stopped by a signal".to_owned(),
                |c| format!("exited with status {c}"),
            );
            return Err(match last_line(&err) {
                Some(line) => format!("{how}: {line}"),
                None => how,
            });
        }
        Ok(out)
    }
}

impl Measure for ProcessMeasure {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        self.answer(ctx, args)
            .map_err(|e| format!("measure `{}` ({}): {e}", self.name.0, self.path))
    }
}

impl ProcessMeasure {
    /// One batch, its refusal not yet saying which measure refused.
    fn answer(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let request = json!({
            "v": 1,
            "measure": self.name.0,
            "given": print_given(ctx.given),
            "fill": print_fill(ctx.fill),
            "inputs": args.iter().map(input).collect::<Vec<_>>(),
        });
        let stdout = self.call(&request.to_string())?;
        let response: Json =
            serde_json::from_slice(&stdout).map_err(|e| format!("did not answer JSON: {e}"))?;
        let values = response
            .get("values")
            .and_then(Json::as_array)
            .ok_or("answered no `values` list")?;
        if values.len() != args.len() {
            return Err(format!(
                "answered {} for {}",
                count(values.len(), "value"),
                count(args.len(), "input")
            ));
        }
        values
            .iter()
            .enumerate()
            .map(|(i, v)| output(i + 1, v))
            .collect()
    }
}

impl Registry {
    /// Every `allow` line of an allowlist file, as a `ProcessMeasure`.
    pub fn from_allowlist(file: &str, text: &str, priority: Priority) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(crate::syntax::lex::VERSION_LINE)
            || lines.next() != Some("measures")
        {
            return Err(format!(
                "{file}: expected `puzzle-notation 1` then `measures`"
            ));
        }
        let mut r = Self::default();
        for (k, line) in lines.enumerate() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [
                "allow",
                name,
                "=",
                path,
                hash,
                "licence",
                _,
                "timeout",
                secs,
            ] = words.as_slice()
            else {
                return Err(format!(
                    "{file}:{}: expected `allow <name> = <path> sha256-<hex> licence <spdx> timeout <seconds>`",
                    k + 3
                ));
            };
            let sha256 = hash.strip_prefix("sha256-").unwrap_or(hash).to_owned();
            let timeout = secs
                .parse()
                .map_err(|_| format!("{file}:{}: `{secs}` is not whole seconds", k + 3))?;
            r.register(
                Name((*name).to_owned()),
                Box::new(ProcessMeasure {
                    name: Name((*name).to_owned()),
                    path: (*path).to_owned(),
                    sha256,
                    timeout,
                    priority,
                }),
            );
        }
        Ok(r)
    }
}
