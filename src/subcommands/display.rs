use std::error::Error;

pub(super) const ACTIONS: [&str; 14] = [
    "wait",
    "copy",
    "move",
    "upload",
    "download",
    "install",
    "uninstall",
    "remove",
    "delete",
    "update",
    "sync",
    "search",
    "start",
    "stop",
];

pub(super) fn message_arg() -> clap::Arg {
    clap::Arg::new("message")
        .long("message")
        .value_name("MESSAGE")
        .help("Message to display, or target of the selected action")
}

pub(super) fn add_display_args(command: clap::Command) -> clap::Command {
    command.arg(message_arg()).arg(
        clap::Arg::new("action")
            .long("action")
            .value_name("ACTION")
            .value_parser(clap::builder::PossibleValuesParser::new([
                clap::builder::PossibleValue::new("wait").alias("W"),
                clap::builder::PossibleValue::new("upload").alias("U"),
                clap::builder::PossibleValue::new("download").alias("D"),
                clap::builder::PossibleValue::new("install").alias("I"),
                clap::builder::PossibleValue::new("uninstall"),
                clap::builder::PossibleValue::new("remove").alias("R"),
                clap::builder::PossibleValue::new("update"),
                clap::builder::PossibleValue::new("delete"),
                clap::builder::PossibleValue::new("sync"),
                clap::builder::PossibleValue::new("search"),
                clap::builder::PossibleValue::new("start"),
                clap::builder::PossibleValue::new("stop"),
                clap::builder::PossibleValue::new("copy"),
                clap::builder::PossibleValue::new("move"),
            ]))
            .help("Action to display"),
    )
}

pub(super) struct DisplayMessages {
    pub(super) running: String,
    pub(super) success: String,
    pub(super) failure: String,
    pub(super) animation: Animation,
}

#[derive(Clone, Copy)]
pub(super) enum Animation {
    Default,
    Wait,
    Upload,
    Download,
    Install,
    Uninstall,
    Update,
    Delete,
    Sync,
    Search,
    Start,
    Stop,
    Copy,
    Move,
}

impl DisplayMessages {
    pub(super) fn new(action: Option<&str>, message: Option<&str>) -> Result<Self, Box<dyn Error>> {
        let Some(action) = action else {
            let message = message.unwrap_or("Running command");
            return Ok(Self {
                running: message.to_owned(),
                success: format!("🎉 Done: {message}"),
                failure: format!("❌ Failed: {message}"),
                animation: Animation::Default,
            });
        };
        let (running, name, animation) = match action {
            "wait" | "W" => ("Waiting", "Wait", Animation::Wait),
            "upload" | "U" => ("Uploading", "Upload", Animation::Upload),
            "download" | "D" => ("Downloading", "Download", Animation::Download),
            "install" | "I" => ("Installing", "Install", Animation::Install),
            "remove" | "R" => ("Removing", "Remove", Animation::Delete),
            "uninstall" => ("Uninstalling", "Uninstall", Animation::Uninstall),
            "update" => ("Updating", "Update", Animation::Update),
            "delete" => ("Deleting", "Delete", Animation::Delete),
            "sync" => ("Syncing", "Sync", Animation::Sync),
            "search" => ("Searching", "Search", Animation::Search),
            "start" => ("Starting", "Start", Animation::Start),
            "stop" => ("Stopping", "Stop", Animation::Stop),
            "copy" => ("Copying", "Copy", Animation::Copy),
            "move" => ("Moving", "Move", Animation::Move),
            _ => return Err(format!("Unknown action: {action}").into()),
        };
        let suffix = message
            .map(|message| format!(": {message}"))
            .unwrap_or_default();
        Ok(Self {
            running: if message.is_some() {
                format!("{running}{suffix}")
            } else {
                format!("{running}...")
            },
            success: format!("🎉 {name} completed{suffix}"),
            failure: format!("❌ {name} failed{suffix}"),
            animation,
        })
    }
}

