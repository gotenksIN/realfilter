//! Window state and the actions the controls call.

use std::path::PathBuf;
use std::thread;

use rune::AppHandle;

use crate::config;
use crate::effects::{Effects, Setting, Value};
use crate::pipewire::{self, LiveWriter};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Effects,
}

pub const PAGES: [Page; 1] = [Page::Effects];

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Effects => "Effects",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Page::Effects => "effects",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Status {
    Checking,
    Running,
    /// PipeWire runs, but without RealFilter loaded.
    NotLoaded,
    /// PipeWire's tools failed or are missing.
    Unavailable(String),
}

pub struct App {
    pub page: Page,
    /// The values the window shows, which are also the saved ones.
    pub effects: Effects,
    pub status: Status,
    pub restarting: bool,
    /// The newest error from saving or sending a change.
    pub notice: Option<String>,
    pub config: Option<PathBuf>,
    /// Set by headless scenes, so a background load cannot replace their state.
    pub pinned: bool,
    writer: Option<LiveWriter>,
    handle: Option<AppHandle<App>>,
}

impl App {
    pub fn new(handle: AppHandle<App>) -> App {
        let errors = handle.clone();
        let writer = LiveWriter::spawn(move |e| errors.update(move |s, _| s.notice = Some(e)));
        let mut app = App::detached();
        app.writer = Some(writer);
        app.handle = Some(handle);
        app.config = config::path();
        app.read_config();
        app
    }

    /// State with no PipeWire or file access, for headless scenes.
    pub fn detached() -> App {
        App {
            page: Page::Effects,
            effects: Effects::default(),
            status: Status::Checking,
            restarting: false,
            notice: None,
            config: None,
            pinned: false,
            writer: None,
            handle: None,
        }
    }

    fn read_config(&mut self) {
        let Some(path) = &self.config else {
            self.notice = Some(
                "Neither XDG_CONFIG_HOME nor HOME is set, so settings cannot be saved.".into(),
            );
            return;
        };
        match config::read(path) {
            Ok(values) => self.effects.merge(values),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.notice = Some(format!(
                    "RealFilter's PipeWire config is not installed, so settings cannot be saved. Install it at {} as the README describes.",
                    path.display()
                ));
            }
            Err(e) => self.notice = Some(format!("Could not read {}: {e}", path.display())),
        }
    }

    /// Reads the live values from PipeWire on a background thread.
    pub fn load(&mut self) {
        let Some(handle) = self.handle.clone() else {
            return;
        };
        self.status = Status::Checking;
        thread::spawn(move || {
            let result = pipewire::read_live();
            handle.update(move |s, _| s.finish_load(result));
        });
    }

    fn finish_load(&mut self, result: Result<Option<Vec<(Setting, Value)>>, String>) {
        if self.pinned {
            return;
        }
        self.status = match result {
            Ok(Some(values)) => {
                self.effects.merge(values);
                Status::Running
            }
            Ok(None) => Status::NotLoaded,
            Err(e) => Status::Unavailable(e),
        };
    }

    pub fn toggle(&mut self, setting: Setting) {
        let on = !self.effects.get(setting).as_bool();
        self.change(setting, Value::Bool(on), true);
    }

    /// Applies a change now when RealFilter is running, and saves it once `done`.
    pub fn change(&mut self, setting: Setting, value: Value, done: bool) {
        let before = self.effects.get(setting);
        self.effects.set(setting, value);
        let value = self.effects.get(setting);
        if value != before
            && self.status == Status::Running
            && let Some(w) = &self.writer
        {
            w.send(setting, value);
        }
        if done {
            self.save();
        }
    }

    fn save(&mut self) {
        let Some(path) = &self.config else { return };
        if self.writer.is_none() {
            return;
        }
        match config::save(path, &self.effects) {
            Ok(()) => self.notice = None,
            Err(e) => self.notice = Some(format!("Could not save {}: {e}", path.display())),
        }
    }

    /// Restarts PipeWire on a background thread, which loads RealFilter with the saved values.
    pub fn restart(&mut self) {
        let Some(handle) = self.handle.clone() else {
            return;
        };
        if self.restarting {
            return;
        }
        self.restarting = true;
        thread::spawn(move || {
            let result = pipewire::restart();
            handle.update(move |s, _| {
                s.restarting = false;
                s.finish_load(result);
            });
        });
    }
}
