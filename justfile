fmt:
    cargo fmt

lint:
    cargo clippy --all-targets -- -D warnings

test:
    cargo test

bench:
    cargo bench

bench-save-baseline:
    cargo bench -- --save-baseline main

bench-compare:
    cargo bench -- --baseline main

check: fmt lint test

release-check: fmt lint test bench-compare
