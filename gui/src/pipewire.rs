//! Talks to the running PipeWire session with its own command-line tools.
//!
//! PipeWire's echo-cancel module takes new values on `realfilter_source` and reports them on
//! its capture node, which `config/60-realfilter.conf` names `realfilter_capture`.

use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use crate::effects::{Setting, Value};

const SET_NODE: &str = "realfilter_source";
const READ_NODE: &str = "realfilter_capture";

/// The live values, or `None` when PipeWire runs without RealFilter loaded.
pub fn read_live() -> Result<Option<Vec<(Setting, Value)>>, String> {
    let json = run("pw-dump", &[READ_NODE])?;
    // pw-dump prints nothing, not an empty array, when no object matches.
    if json.trim().is_empty() {
        return Ok(None);
    }
    let doc = rune_json::parse(&json).map_err(|e| format!("pw-dump printed invalid JSON: {e}"))?;
    let Some(objects) = doc.root().iter_array() else {
        return Ok(None);
    };
    for obj in objects {
        let Some(info) = obj.get("info") else {
            continue;
        };
        let name = info
            .get("props")
            .and_then(|p| p.get("node.name"))
            .and_then(|n| n.as_str());
        if name != Some(READ_NODE) {
            continue;
        }
        let mut values = Vec::new();
        let props = info
            .get("params")
            .and_then(|p| p.get("Props"))
            .and_then(|p| p.iter_array());
        for prop in props.into_iter().flatten() {
            let Some(params) = prop.get("params").and_then(|p| p.iter_array()) else {
                continue;
            };
            let items: Vec<_> = params.collect();
            for pair in items.as_chunks::<2>().0 {
                let Some(setting) = pair[0].as_str().and_then(Setting::from_key) else {
                    continue;
                };
                let value = match (pair[1].as_bool(), pair[1].as_f64()) {
                    (Some(b), _) => Value::Bool(b),
                    (None, Some(n)) => Value::Num(n as f32),
                    (None, None) => continue,
                };
                if let Some(v) = setting.accept(value) {
                    values.push((setting, v));
                }
            }
        }
        return Ok(Some(values));
    }
    Ok(None)
}

pub fn set_live(changes: &[(Setting, Value)]) -> Result<(), String> {
    let params: Vec<String> = changes
        .iter()
        .map(|(s, v)| format!("\"{}\" {}", s.key(), v.to_spa()))
        .collect();
    let pod = format!("{{ params = [ {} ] }}", params.join(" "));
    run("pw-cli", &["set-param", SET_NODE, "Props", &pod]).map(drop)
}

/// Restarts PipeWire and waits up to five seconds for RealFilter to load again.
pub fn restart() -> Result<Option<Vec<(Setting, Value)>>, String> {
    run(
        "systemctl",
        &["--user", "restart", "pipewire", "pipewire-pulse"],
    )?;
    for _ in 0..20 {
        thread::sleep(Duration::from_millis(250));
        if let Ok(Some(values)) = read_live() {
            return Ok(Some(values));
        }
    }
    read_live()
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Could not run {program}: {e}"))?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() || stderr.contains("rror") {
        let detail = stderr
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("no details");
        return Err(format!("{program} failed: {detail}"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Sends live changes from one background thread, in order. Changes that arrive while a send
/// runs are merged, so a dragged slider costs one `pw-cli` call at a time, with its newest value.
type Queue = Arc<(Mutex<Vec<(Setting, Value)>>, Condvar)>;

pub struct LiveWriter {
    pending: Queue,
}

impl LiveWriter {
    pub fn spawn(on_error: impl Fn(String) + Send + 'static) -> LiveWriter {
        let pending: Queue = Arc::default();
        let worker = Arc::clone(&pending);
        thread::spawn(move || {
            let (lock, ready) = &*worker;
            loop {
                let batch = {
                    let mut queue = lock.lock().unwrap_or_else(|e| e.into_inner());
                    while queue.is_empty() {
                        queue = ready.wait(queue).unwrap_or_else(|e| e.into_inner());
                    }
                    std::mem::take(&mut *queue)
                };
                if let Err(e) = set_live(&batch) {
                    on_error(e);
                }
            }
        });
        LiveWriter { pending }
    }

    pub fn send(&self, setting: Setting, value: Value) {
        let (lock, ready) = &*self.pending;
        let mut queue = lock.lock().unwrap_or_else(|e| e.into_inner());
        queue.retain(|(s, _)| *s != setting);
        queue.push((setting, value));
        ready.notify_one();
    }
}
