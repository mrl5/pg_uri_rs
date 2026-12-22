test:
    cargo test
    cargo pgrx regress --resetdb

lint:
    cargo clippy --fix --allow-staged --allow-dirty
    cargo fmt --all
