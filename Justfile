
check:
    cargo check --all-features

test:
    cargo test --lib --all-features

coverage:
    cargo tarpaulin --features chrono
