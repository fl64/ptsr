//! Changes 235 and 236: loop and reverse settings in projects and the scratch session.

use super::*;
use engine::pad_shape::{HOLD_NO_END, XFADE_LIMIT_MS};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/pad-loop-session-tests/{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn app(&self, project: bool) -> crate::App {
        let mut app = crate::tests::test_app();
        app.session_read_error = None;
        app.session_path = self.0.join("scratch/session.toml");
        if project {
            let folder = self.0.join("project");
            std::fs::create_dir_all(&folder).unwrap();
            app.project = Some(crate::Project {
                name: "project".into(),
                folder,
            });
        }
        app
    }

    /// Saves the pads of `app` and opens the saved file in a new program.
    fn restart(&self, app: &mut crate::App, project: bool) -> crate::App {
        app.dirty();
        app.save_session().unwrap();
        let saved = load_existing(&app.session_file()).unwrap();
        let folder = app.project.as_ref().map(|p| p.folder.clone());
        let mut reopened = self.app(project);
        reopened.apply_session(crate::with_resolved_paths(saved, folder.as_deref()));
        reopened
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn shapes(app: &crate::App, pads: &[usize]) -> Vec<PadShape> {
    pads.iter().map(|&pad| app.pads.shape[pad]).collect()
}

/// Scenario "Loop settings survive restart" (235 projects).
#[test]
fn loop_settings_survive_restart() {
    for project in [false, true] {
        let folder = Folder::new();
        let mut app = folder.app(project);
        let set = |app: &mut crate::App, pad: usize, xfade_ms, hold_ms| {
            let shape = &mut app.pads.shape[pad];
            (shape.looped, shape.xfade_ms, shape.hold_ms) = (true, xfade_ms, hold_ms);
        };
        set(&mut app, 0, 40, 20_000);
        set(&mut app, 17, 10, HOLD_NO_END);
        set(&mut app, 127, 1000, 0);
        let reopened = folder.restart(&mut app, project);
        assert_eq!(
            shapes(&reopened, &[0, 17, 127]),
            shapes(&app, &[0, 17, 127])
        );
        assert_eq!(reopened.pads.shape[0].hold_ms, 20_000);
        assert_eq!(reopened.pads.shape[17].hold_ms, HOLD_NO_END);
        assert!(!reopened.pads.shape[1].looped);
        let text = std::fs::read_to_string(app.session_file()).unwrap();
        assert!(text.contains("hold_ms = \"no end\""), "{text}");
    }
}

/// Scenario "Loading limits loop values" (235 projects).
#[test]
fn loading_limits_loop_values() {
    let folder = Folder::new();
    let long = folder.file(
        "long.toml",
        "version = 5\n[pads.3]\nloop = true\nxfade_ms = 5000\nhold_ms = 40000\n",
    );
    let mut app = folder.app(false);
    app.apply_session(load_existing(&long).unwrap());
    let shape = app.pads.shape[3];
    assert!(shape.looped);
    assert_eq!(shape.xfade_ms, XFADE_LIMIT_MS);
    assert_eq!(shape.hold_ms, 30_000);
    let before = app.pads.shape;
    let wrong = folder.file("wrong.toml", "version = 5\n[pads.4]\nloop = \"yes\"\n");
    assert!(load_existing(&wrong).is_err());
    assert_eq!(app.pads.shape, before, "a refused file changes nothing");
}

/// Scenario "A file without loop fields plays as before" (235 projects).
#[test]
fn a_file_without_loop_fields_plays_as_before() {
    let folder = Folder::new();
    let old = folder.file("old.toml", "version = 5\n[pads.2]\nhold_ms = 1500\n");
    let mut app = folder.app(false);
    app.apply_session(load_existing(&old).unwrap());
    for pad in [0, 2, 127] {
        let shape = app.pads.shape[pad];
        assert!(!shape.looped);
        assert_eq!(shape.xfade_ms, DEFAULT_XFADE_MS);
    }
    assert_eq!(app.pads.shape[2].hold_ms, 1500);
    assert_eq!(app.pads.play_shape(2).hold_ms, 1500);
    assert!(!app.pads.play_shape(2).looped);
}

/// Scenario "Reverse survives restart" (236 projects).
#[test]
fn reverse_survives_restart() {
    for project in [false, true] {
        let folder = Folder::new();
        let mut app = folder.app(project);
        app.pads.shape[5].reverse = true;
        (app.pads.shape[6].reverse, app.pads.shape[6].looped) = (true, true);
        let reopened = folder.restart(&mut app, project);
        assert_eq!(shapes(&reopened, &[5, 6, 7]), shapes(&app, &[5, 6, 7]));
        assert!(reopened.pads.shape[5].reverse && !reopened.pads.shape[5].looped);
        assert!(reopened.pads.shape[6].reverse && reopened.pads.shape[6].looped);
        assert!(!reopened.pads.shape[7].reverse);
    }
}

/// Scenario "A file without reverse plays forward" (236 projects).
#[test]
fn a_file_without_reverse_plays_forward() {
    let folder = Folder::new();
    let old = folder.file("old.toml", "version = 5\n[pads.2]\nloop = true\n");
    let mut app = folder.app(false);
    app.apply_session(load_existing(&old).unwrap());
    assert!(app.pads.shape[2].looped);
    assert!((0..engine::PADS).all(|pad| !app.pads.play_shape(pad).reverse));
}
