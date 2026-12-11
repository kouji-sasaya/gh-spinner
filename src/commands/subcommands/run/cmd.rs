// src/commands/subcommands/run/cmd.rs
// RunCommand の CliCommand 実装

use crate::commands::subcommands::display::{add_display_args, spinner_frame, DisplayMessages};
use crate::traits::cli_command::CliCommand;
use clap::ArgMatches;
use std::error::Error;
use std::io::{IsTerminal, Read, Seek, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// RunCommand: 外部コマンドを実行する
pub struct RunCommand;

impl RunCommand {
    /// RunCommand の新しいインスタンスを生成する
    pub fn new() -> Self {
        RunCommand
    }
}

impl CliCommand for RunCommand {
    /// このコマンドの名前を返す
    fn name(&self) -> &'static str {
        "run"
    }

    /// このコマンドの説明文を返す
    fn about(&self) -> &'static str {
        "Run an external command"
    }

    /// 外部コマンドを受け取る CLI 定義を生成する
    fn command(&self) -> clap::Command {
        add_display_args(
            clap::Command::new(self.name())
                .about(self.about())
                .visible_alias("cat"),
        )
        .arg(
            clap::Arg::new("show-output")
                .short('x')
                .long("xtrace")
                .action(clap::ArgAction::SetTrue)
                .help("Display standard output while the command runs"),
        )
        .arg(
            clap::Arg::new("command")
                .value_name("COMMAND")
                .value_parser(clap::value_parser!(std::ffi::OsString))
                .num_args(1..)
                .last(true),
        )
    }

    /// 指定された外部コマンドを実行する
    fn execute(&self, matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
        let Some(mut command) = matches.get_many::<std::ffi::OsString>("command") else {
            self.command().print_help()?;
            println!();
            return Ok(());
        };

        let message = matches.get_one::<String>("message").map(String::as_str);
        let action = matches.get_one::<String>("action").map(String::as_str);
        let display = DisplayMessages::new(action, message)?;
        run_external_command(
            &mut command,
            Path::new("log.txt"),
            &display,
            matches.get_flag("show-output"),
        )
    }
}

struct OutputState {
    line_start: bool,
    spinner_visible: bool,
}

