test:
    cargo test
    cargo pgrx regress

lint:
    cargo clippy --fix --allow-staged --allow-dirty
    cargo fmt --all
