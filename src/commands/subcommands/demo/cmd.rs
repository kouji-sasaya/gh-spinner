use crate::commands::subcommands::display::{message_arg, spinner_frame, DisplayMessages, ACTIONS};
use crate::traits::cli_command::CliCommand;
use clap::ArgMatches;
use std::error::Error;
use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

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
        "Preview all action spinners without running a command"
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
                    .help("Duration of each action in seconds"),
            )
    }

    fn execute(&self, matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
        let message = matches.get_one::<String>("message").map(String::as_str);
        let seconds = *matches
            .get_one::<u64>("duration")
            .ok_or("Missing demo duration")?;
        let duration = Duration::from_secs(seconds);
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
            if terminal {
                let start = Instant::now();
                let mut frame = 0;
                while start.elapsed() < duration {
                    write!(
                        stdout,
                        "\r{} {}",
                        spinner_frame(display.animation, frame),
                        display.running
                    )?;
                    stdout.flush()?;
                    let remaining = duration.saturating_sub(start.elapsed());
                    std::thread::sleep(remaining.min(Duration::from_millis(100)));
                    frame += 1;
                }
            } else {
                writeln!(stdout, "{}", display.running)?;
                stdout.flush()?;
                std::thread::sleep(duration);
            }

            let prefix = if terminal { "\r\x1b[2K" } else { "" };
            writeln!(stdout, "{prefix}{}", display.success)?;
            stdout.flush()?;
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
