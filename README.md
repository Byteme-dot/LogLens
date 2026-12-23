# LogLens

A lightweight command-line log analyzer built using Rust.

## Overview

LogLens is a command-line application designed to read and analyze application log files. It aims to simplify the process of inspecting logs and identifying useful information such as errors, warnings and application events.

## Current Features

- [x] Read `.log` files.
- [x] Display file contents in the terminal.
- [x] Handle file-reading errors.
- [ ] Parse individual log entries.
- [ ] Filter logs by severity.
- [ ] Search logs by keywords.
- [ ] Generate log statistics.
- [ ] Export reports as JSON and CSV.

## Technology Stack

- Rust
- Cargo
- Rust Standard Library (`std::fs`)

## Project Structure

```text
LogLens/
├── src/
│   └── main.rs
├── test-data/
│   └── sample.log
├── Cargo.toml
├── Cargo.lock
├── README.md
└── .gitignore
```

## Running Locally

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/LogLens.git
cd LogLens
```

Run the application:

```bash
cargo run
```

The application currently reads the sample log file located at `test-data/sample.log`.

## Example Output

```text
LogLens - Log Analyzer
-----------------------
Successfully loaded log file!

2026-12-20 10:00:01 INFO Server started
2026-12-20 10:00:02 INFO Database connected
```

## Current Development Status

**Milestone 1: Basic Log File Reader**

Implemented using Rust's standard filesystem library and explicit error handling through `Result`.

## Future Plans

- Structured log parsing.
- Severity-based filtering.
- Keyword searching.
- Statistical analysis.
- JSON and CSV report generation.
- Performance improvements and benchmarking.

## License

MIT