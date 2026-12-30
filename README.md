# nerv-notes

NERV-01 themed terminal note-taking CLI written in Rust using `clap` and `serde_json`.

## Usage

```bash
cargo test
cargo run -- add "finish BVH tests"
cargo run -- list
cargo run -- purge 1
cargo run -- nuke
```

## Build

```bash
git clone https://github.com/XcrusoX/nerv-notes.git
cd nerv-notes
cargo build --release
```

## Behavior

- Stores notes as pretty-printed JSON at `~/.nerv_notes.json` using `BufReader` and `BufWriter`.
- Supports `add`, `list`, `purge <id>`, and `nuke` subcommands.
