default:
    @just --list

fmt-check:
    cargo fmt --check

lint:
    cargo clippy --all-targets -- -D warnings

test:
    cargo test --all-targets

ci:
    just fmt-check
    just lint
    just test

fmt:
    cargo fmt

fix:
    cargo clippy --fix --allow-staged

build:
    cargo build

build-release:
    cargo build --release
