# gh-spinner

A GitHub CLI extension for spinner commands.

## How to this command


gh extension create を実行して、コマンド(gh-spinner)を入力します。

Rust 言語でコマンド作成するので、Rust を選択します。

```bash
$ gh extension create
? Extension name: gh-spinner
? What kind of extension? Other Precompiled (C++, Rust, etc)
```

GitHGub copilopt のエージェントに、以下を指示します。

<!--ここで、SPECSHEAT.mdを参照-->
-->
## Specification (参照)

詳細な設計・仕様はリポジトリ内の SPECSHEAT.md を参照してください。

- ローカルファイル: [SPECSHEAT.md](SPECSHEAT.md)
- 要点（抜粋）:
  - 提供コマンド: gh spinner run -- <command> [args...]
  - 配布: release アーティファクトにバイナリ + data/ を同梱
  - ビルド: just build を使用して dist/<target> を作成
  - 実行時: 実行ファイル隣の data/ を優先して読み込む

（詳細は SPECSHEAT.md を参照してください）

## Installation

To install this GitHub CLI extension, run:

```bash
gh extension install kouji-sasaya/gh-spinner
```

## Usage

```bash
gh spinner [command] [options]
gh spinner run -- apt update
gh spinner run --message "Updating..." -- apt update
gh spinner run --action install --message "curl" -- apt install curl
gh spinner run -x -- apt update
gh spinner demo
gh spinner demo --duration 2
```

`demo` previews all action spinners in sequence without running an external
command or writing a log, starting with `wait`, `copy`, and `move`.
Each action is displayed for five seconds by default;
`--duration` changes this to a positive whole number of seconds. Each action uses
a sample target; the optional `--message` overrides it for every action.

`cat` remains available as an alias for `run`. Without `--action`, the message
is retained in the final status, for example
`🎉 Done: Updating...` or `❌ Failed: Updating...`.
Without `--message`, the default message is `Running command`.

`--action` selects action-specific status text: `wait`, `upload`,
`download`, `install`, `remove`, `uninstall`, `update`, `delete`, `sync`,
`search`, `start`, `stop`, `copy`, or `move`. The original `W`, `U`, `D`, `I`, and `R`
values remain supported as aliases. With an action, `--message` specifies the
optional target. For example, `--action install --message "curl"` displays
`Installing: curl` while running, then `🎉 Install completed: curl` on success
or `❌ Install failed: curl` on failure. Without a target, it displays
`Installing...` while running and `🎉 Install completed` on success. Actions
only affect the display; they do not change the command being executed.
The animations use two Braille characters: wait pulses four symmetric dots,
upload and download move four dots upward and downward, while install
fills a pattern and uninstall clears it. Start forms a right-pointing play symbol,
while stop pulses a square. Copy duplicates dots, while move transfers them.
Remove and delete share an animation; update, sync, and search each have their own.
In English, "remove" means taking something away, while "delete" generally means
erasing it; the terms can overlap depending on context.

The command and its standard output and standard error are appended to `./log.txt`.
With `-x` or `--xtrace`, standard output is also displayed as it is produced; the spinner is
temporarily hidden while an unfinished output line is being written.
Standard error is also displayed after the command finishes. Command arguments,
including any sensitive values, are recorded in the log.

### Commands




<!-- Add your specific commands here -->

## Development

### Prerequisites

- [GitHub CLI](https://cli.github.com/) installed
- [just](https://github.com/casey/just) installed

### Building

This extension uses `just` to create platform-specific binaries:

```bash
just build
```

The `just build` recipe will generate binaries in `dist/<platform>-<arch>[.exe]` format.

### Project Structure

```
.
├── .github/
│   └── workflows/
│       └── release.yml    # GitHub Actions workflow for releases
├── justfile              # Build recipe for creating binaries
└── README.md             # This file
```

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Release Process

This extension uses GitHub Actions for automated releases. When you push a tag starting with `v` (e.g., `v1.0.0`), the release workflow will automatically:

1. Build the extension using `just build`
2. Create platform-specific binaries
3. Publish a new release

To create a new release:

```bash
git tag v1.0.0
git push origin v1.0.0
```

## License

<!-- Add your license information here -->

## Support

If you encounter any issues or have questions, please [open an issue](../../issues) on GitHub.