use std::io::{BufRead, BufReader};
use std::time::{Duration, Instant};

#[test]
fn previews_all_actions_using_justfile_and_environment_duration() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/justfile"),
        directory.path().join("justfile"),
    )
    .unwrap();
    let start = Instant::now();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args(["demo"])
        .env("DEMO_DURATION", "1")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();

    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut lines = Vec::new();
    let mut durations = Vec::new();
    for _ in 0..14 {
        let mut running = String::new();
        stdout.read_line(&mut running).unwrap();
        let action_start = Instant::now();
        let mut completed = String::new();
        stdout.read_line(&mut completed).unwrap();
        durations.push(action_start.elapsed());
        lines.push(running);
        lines.push(completed);
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(start.elapsed() >= Duration::from_secs(14));
    assert!(
        durations
            .iter()
            .all(|duration| *duration >= Duration::from_millis(800)),
        "{durations:?}"
    );
    assert_eq!(
        lines.concat(),
        concat!(
            "Waiting: 1 second\n🎉 Wait completed: 1 second\n",
            "Copying: report.txt\n🎉 Copy completed: report.txt\n",
            "Moving: report.txt\n🎉 Move completed: report.txt\n",
            "Uploading: release.zip\n🎉 Upload completed: release.zip\n",
            "Downloading: archive.zip\n🎉 Download completed: archive.zip\n",
            "Installing: curl\n🎉 Install completed: curl\n",
            "Uninstalling: curl\n🎉 Uninstall completed: curl\n",
            "Removing: old-package\n🎉 Remove completed: old-package\n",
            "Deleting: archive.zip\n🎉 Delete completed: archive.zip\n",
            "Updating: package list\n🎉 Update completed: package list\n",
            "Syncing: files\n🎉 Sync completed: files\n",
            "Searching: documents\n🎉 Search completed: documents\n",
            "Starting: service\n🎉 Start completed: service\n",
            "Stopping: service\n🎉 Stop completed: service\n",
        )
    );
    assert!(output.stderr.is_empty());
    assert!(!directory.path().join("log.txt").exists());
}

#[test]
fn applies_message_to_each_action() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["demo", "--duration", "1", "--message", "example"])
        .env("DEMO_DURATION", "invalid")
        .output()
        .unwrap();
    assert!(output.status.success());
    for action in [
        "Wait",
        "Upload",
        "Download",
        "Install",
        "Remove",
        "Uninstall",
        "Update",
        "Delete",
        "Sync",
        "Search",
        "Start",
        "Stop",
        "Copy",
        "Move",
    ] {
        assert!(String::from_utf8_lossy(&output.stdout)
            .contains(&format!("🎉 {action} completed: example\n")));
    }
}

#[test]
fn rejects_invalid_environment_duration() {
    for duration in ["0", "-1", "abc", ""] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
            .args(["demo"])
            .env("DEMO_DURATION", duration)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{duration:?}");
    }
}

#[test]
fn reports_just_recipe_failure() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("justfile"), "demo:\n    @exit 7\n").unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args(["demo"])
        .env("DEMO_DURATION", "1")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("❌ Wait failed: 1 second"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("just demo failed"));
}

#[test]
fn rejects_action_selection_and_external_command() {
    for args in [
        vec!["demo", "--action", "install"],
        vec!["demo", "--", "echo", "hello"],
        vec!["demo", "--duration", "0"],
        vec!["demo", "--duration", "-1"],
        vec!["demo", "--duration", "abc"],
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
}
