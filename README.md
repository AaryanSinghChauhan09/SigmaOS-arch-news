# SigmaOS-arch-news

SigmaOS arch-news component - Arch news feed and announcement management.

## Features

- News feed management with author tracking
- Recent news listing with configurable limit
- News item validation (title, URL required)
- JSON persistence at `$XDG_STATE_HOME/sigmaos/arch-news.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-arch-news add <id> <title> <url> <author> [content]
sigmaos-arch-news remove <id>
sigmaos-arch-news list
sigmaos-arch-news recent [limit]
sigmaos-arch-news save
sigmaos-arch-news load
```

## License

GPL-3.0-or-later
