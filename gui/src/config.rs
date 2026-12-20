//! Reads and saves the `realfilter.*` lines of the user's PipeWire drop-in,
//! `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/60-realfilter.conf`.
//! Saving rewrites only the value of each `realfilter.*` line, so comments and every other
//! line stay as the user wrote them.
//!
//! Until the first save, the values come from the drop-in that the package installs in
//! `pipewire/pipewire.conf.d/` under the XDG data directories. PipeWire loads drop-ins of the
//! same name from both places, so each sets `realfilter.config` and loads its module only
//! when that property names it. The user's copy loads last, so its value wins.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use crate::effects::{Effects, Setting, Value};

pub fn path() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("pipewire/pipewire.conf.d/60-realfilter.conf"))
}

const SYSTEM_MARK: &str = "realfilter.config = system";
const USER_MARK: &str = "realfilter.config = user";

/// The saved values: the user's copy when it exists, otherwise the packaged drop-in.
/// Marks an unmarked user copy, such as one from before the packaged drop-in, so PipeWire
/// loads only that copy.
pub fn load(user: &Path) -> io::Result<Vec<(Setting, Value)>> {
    if !user.exists() {
        return Ok(values(&fs::read_to_string(system_path()?)?));
    }
    let text = fs::read_to_string(user)?;
    if !text.lines().any(|l| l.trim() == USER_MARK) {
        let marked = if text.contains(SYSTEM_MARK) {
            text.replace(SYSTEM_MARK, USER_MARK)
        } else {
            format!("context.properties = {{\n    {USER_MARK}\n}}\n\n{text}")
        };
        replace(user, &marked)?;
    }
    Ok(values(&text))
}

/// Saves the values to the user's copy, which it first creates from the packaged drop-in.
pub fn save(user: &Path, effects: &Effects) -> io::Result<()> {
    if !user.exists() {
        let text = fs::read_to_string(system_path()?)?;
        if let Some(dir) = user.parent() {
            fs::create_dir_all(dir)?;
        }
        replace(user, &text.replace(SYSTEM_MARK, USER_MARK))?;
    }
    let text = fs::read_to_string(user)?;
    let updated = rewrite(&text, effects).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "the file has no aec.args block")
    })?;
    if updated == text {
        return Ok(());
    }
    replace(user, &updated)
}

fn system_path() -> io::Result<PathBuf> {
    let dirs = env::var_os("XDG_DATA_DIRS")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    env::split_paths(&dirs)
        .map(|d| d.join("pipewire/pipewire.conf.d/60-realfilter.conf"))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "the packaged pipewire/pipewire.conf.d/60-realfilter.conf is in none of the XDG data directories; reinstall the realfilter package",
            )
        })
}

fn values(text: &str) -> Vec<(Setting, Value)> {
    text.lines()
        .filter_map(|line| {
            setting_line(line).and_then(|l| Some((l.setting, l.setting.parse(l.value)?)))
        })
        .collect()
}

fn replace(path: &Path, text: &str) -> io::Result<()> {
    let tmp = path.with_extension("conf.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

struct SettingLine<'a> {
    setting: Setting,
    indent: &'a str,
    value: &'a str,
    rest: &'a str,
}

/// Splits `    realfilter.gain_db = 0.0   # comment` into its parts.
fn setting_line(line: &str) -> Option<SettingLine<'_>> {
    let body = line.trim_start();
    let indent = &line[..line.len() - body.len()];
    let (key, after) = body.split_once('=')?;
    let setting = Setting::from_key(key.trim())?;
    let after_trim = after.trim_start();
    let value_end = after_trim
        .find(|c: char| c.is_whitespace() || c == '#')
        .unwrap_or(after_trim.len());
    let value = &after_trim[..value_end];
    let rest = &after_trim[value_end..];
    Some(SettingLine {
        setting,
        indent,
        value,
        rest,
    })
}

fn rewrite(text: &str, effects: &Effects) -> Option<String> {
    let mut out = Vec::new();
    let mut seen = Vec::new();
    let mut args_at = None;
    let mut child_indent = None;
    for line in text.lines() {
        if let Some(l) = setting_line(line) {
            seen.push(l.setting);
            child_indent.get_or_insert_with(|| l.indent.to_owned());
            out.push(format!(
                "{}{} = {}{}",
                l.indent,
                l.setting.key(),
                effects.get(l.setting).to_spa(),
                l.rest
            ));
            continue;
        }
        let trimmed = line.trim_start();
        if args_at.is_none() && trimmed.starts_with("aec.args") && trimmed.contains('{') {
            args_at = Some((out.len(), line.len() - trimmed.len()));
        }
        out.push(line.to_owned());
    }
    let missing: Vec<_> = effects.iter().filter(|(s, _)| !seen.contains(s)).collect();
    if !missing.is_empty() {
        let (at, outer) = args_at?;
        let indent = child_indent.unwrap_or_else(|| " ".repeat(outer + 4));
        let lines = missing
            .into_iter()
            .map(|(s, v)| format!("{indent}{} = {}", s.key(), v.to_spa()));
        out.splice(at + 1..at + 1, lines);
    }
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    Some(joined)
}
