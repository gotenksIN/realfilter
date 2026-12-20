//! RealFilter's settings window. Debug builds also take Rune's headless flags, for example
//! `cargo run -- --snap effects.png --scene running --theme dark`.

#![forbid(unsafe_code)]

mod app;
mod config;
mod effects;
mod pipewire;
mod ui;

use app::{App, Status};

fn scene(s: &mut App, status: Status) {
    let detached = App::detached();
    s.effects = detached.effects;
    s.notice = None;
    s.status = status;
    s.pinned = true;
}

fn main() {
    // Matches the installed desktop entry, so desktops show its name and icon for the window.
    rune::set_app_id("io.github.gotenksIN.realfilter");
    let mut spec = rune::AppSpec::new("RealFilter", (900.0, 680.0), || unreachable!(), ui::view);
    spec.min_size = Some((760.0, 520.0));
    spec.fonts = rune_theme_opencode::FONTS;
    spec.families = rune_theme_opencode::FAMILIES;
    spec.scenes = &[
        ("running", |s| scene(s, Status::Running)),
        ("checking", |s| scene(s, Status::Checking)),
        ("not-loaded", |s| scene(s, Status::NotLoaded)),
        ("unavailable", |s| {
            scene(
                s,
                Status::Unavailable("Could not run pw-dump: No such file or directory".into()),
            )
        }),
    ];
    let app = rune::App::new(spec);
    let handle = app.handle();
    let ready = handle.clone();
    app.init(move || App::new(handle))
        .on_ready(move |_| ready.update(|s, _| s.load()))
        .run();
}
