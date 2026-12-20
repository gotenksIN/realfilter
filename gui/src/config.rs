//! Reads and saves the `realfilter.*` lines of the user's PipeWire drop-in,
//! `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/60-realfilter.conf`.
//! Saving rewrites only the value of each `realfilter.*` line, so comments and every other
//! line stay as the user wrote them.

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

pub fn read(path: &Path) -> io::Result<Vec<(Setting, Value)>> {
    let text = fs::read_to_string(path)?;
    Ok(text
        .lines()
        .filter_map(|line| {
            setting_line(line).and_then(|l| Some((l.setting, l.setting.parse(l.value)?)))
        })
        .collect())
}

pub fn save(path: &Path, effects: &Effects) -> io::Result<()> {
    let text = fs::read_to_string(path)?;
    let updated = rewrite(&text, effects).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "the file has no aec.args block")
    })?;
    if updated == text {
        return Ok(());
    }
    let tmp = path.with_extension("conf.tmp");
    fs::write(&tmp, updated)?;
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
