# Smithy Weather Rust Axum Example

This is a small reference project showing how to generate Smithy Rust client and server crates, then hook the generated server into Axum:

1. Keep the Smithy model in `models/models/weather.smithy`.
2. Generate a Rust client crate and Rust server crate with `models/smithy-build.json`.
3. Implement operation handlers with generated `weather_server::{input, output, error}` types.
4. Wrap the generated Smithy `Weather` service so Axum can route requests to it.

## Required Local Dependency

This project intentionally expects `smithy-rs` to be cloned inside the example repo:

```text
smithy-weather-example-rs/
  dependencies/
    smithy-rs/
```

Clone it before running codegen or Cargo builds:

```sh
mkdir -p dependencies
git clone https://github.com/smithy-lang/smithy-rs.git dependencies/smithy-rs
```

`dependencies/smithy-rs` is intentionally ignored by Git. Treat it like a local toolchain checkout, not source owned by this example.

The generated `weather-client` and `weather-server` crates use path dependencies like:

```text
../../../../../dependencies/smithy-rs/rust-runtime
```

That makes the example self-contained: users can see that the Smithy Rust runtime is a local checkout owned by this project.

## Build

Install prerequisites:

- Rust toolchain
- Java 21 JDK
- Smithy CLI on `PATH` - [Smithy CLI Install Guide](https://smithy.io/2.0/guides/smithy-cli/cli_installation.html)
- [smithy-rs](https://github.com/smithy-lang/smithy-rs) cloned at `dependencies/smithy-rs`

```sh
make publish-codegen-jar
make check
```

`make publish-codegen-jar` and `make check` both fail early with a clear message if `dependencies/smithy-rs/rust-runtime` is missing. `make check` runs Smithy codegen first, then `cargo check`.

Clean generated Rust and Smithy build output with:

```sh
make clean
```

This runs `cargo clean` and `smithy clean`.

## Scripts

This repo includes a few helper scripts for keeping Smithy codegen tied to the local `dependencies/smithy-rs` checkout:

- `scripts/prepare-smithy-rs-codegen.sh` publishes the local `smithy-rs` Rust codegen and runtime artifacts to Maven local. It derives the codegen artifact version from `dependencies/smithy-rs/gradle.properties`, patches known local POM metadata issues, and syncs `models/smithy-build.json`.
- `scripts/sync-smithy-build-codegen-version.sh` keeps `models/smithy-build.json` aligned with the local `smithy-rs` `codegenVersion`. `make smithy-build` runs this before invoking Smithy.
- `scripts/smithy-java21.sh` runs the installed Smithy CLI with Java 21 when available, avoiding mismatches with whatever Java the launcher would otherwise choose.

## Run

Terminal 1:

```sh
make run-server
```

Terminal 2:

```sh
make run-client
```

The server listens on `127.0.0.1:3000` by default. Override with:

```sh
WEATHER_ADDR=127.0.0.1:4000 cargo run --bin weather-server
WEATHER_ENDPOINT=http://127.0.0.1:4000 cargo run --bin weather-client
```

The generated crates live under `models/build/smithy/...` and should be treated as build output.