pub(super) fn spinner_frame(animation: Animation, frame: usize) -> &'static str {
    let progress = [
        "⠁⠀", "⠃⠀", "⠇⠀", "⡇⠀", "⣇⠀", "⣧⠀", "⣷⠀", "⣿⠀", "⣿⠁", "⣿⠃", "⣿⠇", "⣿⡇", "⣿⣇", "⣿⣧", "⣿⣷",
        "⣿⣿",
    ];
    let (frames, frame): (&[&str], usize) = match animation {
        Animation::Default => (
            &["⠋⠙", "⠙⠹", "⠹⠸", "⠸⠼", "⠼⠴", "⠴⠦", "⠦⠧", "⠧⠇", "⠇⠏", "⠏⠋"],
            frame,
        ),
        Animation::Wait => (&["⡁⢈", "⠆⠰", "⠰⠆", "⢈⡁", "⠰⠆", "⠆⠰"], frame / 2),
        Animation::Upload => (&["⣀⣀", "⠤⠤", "⠒⠒", "⠉⠉"], frame / 2),
        Animation::Download => (&["⠉⠉", "⠒⠒", "⠤⠤", "⣀⣀"], frame / 2),
        Animation::Install => (&progress, frame),
        Animation::Uninstall => return progress[progress.len() - 1 - frame % progress.len()],
        Animation::Update => (&["⠋⠙", "⠙⠸", "⠸⠴", "⠴⠦", "⠦⠇", "⠇⠋"], frame),
        Animation::Delete => (&["⣿⣿", "⣶⣶", "⠶⠶", "⠤⠤", "⠄⠄", "⠀⠀"], frame),
        Animation::Sync => (&["⣀⠉", "⠤⠒", "⠒⠤", "⠉⣀", "⠒⠤", "⠤⠒"], frame),
        Animation::Search => (&["⠉⠀", "⠒⠀", "⠤⠀", "⣀⠀", "⠀⣀", "⠀⠤", "⠀⠒", "⠀⠉"], frame),
        Animation::Start => (&["⡇⠀", "⡷⠀", "⡷⠆", "⡷⠆"], frame / 3),
        Animation::Stop => (&["⣿⣿", "⣏⣹"], frame / 5),
        Animation::Copy => (
            &["⣿⠀", "⣿⠁", "⣿⠃", "⣿⠇", "⣿⡇", "⣿⣇", "⣿⣧", "⣿⣷", "⣿⣿"],
            frame / 2,
        ),
        Animation::Move => (
            &["⣿⠀", "⣷⠁", "⣧⠃", "⣇⠇", "⡇⡇", "⠇⣇", "⠃⣧", "⠁⣷", "⠀⣿"],
            frame / 2,
        ),
    };
    frames[frame % frames.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_animations_show_direction_and_progress() {
        for (action, indices, expected) in [
            (
                "wait",
                vec![0, 2, 4, 6, 8, 10, 12],
                vec!["⡁⢈", "⠆⠰", "⠰⠆", "⢈⡁", "⠰⠆", "⠆⠰", "⡁⢈"],
            ),
            (
                "upload",
                vec![0, 2, 4, 6, 8],
                vec!["⣀⣀", "⠤⠤", "⠒⠒", "⠉⠉", "⣀⣀"],
            ),
            (
                "download",
                vec![0, 2, 4, 6, 8],
                vec!["⠉⠉", "⠒⠒", "⠤⠤", "⣀⣀", "⠉⠉"],
            ),
            (
                "install",
                vec![0, 7, 8, 15, 16],
                vec!["⠁⠀", "⣿⠀", "⣿⠁", "⣿⣿", "⠁⠀"],
            ),
            ("remove", vec![0, 1, 5, 6], vec!["⣿⣿", "⣶⣶", "⠀⠀", "⣿⣿"]),
            (
                "uninstall",
                vec![0, 7, 8, 15, 16],
                vec!["⣿⣿", "⣿⠁", "⣿⠀", "⠁⠀", "⣿⣿"],
            ),
            ("update", vec![0, 1, 5, 6], vec!["⠋⠙", "⠙⠸", "⠇⠋", "⠋⠙"]),
            ("delete", vec![0, 1, 5, 6], vec!["⣿⣿", "⣶⣶", "⠀⠀", "⣿⣿"]),
            ("sync", vec![0, 1, 3, 6], vec!["⣀⠉", "⠤⠒", "⠉⣀", "⣀⠉"]),
            ("search", vec![0, 3, 4, 8], vec!["⠉⠀", "⣀⠀", "⠀⣀", "⠉⠀"]),
            (
                "start",
                vec![0, 3, 6, 9, 12],
                vec!["⡇⠀", "⡷⠀", "⡷⠆", "⡷⠆", "⡇⠀"],
            ),
            ("stop", vec![0, 5, 10], vec!["⣿⣿", "⣏⣹", "⣿⣿"]),
            (
                "copy",
                vec![0, 2, 8, 16, 18],
                vec!["⣿⠀", "⣿⠁", "⣿⡇", "⣿⣿", "⣿⠀"],
            ),
            (
                "move",
                vec![0, 2, 8, 16, 18],
                vec!["⣿⠀", "⣷⠁", "⡇⡇", "⠀⣿", "⣿⠀"],
            ),
        ] {
            let display = DisplayMessages::new(Some(action), None).unwrap();
            let frames: Vec<_> = indices
                .into_iter()
                .map(|index| spinner_frame(display.animation, index))
                .collect();
            assert_eq!(frames, expected, "{action}");
        }
    }

    #[test]
    fn remove_and_delete_use_the_same_animation() {
        let delete = DisplayMessages::new(Some("delete"), None)
            .unwrap()
            .animation;
        for action in ["remove", "R"] {
            let remove = DisplayMessages::new(Some(action), None).unwrap().animation;
            for frame in 0..24 {
                assert_eq!(spinner_frame(remove, frame), spinner_frame(delete, frame));
            }
        }
    }

    #[test]
    fn wait_animation_is_symmetric_in_every_frame() {
        for frame in 0..12 {
            let dots: Vec<_> = spinner_frame(Animation::Wait, frame)
                .chars()
                .map(|character| u32::from(character) - 0x2800)
                .collect();
            let left = dots[0];
            let reflected = ((left & 0x07) << 3)
                | ((left & 0x38) >> 3)
                | ((left & 0x40) << 1)
                | ((left & 0x80) >> 1);
            assert_eq!(dots[1], reflected);
        }
    }

    #[test]
    fn wait_and_transfer_animations_show_four_dots_in_every_frame() {
        for animation in [Animation::Wait, Animation::Upload, Animation::Download] {
            for frame in 0..12 {
                let dots: u32 = spinner_frame(animation, frame)
                    .chars()
                    .map(|character| (u32::from(character) - 0x2800).count_ones())
                    .sum();
                assert_eq!(dots, 4);
            }
        }
    }

    #[test]
    fn dot_animations_use_two_characters_per_frame() {
        let display = DisplayMessages::new(None, None).unwrap();
        let animations = [
            display.animation,
            Animation::Wait,
            Animation::Upload,
            Animation::Download,
            Animation::Install,
            Animation::Uninstall,
            Animation::Update,
            Animation::Delete,
            Animation::Sync,
            Animation::Search,
            Animation::Start,
            Animation::Stop,
            Animation::Copy,
            Animation::Move,
        ];
        for animation in animations {
            for frame in 0..32 {
                assert_eq!(spinner_frame(animation, frame).chars().count(), 2);
            }
        }
        assert_ne!(
            spinner_frame(display.animation, 0),
            spinner_frame(display.animation, 1)
        );
    }
}
