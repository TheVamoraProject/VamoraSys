//! vamorasysd: keeps every effective VamoraSys setting in memory and tells
//! apps the moment one changes, so they never have to run `vamorasys` on a timer.
//!
//! Session bus: name `service.vamora.sys`, path `/service/vamora/sys`.
//!   Get(key) -> s        value of "table.key" ("" if unset), also "device.form_factor"
//!   Has(key) -> b
//!   GetAll() -> a{ss}
//!   Reload()
//!   signal Changed(key, value)   key "*" means "everything may have changed, re-read"
//!
//! Writing stays with the CLI (`vamorasys settings set ...`); the daemon notices the
//! database change and announces it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

const NAME: &str = "service.vamora.sys";
const PATH: &str = "/service/vamora/sys";
const DATABASES: [&str; 2] = ["vamify.db", "settings.db"];

type Settings = BTreeMap<String, String>;
type Fingerprint = Vec<(PathBuf, Option<SystemTime>, u64)>;

struct Service {
    state: Arc<Mutex<Settings>>,
    conn: Arc<OnceLock<zbus::blocking::Connection>>,
}

#[zbus::interface(name = "service.vamora.sys")]
impl Service {
    fn get(&self, key: String) -> String {
        self.state.lock().unwrap().get(&key).cloned().unwrap_or_default()
    }

    fn has(&self, key: String) -> bool {
        self.state.lock().unwrap().contains_key(&key)
    }

    fn get_all(&self) -> Settings {
        self.state.lock().unwrap().clone()
    }

    /// Re-read every setting now and announce the differences. The CLI calls
    /// this right after writing, so apps react immediately instead of waiting
    /// for the file poller below.
    fn reload(&self) {
        let fresh = load();
        if let Some(conn) = self.conn.get() {
            commit(&self.state, conn, fresh);
        } else {
            *self.state.lock().unwrap() = fresh;
        }
    }
}

fn vamorasys_binary() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("vamorasys");
            if sibling.is_file() {
                return sibling;
            }
        }
    }
    PathBuf::from("vamorasys")
}

fn run(args: &[&str]) -> Option<String> {
    let out = Command::new(vamorasys_binary())
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn load() -> Settings {
    let mut map = Settings::new();
    for database in DATABASES {
        let Some(text) = run(&["--json", "settings", "dump", database]) else { continue };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        for item in json["effective"].as_array().into_iter().flatten() {
            let (Some(table), Some(key), Some(value)) =
                (item["table"].as_str(), item["key"].as_str(), item["value"].as_str())
            else {
                continue;
            };
            map.insert(format!("{table}.{key}"), value.to_string());
        }
    }
    if let Some(form) = run(&["device", "get", "form_factor"]) {
        map.insert("device.form_factor".into(), form.trim().to_string());
    }
    map
}

fn watched_dirs() -> Vec<PathBuf> {
    let system = std::env::var_os("VAMORASYS_SYSTEM_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/VamoraSys/settings"));
    let user_root = std::env::var_os("VAMORASYS_USER_ROOT")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".VamoraSys")));
    let user = std::env::var_os("VAMORASYS_USER_DIR")
        .map(PathBuf::from)
        .or_else(|| user_root.map(|r| r.join("settings")));
    let release = std::env::var_os("VAMORASYS_RELEASE_DIR")
        .map(PathBuf::from)
        .or_else(|| system.parent().map(Path::to_path_buf));
    let mut dirs = vec![system];
    dirs.extend(user);
    dirs.extend(release);
    dirs
}

/// Cheap change detector: name + mtime + size of every database / device file.
fn fingerprint(dirs: &[PathBuf]) -> Fingerprint {
    let mut out = Fingerprint::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.ends_with(".db") || name.ends_with(".db-wal") || name.ends_with(".vmf") {
                if let Ok(meta) = entry.metadata() {
                    out.push((path, meta.modified().ok(), meta.len()));
                }
            }
        }
    }
    out.sort();
    out
}

fn announce(conn: &zbus::blocking::Connection, key: &str, value: &str) {
    let _ = conn.emit_signal(None::<&str>, PATH, NAME, "Changed", &(key, value));
}

/// Replace the cached settings and emit Changed for every key that moved.
fn commit(state: &Arc<Mutex<Settings>>, conn: &zbus::blocking::Connection, fresh: Settings) {
    let old = std::mem::replace(&mut *state.lock().unwrap(), fresh.clone());
    for (key, value) in &fresh {
        if old.get(key) != Some(value) {
            announce(conn, key, value);
        }
    }
    for key in old.keys().filter(|k| !fresh.contains_key(*k)) {
        announce(conn, key, "");
    }
}

fn main() {
    let state = Arc::new(Mutex::new(load()));
    let conn_slot = Arc::new(OnceLock::new());
    let built = zbus::blocking::connection::Builder::session()
        .and_then(|b| b.name(NAME))
        .and_then(|b| b.serve_at(PATH, Service { state: state.clone(), conn: conn_slot.clone() }))
        .and_then(|b| b.build());
    let conn = match built {
        Ok(c) => c,
        Err(e) => {
            eprintln!("vamorasysd: cannot own {NAME} (already running, or no session bus): {e}");
            std::process::exit(1);
        }
    };
    let _ = conn_slot.set(conn.clone());
    // Tell clients that started before us to (re)load everything.
    announce(&conn, "*", "");

    let dirs = watched_dirs();
    let mut last = fingerprint(&dirs);
    loop {
        std::thread::sleep(Duration::from_millis(150));
        let now = fingerprint(&dirs);
        if now == last {
            continue;
        }
        // Let a multi-step write finish before reading.
        std::thread::sleep(Duration::from_millis(60));
        last = fingerprint(&dirs);
        commit(&state, &conn, load());
    }
}
