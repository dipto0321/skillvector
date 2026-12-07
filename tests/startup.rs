use std::{fs, process::Command};

#[test]
fn malformed_dotenv_emits_a_content_free_startup_warning() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".env"), "INVALID FIELD=synthetic-marker\n").unwrap();

    // Stop after configuration, before binding a port or serving requests.
    let output = Command::new(env!("CARGO_BIN_EXE_skillpath"))
        .current_dir(dir.path())
        .env_clear()
        .env("SKILLPATH_DB", "missing-directory/fixture.sqlite")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert_eq!(
        stderr.lines().next(),
        Some(
            "Warning: local configuration could not be loaded. AI coaching will use local guidance."
        )
    );
    assert!(!stderr.contains("synthetic-marker") && !stderr.contains("INVALID FIELD"));
    assert!(!stderr.contains(dir.path().to_str().unwrap()));
}
