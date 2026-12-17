#[cfg(unix)]
#[test]
fn displays_only_stderr_without_creating_log() {
    let directory = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args([
            "cat",
            "--message",
            "1秒待ち...",
            "--",
            "sh",
            "-c",
            "printf 'standard output'; printf 'standard error' >&2",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "🎉 Done: 1秒待ち...\n"
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("standard output"));
    assert_eq!(output.stderr, b"standard error");
    assert!(!directory.path().join("log.txt").exists());
}

#[cfg(unix)]
#[test]
fn displays_stderr_when_command_fails() {
    let directory = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args([
            "cat",
            "--message",
            "Updating",
            "--",
            "sh",
            "-c",
            "printf 'failure' >&2; exit 7",
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "❌ Failed: Updating\n"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("failure"));
    assert!(!directory.path().join("log.txt").exists());
}

#[cfg(unix)]
#[test]
fn leaves_existing_log_unchanged() {
    let directory = tempfile::tempdir().unwrap();
    let log_path = directory.path().join("log.txt");
    std::fs::write(&log_path, "existing log").unwrap();

    for argument in ["first argument", "second argument"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
            .current_dir(directory.path())
            .args(["cat", "--", "printf", "%s", argument])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "🎉 Done: Running command\n"
        );
    }

    assert_eq!(std::fs::read_to_string(log_path).unwrap(), "existing log");
}

#[cfg(unix)]
#[test]
fn displays_action_results_with_and_without_target() {
    let directory = tempfile::tempdir().unwrap();
    for (action, alias, name) in [
        ("wait", "W", "Wait"),
        ("upload", "U", "Upload"),
        ("download", "D", "Download"),
        ("install", "I", "Install"),
        ("remove", "R", "Remove"),
    ] {
        for (action, target) in [
            (action, None),
            (action, Some("curl")),
            (alias, Some("curl")),
        ] {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"));
            command
                .current_dir(directory.path())
                .args(["run", "--action", action]);
            if let Some(target) = target {
                command.args(["--message", target]);
            }
            let output = command.args(["--", "sh", "-c", "exit 0"]).output().unwrap();
            assert!(output.status.success());
            let suffix = target.map(|value| format!(": {value}")).unwrap_or_default();
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                format!("🎉 {name} completed{suffix}\n")
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn displays_new_action_results_for_success_and_failure() {
    let directory = tempfile::tempdir().unwrap();
    for (action, name) in [
        ("uninstall", "Uninstall"),
        ("update", "Update"),
        ("delete", "Delete"),
        ("sync", "Sync"),
        ("search", "Search"),
        ("start", "Start"),
        ("stop", "Stop"),
        ("copy", "Copy"),
        ("move", "Move"),
    ] {
        for (exit_code, icon, result) in [("0", "🎉", "completed"), ("7", "❌", "failed")] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
                .current_dir(directory.path())
                .args([
                    "run",
                    "--action",
                    action,
                    "--message",
                    "target",
                    "--",
                    "sh",
                    "-c",
                    &format!("exit {exit_code}"),
                ])
                .output()
                .unwrap();
            assert_eq!(output.status.success(), exit_code == "0");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                format!("{icon} {name} {result}: target\n")
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn reports_action_failure_and_rejects_invalid_action() {
    let directory = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args([
            "run",
            "-x",
            "--action",
            "remove",
            "--message",
            "curl",
            "--",
            "sh",
            "-c",
            "printf trouble; exit 7",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "trouble\n❌ Remove failed: curl\n"
    );

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args(["run", "--action", "X", "--", "touch", "should-not-exist"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid value"));
    assert!(!directory.path().join("should-not-exist").exists());
}

#[cfg(unix)]
#[test]
fn displays_stdout_live_without_creating_log() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_gh-spinner"))
        .current_dir(directory.path())
        .args([
            "run",
            "--xtrace",
            "--",
            "sh",
            "-c",
            "printf ready; while [ ! -f go ]; do sleep 0.05; done; printf done",
        ])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut first = [0; 5];
        let result = stdout.read_exact(&mut first).map(|()| first);
        sender.send(result).unwrap();
        let mut remainder = Vec::new();
        stdout.read_to_end(&mut remainder).unwrap();
        remainder
    });

    let first = receiver.recv_timeout(Duration::from_secs(5));
    if first.is_err() {
        child.kill().unwrap();
        child.wait().unwrap();
        reader.join().unwrap();
        panic!("stdout was not displayed while the command was running");
    }
    assert_eq!(first.unwrap().unwrap(), *b"ready");
    assert!(child.try_wait().unwrap().is_none());
    std::fs::write(directory.path().join("go"), "").unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(
        String::from_utf8(reader.join().unwrap()).unwrap(),
        "done\n🎉 Done: Running command\n"
    );
    assert!(!directory.path().join("log.txt").exists());
}
