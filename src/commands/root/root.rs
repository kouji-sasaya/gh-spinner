// src/commands/root/root.rs
// RootCommand: すべてのサブコマンドを統括する Invoker
// Composite パターンを採用し、内部に複数の CliCommand を保持します

use crate::traits::cli_command::CliCommand;
use clap::ArgMatches;
use std::error::Error;

/// RootCommand: すべてのサブコマンドを統括する Invoker
/// Composite パターンを採用し、内部に複数の CliCommand を保持します
pub struct RootCommand {
    /// 各サブコマンドへの参照（Box<dyn CliCommand> で多態性を実現）
    handlers: Vec<Box<dyn CliCommand>>,
}

impl RootCommand {
    /// 新しい RootCommand を作成
    /// handlers には各サブコマンドを登録します
    pub fn new(handlers: Vec<Box<dyn CliCommand>>) -> Self {
        RootCommand { handlers }
    }
}

impl CliCommand for RootCommand {
    /// このコマンドの名前を返す
    fn name(&self) -> &'static str {
        "spinner"
    }

    /// このコマンドの説明文を返す
    fn about(&self) -> &'static str {
        "Spinner commands"
    }

    /// サブコマンドを含む CLI 定義を生成する
    fn command(&self) -> clap::Command {
        // 完全修飾で clap::Command を記述
        // トップレベルのコマンドを作成し、すべての handlers を subcommand として追加
        let mut app = clap::Command::new(self.name())
            .about(self.about())
            .version("0.1.0")
            // disable automatic "help" subcommand at top level; keep -h/--help
            .disable_help_subcommand(true);

        // 各 handler の command() を subcommand として追加
        // これにより動的にコマンドツリーが構築されます
        for handler in &self.handlers {
            app = handler.add(app);
        }

        app
    }

    /// 引数に応じて適切なサブコマンドを実行する
    fn execute(&self, matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
        // サブコマンド名を取得
        match matches.subcommand() {
            Some((subcommand_name, sub_matches)) => {
                // 該当する handler を探して実行
                // handlers の中から name() が一致するものを探します
                for handler in &self.handlers {
                    if handler.name() == subcommand_name {
                        // 見つかった handler の execute を呼び出す
                        // sub_matches（サブコマンドの ArgMatches）を渡します
                        return handler.execute(sub_matches);
                    }
                }
                // 該当する handler が見つからない場合（通常は起こらない）
                eprintln!("Unknown subcommand: {}", subcommand_name);
                self.command().print_help()?;
                println!();
            }
            None => {
                // サブコマンドが指定されていない場合はヘルプを表示
                self.command().print_help()?;
                println!();
            }
        }
        Ok(())
    }
}
