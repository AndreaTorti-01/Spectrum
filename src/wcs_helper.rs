//! Display profile associations from the MSIX package.
//!
//! A packaged app's HKCU writes go to a private copy of the registry that only the package sees, so Windows
//! would never use the associations Spectrum makes. Windows gives a process package identity when its exe
//! lives in the package's install folder; a copy of `Spectrum.exe` anywhere else runs without one and reaches
//! the real registry. So in the package, every association call ([`crate::wcs`]: reads too, so they see what
//! Windows sees) runs in a short-lived copy kept in the package's `LocalCache` folder, which Windows removes
//! with the package. Outside the package (tests, `cargo run`) the calls run in-process.
//!
//! The copy is started as `Spectrum.exe --wcs <op> <monitor> ...` and answers on stdout ([`serve`]).

use crate::monitors::{self, Monitor};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The switch that selects helper mode; `main` hands everything after it to [`serve`].
pub const SWITCH: &str = "--wcs";
/// How long a query answer is reused; any change clears the cache.
const QUERY_TTL: Duration = Duration::from_millis(800);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Start of the error when the helper can't run at all (copy failed, start blocked); callers fall back to
/// the in-process call then.
pub const UNAVAILABLE: &str = "helper unavailable: ";

/// True when association calls must go through the helper: running from the package.
pub fn active() -> bool {
    static ACTIVE: OnceLock<bool> = OnceLock::new();
    *ACTIVE.get_or_init(crate::util::is_packaged)
}

/// What one query returns for a monitor and a kind (SDR or HDR).
#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    pub associated: Result<Vec<String>, String>,
    pub default: Option<String>,
    pub user_scope: Option<bool>,
}

// ---- client side (in the package) ----

/// `%LOCALAPPDATA%\Packages\<family>\LocalCache\Helper`: the package's own folder, outside its install
/// folder, written in place (no redirection) and removed on uninstall.
fn helper_dir() -> Result<PathBuf, String> {
    use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
    let mut len = 0u32;
    // SAFETY: the first call reports the length; the second fills a buffer of that length.
    let family = unsafe {
        GetCurrentPackageFamilyName(&mut len, std::ptr::null_mut());
        let mut buf = vec![0u16; len as usize];
        if GetCurrentPackageFamilyName(&mut len, buf.as_mut_ptr()) != 0 {
            return Err("no package family name".into());
        }
        crate::util::from_wide(&buf)
    };
    let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(local)
        .join("Packages")
        .join(family)
        .join("LocalCache")
        .join("Helper"))
}

/// Copies this exe into [`helper_dir`] when the copy is missing or differs (an update), once per process.
fn helper_exe() -> Result<PathBuf, String> {
    static EXE: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    EXE.get_or_init(|| {
        let src = std::env::current_exe().map_err(|e| format!("current exe: {e}"))?;
        let dir = helper_dir()?;
        let dst = dir.join("Spectrum.exe");
        let same = |a: &std::fs::Metadata, b: &std::fs::Metadata| {
            a.len() == b.len() && a.modified().ok() == b.modified().ok()
        };
        let src_md = std::fs::metadata(&src).map_err(|e| format!("{}: {e}", src.display()))?;
        if std::fs::metadata(&dst).is_ok_and(|d| same(&d, &src_md)) {
            return Ok(dst);
        }
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        // Copy beside it and rename over, so a half-written exe is never started. A copy that is still
        // running (another instance's call) can't be replaced; that one is the same build in practice.
        let tmp = dir.join("Spectrum.exe.new");
        std::fs::copy(&src, &tmp).map_err(|e| format!("copying the helper: {e}"))?;
        if let Err(e) = std::fs::rename(&tmp, &dst) {
            let _ = std::fs::remove_file(&tmp);
            if !dst.exists() {
                return Err(format!("placing the helper: {e}"));
            }
        }
        Ok(dst)
    })
    .clone()
}

/// Runs one helper operation and returns its stdout. `Err` when it can't start or reports a failure.
fn run(op: &str, args: &[&str]) -> Result<String, String> {
    let exe = helper_exe().map_err(|e| format!("{UNAVAILABLE}{e}"))?;
    let out = std::process::Command::new(&exe)
        .arg(SWITCH)
        .arg(op)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("{UNAVAILABLE}starting it: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    match (out.status.success(), text.trim()) {
        (true, _) => Ok(text),
        (false, "") => Err(format!("helper exit {:?}", out.status.code())),
        (false, msg) => Err(msg.to_string()),
    }
}

type Cache = HashMap<(String, bool), (Instant, Query)>;

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn forget_queries() {
    cache().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Associations, default and user scope of `m` (SDR or HDR), as Windows sees them. Reused for a moment, so
/// a window refresh that asks several times starts the helper once.
pub fn query(m: &Monitor, hdr: bool) -> Query {
    let key = (m.gdi_name.clone(), hdr);
    if let Some((at, q)) = cache().lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        if at.elapsed() < QUERY_TTL {
            return q.clone();
        }
    }
    let q = match run("query", &[&m.gdi_name, flag(hdr)]) {
        Ok(text) => parse_query(&text),
        Err(e) => {
            crate::util::log(&format!("wcs helper: query failed: {e}"));
            Query {
                associated: Err(e),
                default: None,
                user_scope: None,
            }
        }
    };
    cache()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key, (Instant::now(), q.clone()));
    q
}