fn run_external_command<'a>(
    command: &mut impl Iterator<Item = &'a std::ffi::OsString>,
    log_path: &Path,
    display: &DisplayMessages,
    show_output: bool,
) -> Result<(), Box<dyn Error>> {
    let executable = command.next().ok_or("Missing external command")?;
    let mut process = std::process::Command::new(executable);
    process.args(command);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;
    writeln!(log, "\n$ {process:?}")?;
    let mut stderr_log = log.try_clone()?;
    let mut stderr_copy = tempfile::tempfile()?;
    let stdout_log = if show_output {
        Some(log.try_clone()?)
    } else {
        None
    };
    let mut child = process
        .stdout(if show_output {
            std::process::Stdio::piped()
        } else {
            log.into()
        })
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    let output_state = Arc::new(Mutex::new(OutputState {
        line_start: true,
        spinner_visible: false,
    }));
    let stdout_reader = if let Some(mut log) = stdout_log {
        let mut output = child.stdout.take().ok_or("Missing stdout pipe")?;
        let state = Arc::clone(&output_state);
        Some(std::thread::spawn(move || -> std::io::Result<()> {
            let mut buffer = [0; 8192];
            loop {
                let count = output.read(&mut buffer)?;
                if count == 0 {
                    break;
                }
                log.write_all(&buffer[..count])?;
                let mut state = state
                    .lock()
                    .map_err(|_| std::io::Error::other("Output lock poisoned"))?;
                let mut stdout = std::io::stdout().lock();
                if state.spinner_visible {
                    write!(stdout, "\r\x1b[2K")?;
                    state.spinner_visible = false;
                }
                stdout.write_all(&buffer[..count])?;
                stdout.flush()?;
                state.line_start = buffer[count - 1] == b'\n';
            }
            Ok(())
        }))
    } else {
        None
    };
    let mut stderr = child.stderr.take().ok_or("Missing stderr pipe")?;
    let stderr_reader = std::thread::spawn(move || -> std::io::Result<std::fs::File> {
        let mut buffer = [0; 8192];
        loop {
            let count = stderr.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            stderr_log.write_all(&buffer[..count])?;
            stderr_copy.write_all(&buffer[..count])?;
        }
        Ok(stderr_copy)
    });

    let mut stdout = std::io::stdout();
    let status = if stdout.is_terminal() {
        let mut frame = 0;
        loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            let spinner = spinner_frame(display.animation, frame);
            let mut state = output_state.lock().map_err(|_| "Output lock poisoned")?;
            if state.line_start {
                let _ = write!(stdout, "\r{spinner} {}", display.running);
                let _ = stdout.flush();
                state.spinner_visible = true;
            }
            drop(state);
            frame += 1;
            std::thread::sleep(Duration::from_millis(100));
        }
    } else {
        child.wait()?
    };

    let stdout_result = stdout_reader
        .map(|reader| reader.join().map_err(|_| "Failed to read stdout"))
        .transpose()?;
    if let Some(result) = stdout_result {
        result?;
    }

    let result = if status.success() {
        &display.success
    } else {
        &display.failure
    };
    let state = output_state.lock().map_err(|_| "Output lock poisoned")?;
    let prefix = if show_output && !state.line_start {
        "\n"
    } else if stdout.is_terminal() && (!show_output || state.spinner_visible) {
        "\r\x1b[2K"
    } else {
        ""
    };
    let _ = writeln!(stdout, "{prefix}{result}");
    let _ = stdout.flush();
    drop(state);

    let mut stderr_copy = stderr_reader
        .join()
        .map_err(|_| "Failed to read stderr")??;
    stderr_copy.rewind()?;
    std::io::copy(&mut stderr_copy, &mut std::io::stderr().lock())?;
    if !status.success() {
        return Err(format!("External command failed: {status}").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_external_command_and_options() {
        let matches = RunCommand::new()
            .command()
            .try_get_matches_from(["run", "--", "apt", "update", "--help"])
            .unwrap();
        let command: Vec<_> = matches
            .get_many::<std::ffi::OsString>("command")
            .unwrap()
            .collect();
        assert_eq!(command, ["apt", "update", "--help"]);
        assert!(matches.get_one::<String>("message").is_none());
    }

    #[test]
    fn parses_custom_message() {
        let matches = RunCommand::new()
            .command()
            .try_get_matches_from(["run", "--message", "Updating", "--", "echo", "hello"])
            .unwrap();
        assert_eq!(matches.get_one::<String>("message").unwrap(), "Updating");
    }

    #[test]
    fn requires_separator_for_external_command() {
        assert!(RunCommand::new()
            .command()
            .try_get_matches_from(["run", "apt", "update"])
            .is_err());
    }

    #[test]
    fn action_running_messages_include_optional_target() {
        for (action, expected) in [
            ("wait", "Waiting"),
            ("upload", "Uploading"),
            ("download", "Downloading"),
            ("install", "Installing"),
            ("remove", "Removing"),
            ("uninstall", "Uninstalling"),
            ("update", "Updating"),
            ("delete", "Deleting"),
            ("sync", "Syncing"),
            ("search", "Searching"),
            ("start", "Starting"),
            ("stop", "Stopping"),
            ("copy", "Copying"),
            ("move", "Moving"),
        ] {
            assert_eq!(
                DisplayMessages::new(Some(action), None).unwrap().running,
                format!("{expected}...")
            );
            assert_eq!(
                DisplayMessages::new(Some(action), Some("curl"))
                    .unwrap()
                    .running,
                format!("{expected}: curl")
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn runs_external_command_and_reports_failure() {
        let directory = tempfile::tempdir().unwrap();
        let log = directory.path().join("log.txt");
        let success =
            ["sh", "-c", "printf stdout; printf stderr >&2"].map(std::ffi::OsString::from);
        let display = DisplayMessages::new(None, None).unwrap();
        assert!(run_external_command(&mut success.iter(), &log, &display, false).is_ok());
        let contents = std::fs::read_to_string(&log).unwrap();
        assert!(contents.contains("stdout"));
        assert!(contents.contains("stderr"));

        let failure = ["sh", "-c", "exit 7"].map(std::ffi::OsString::from);
        assert!(run_external_command(&mut failure.iter(), &log, &display, false).is_err());
    }
}
