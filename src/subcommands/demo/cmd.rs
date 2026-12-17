use crate::subcommands::display::{message_arg, spinner_frame, DisplayMessages, ACTIONS};
use crate::traits::cli_command::CliCommand;
use clap::ArgMatches;
use std::error::Error;
use std::io::{IsTerminal, Write};
use std::time::Duration;

pub struct DemoCommand;

impl DemoCommand {
    pub fn new() -> Self {
        Self
    }
}

impl CliCommand for DemoCommand {
    fn name(&self) -> &'static str {
        "demo"
    }

    fn about(&self) -> &'static str {
        "Preview all action spinners using the justfile demo recipe"
    }

    fn command(&self) -> clap::Command {
        clap::Command::new(self.name())
            .about(self.about())
            .arg(message_arg())
            .arg(
                clap::Arg::new("duration")
                    .long("duration")
                    .value_name("SECONDS")
                    .value_parser(clap::builder::RangedU64ValueParser::<u64>::new().range(1..))
                    .default_value("5")
                    .help("Duration of each action in seconds (overrides DEMO_DURATION)"),
            )
    }

    fn execute(&self, matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
        let message = matches.get_one::<String>("message").map(String::as_str);
        let default_seconds = *matches
            .get_one::<u64>("duration")
            .ok_or("Missing demo duration")?;
        let seconds =
            if matches.value_source("duration") == Some(clap::parser::ValueSource::CommandLine) {
                default_seconds
            } else {
                match std::env::var("DEMO_DURATION") {
                    Ok(value) => {
                        let seconds = value
                            .parse::<u64>()
                            .map_err(|_| "DEMO_DURATION must be a positive number of seconds")?;
                        if seconds == 0 {
                            return Err("DEMO_DURATION must be a positive number of seconds".into());
                        }
                        seconds
                    }
                    Err(std::env::VarError::NotPresent) => default_seconds,
                    Err(error) => return Err(error.into()),
                }
            };
        let wait_sample = format!("{seconds} second{}", if seconds == 1 { "" } else { "s" });
        let mut stdout = std::io::stdout();
        let terminal = stdout.is_terminal();
        for action in ACTIONS {
            let sample = match action {
                "wait" => wait_sample.as_str(),
                "upload" => "release.zip",
                "download" => "archive.zip",
                "install" => "curl",
                "remove" => "old-package",
                "uninstall" => "curl",
                "update" => "package list",
                "delete" => "archive.zip",
                "sync" => "files",
                "search" => "documents",
                "start" => "service",
                "stop" => "service",
                "copy" => "report.txt",
                "move" => "report.txt",
                _ => return Err(format!("Unknown action: {action}").into()),
            };
            let display = DisplayMessages::new(Some(action), Some(message.unwrap_or(sample)))?;
            if !terminal {
                writeln!(stdout, "{}", display.running)?;
                stdout.flush()?;
            }
            let mut child = std::process::Command::new("just")
                .arg("demo")
                .env("DEMO_DURATION", seconds.to_string())
                .spawn()?;
            let status = if terminal {
                let mut frame = 0;
                loop {
                    if let Some(status) = child.try_wait()? {
                        break status;
                    }
                    write!(
                        stdout,
                        "\r{} {}",
                        spinner_frame(display.animation, frame),
                        display.running
                    )?;
                    stdout.flush()?;
                    std::thread::sleep(Duration::from_millis(100));
                    frame += 1;
                }
            } else {
                child.wait()?
            };

            let prefix = if terminal { "\r\x1b[2K" } else { "" };
            let result = if status.success() {
                &display.success
            } else {
                &display.failure
            };
            writeln!(stdout, "{prefix}{result}")?;
            stdout.flush()?;
            if !status.success() {
                return Err(format!("just demo failed: {status}").into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_defaults_to_five_seconds() {
        let matches = DemoCommand::new()
            .command()
            .try_get_matches_from(["demo"])
            .unwrap();
        assert_eq!(matches.get_one::<u64>("duration"), Some(&5));
    }
}