/// Runs a change in the helper; queries are asked again afterwards.
pub fn change(op: &str, m: &Monitor, args: &[&str]) -> Result<(), String> {
    let mut all = vec![m.gdi_name.as_str()];
    all.extend_from_slice(args);
    let r = run(op, &all).map(|_| ());
    forget_queries();
    r
}

pub fn flag(b: bool) -> &'static str {
    if b {
        "1"
    } else {
        "0"
    }
}

// ---- wire format: one "key<TAB>value..." line per field ----

fn format_query(q: &Query) -> String {
    let mut s = String::new();
    match &q.associated {
        Ok(list) => {
            s.push_str("list");
            for f in list {
                s.push('\t');
                s.push_str(f);
            }
        }
        Err(e) => {
            s.push_str("listerr\t");
            s.push_str(&e.replace(['\t', '\n', '\r'], " "));
        }
    }
    s.push('\n');
    s.push_str(&format!("default\t{}\n", q.default.as_deref().unwrap_or("")));
    s.push_str(&format!(
        "scope\t{}\n",
        q.user_scope.map_or("?", |u| if u { "1" } else { "0" })
    ));
    s
}

fn parse_query(text: &str) -> Query {
    let mut q = Query {
        associated: Err("no answer from the helper".into()),
        default: None,
        user_scope: None,
    };
    for line in text.lines() {
        let mut parts = line.split('\t');
        match parts.next() {
            Some("list") => q.associated = Ok(parts.filter(|p| !p.is_empty()).map(str::to_string).collect()),
            Some("listerr") => q.associated = Err(parts.collect::<Vec<_>>().join(" ")),
            Some("default") => q.default = parts.next().filter(|d| !d.is_empty()).map(str::to_string),
            Some("scope") => {
                q.user_scope = match parts.next() {
                    Some("1") => Some(true),
                    Some("0") => Some(false),
                    _ => None,
                }
            }
            _ => {}
        }
    }
    q
}

// ---- helper side (the copy, outside the package) ----

/// Helper mode: `args` are what follows [`SWITCH`]. Prints the answer on stdout; the exit code is 0 on
/// success, 1 with the error on stdout otherwise.
pub fn serve(args: &[String]) -> i32 {
    use std::io::Write;
    let result = serve_op(args);
    let mut out = std::io::stdout();
    match result {
        Ok(text) => {
            let _ = out.write_all(text.as_bytes());
            0
        }
        Err(e) => {
            let _ = out.write_all(e.as_bytes());
            1
        }
    }
}

fn serve_op(args: &[String]) -> Result<String, String> {
    let arg = |i: usize| {
        args.get(i)
            .map(String::as_str)
            .ok_or_else(|| format!("missing argument {i}"))
    };
    let op = arg(0)?;
    let gdi = arg(1)?;
    let m = monitors::enumerate()
        .into_iter()
        .find(|m| m.gdi_name.eq_ignore_ascii_case(gdi))
        .ok_or_else(|| format!("no monitor {gdi}"))?;
    let on = |i: usize| arg(i).map(|v| v == "1");
    use crate::wcs;
    match op {
        "query" => {
            let hdr = on(2)?;
            Ok(format_query(&Query {
                associated: wcs::associated(&m, hdr),
                default: wcs::default_profile(&m, hdr),
                user_scope: wcs::is_user_scope(&m),
            }))
        }
        "associate" => wcs::associate(&m, arg(2)?, on(3)?, on(4)?).map(|_| String::new()),
        "set-default" => wcs::set_default_association(&m, arg(2)?, on(3)?).map(|_| String::new()),
        "disassociate" => wcs::disassociate(&m, arg(2)?, on(3)?).map(|_| String::new()),
        "user-scope" => wcs::ensure_user_scope(&m).map(|_| String::new()),
        _ => Err(format!("unknown helper operation {op:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_answers_round_trip() {
        for q in [
            Query {
                associated: Ok(vec![
                    "Spectrum X SDR (EDID).icm".into(),
                    "sRGB Color Space Profile.icm".into(),
                ]),
                default: Some("Spectrum X SDR (EDID).icm".into()),
                user_scope: Some(true),
            },
            Query {
                associated: Ok(vec![]),
                default: None,
                user_scope: Some(false),
            },
            Query {
                associated: Err("WcsEnumColorProfiles failed".into()),
                default: None,
                user_scope: None,
            },
        ] {
            assert_eq!(parse_query(&format_query(&q)), q);
        }
    }

    #[test]
    fn a_missing_answer_is_an_error_not_an_empty_list() {
        assert!(parse_query("").associated.is_err());
    }
}
