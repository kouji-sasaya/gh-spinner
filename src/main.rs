// src/main.rs
// gh-spinner のエントリポイント

mod commands;
mod traits;

use commands::root::root::RootCommand;
use commands::subcommands::demo::cmd::DemoCommand;
use commands::subcommands::run::cmd::RunCommand;
use std::process;
use traits::cli_command::CliCommand;

fn main() {
    // 各サブコマンドのインスタンスを作成
    // Box<dyn CliCommand> として格納することで、多態性を実現
    let handlers: Vec<Box<dyn CliCommand>> =
        vec![Box::new(RunCommand::new()), Box::new(DemoCommand::new())];

    // RootCommand (Invoker) を作成
    // handlers を渡すことで、すべてのサブコマンドを統括
    let root_cmd = RootCommand::new(handlers);

    // clap::Command を動的に構築
    // root_cmd.command() がすべてのサブコマンドを含むコマンドツリーを返す
    let app = root_cmd.command();

    // コマンドライン引数をパース
    let matches = app.get_matches();

    // コマンドを実行
    // matches を root_cmd.execute() に渡して、適切なハンドラに委譲
    if let Err(e) = root_cmd.execute(&matches) {
        // エラーが発生した場合はエラーメッセージを表示して終了
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}
