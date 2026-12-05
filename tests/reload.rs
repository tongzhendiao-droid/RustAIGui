use luma_native::{Bindings, ReloadError, ReloadFile, ReloadStatus, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new(source: &str) -> Self {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/reload-tests");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!(
            "{}-{}.json",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let fixture = Self(path);
        fixture.write(source);
        fixture
    }
    fn write(&self, source: &str) {
        std::fs::write(&self.0, source).unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        match std::fs::remove_file(&self.0) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("cannot clean reload fixture: {error}"),
        }
    }
}
const UI: &str = r#"{"version":1,"title":"Original","root":{"id":"root","type":"column","children":[{"id":"save","type":"button","label":"Save","action":"save"},{"id":"name","type":"input","binding":"name"}]}}"#;
fn bindings() -> Bindings {
    Bindings::new([("name".into(), Value::Text("用户输入".into()))])
}

#[test]
fn preview_is_atomic_and_disk_changes_take_precedence() {
    let file = Fixture::new(UI);
    let state = bindings();
    let mut reload = ReloadFile::open(&file.0, ["save"], &state).unwrap();
    let mut node = reload.document().find_node("save").unwrap().clone();
    node.kind = luma_native::Kind::Button {
        label: "预览".into(),
        action: "save".into(),
        disabled: false,
    };
    reload
        .replace_node("save", node.clone(), ["save"], &state)
        .unwrap();
    let preview = reload.document().clone();
    assert!(
        reload
            .replace_node("save", node, std::iter::empty(), &state)
            .is_err()
    );
    assert_eq!(reload.document(), &preview);
    assert_eq!(std::fs::read_to_string(&file.0).unwrap(), UI);
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Unchanged
    );
    assert_eq!(reload.document(), &preview);
    file.write("invalid");
    assert!(reload.reset_preview(["save"], &state).is_err());
    assert_eq!(reload.document(), &preview);
    file.write(&UI.replace("Original", "Modified"));
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Reloaded
    );
    assert_eq!(reload.document().title, "Modified");
}

#[test]
fn content_changes_reload_without_losing_host_state() {
    let file = Fixture::new(UI);
    let state = bindings();
    let mut reload = ReloadFile::open(&file.0, ["save"], &state).unwrap();
    assert_eq!(reload.path(), file.0.as_path());
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Unchanged
    );
    // Same-length text replacement must not depend on timestamps or file size.
    file.write(&UI.replace("Original", "Modified"));
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Reloaded
    );
    assert_eq!(reload.document().title, "Modified");
    assert_eq!(state, bindings());
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Unchanged
    );
}

#[test]
fn invalid_structure_actions_and_bindings_keep_last_valid_document() {
    let file = Fixture::new(UI);
    let state = bindings();
    let mut reload = ReloadFile::open(&file.0, ["save"], &state).unwrap();
    let previous = reload.document().clone();
    for candidate in [
        "not json".into(),
        UI.replace("\"id\":\"name\"", "\"id\":\"root\""),
        UI.replace("\"action\":\"save\"", "\"action\":\"shell\""),
        UI.replace("\"binding\":\"name\"", "\"binding\":\"missing\""),
    ] {
        file.write(&candidate);
        for _ in 0..2 {
            assert!(matches!(
                reload.poll(["save"], &state),
                Err(ReloadError::Invalid { .. })
            ));
            assert_eq!(reload.document(), &previous);
        }
    }
    file.write(&UI.replace("Original", "Recovered"));
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Reloaded
    );
    assert_eq!(reload.document().title, "Recovered");
}

#[test]
fn unchanged_files_revalidate_host_and_rejected_files_can_retry() {
    let file = Fixture::new(UI);
    let state = bindings();
    let mut reload = ReloadFile::open(&file.0, ["save"], &state).unwrap();
    assert!(reload.poll([], &state).is_err());
    assert!(reload.poll(["save"], &Bindings::default()).is_err());
    let wrong = Bindings::new([("name".into(), Value::Bool(true))]);
    assert!(reload.poll(["save"], &wrong).is_err());
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Unchanged
    );
    file.write(&UI.replace("\"action\":\"save\"", "\"action\":\"publish\""));
    assert!(reload.poll(["save"], &state).is_err());
    assert_eq!(
        reload.poll(["publish"], &state).unwrap(),
        ReloadStatus::Reloaded
    );
}

#[test]
fn io_errors_are_reported_and_recovery_is_possible() {
    let file = Fixture::new(UI);
    let state = bindings();
    let mut reload = ReloadFile::open(&file.0, ["save"], &state).unwrap();
    let previous = reload.document().clone();
    std::fs::remove_file(&file.0).unwrap();
    let error = reload.poll(["save"], &state).unwrap_err();
    assert!(std::error::Error::source(&error).is_some());
    assert!(matches!(error, ReloadError::Io { .. }));
    assert_eq!(reload.document(), &previous);
    std::fs::write(&file.0, [0xff, 0xfe]).unwrap();
    assert!(matches!(
        reload.poll(["save"], &state),
        Err(ReloadError::Io { .. })
    ));
    file.write(UI);
    assert_eq!(
        reload.poll(["save"], &state).unwrap(),
        ReloadStatus::Unchanged
    );
}

#[test]
fn first_load_requires_all_checks() {
    let file = Fixture::new(UI);
    assert!(ReloadFile::open(&file.0, [], &bindings()).is_err());
    assert!(ReloadFile::open(&file.0, ["save"], &Bindings::default()).is_err());
    file.write("{");
    assert!(matches!(
        ReloadFile::open(&file.0, ["save"], &bindings()),
        Err(ReloadError::Invalid { .. })
    ));
    std::fs::remove_file(&file.0).unwrap();
    assert!(matches!(
        ReloadFile::open(&file.0, ["save"], &bindings()),
        Err(ReloadError::Io { .. })
    ));
}
