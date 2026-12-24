test:
    cargo test
    cargo pgrx regress --resetdb

lint:
    cargo clippy --fix --allow-staged --allow-dirty
    cargo fmt --all

release:
    docker build -f ./containers/build.Containerfile --target artifacts --output type=local,dest=./artifacts .
