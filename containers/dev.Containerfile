FROM docker.io/library/rust:trixie

# https://github.com/pgcentralfoundation/pgrx#system-requirements
RUN apt-get update && apt-get install -y \
    git \
    clang llvm libclang-dev \
    build-essential libreadline-dev zlib1g-dev flex bison libxml2-dev libxslt-dev libssl-dev libxml2-utils xsltproc ccache pkg-config libicu-dev

# Setup dev user
ARG USERNAME=dev
ARG USER_UID=10001
ARG USER_GID=$USER_UID

RUN adduser \
    --disabled-password \
    --gecos "" \
    --home "/home/${USERNAME}" \
    --shell "/bin/bash" \
    --uid "${USER_UID}" \
    "${USERNAME}"


USER $USERNAME
WORKDIR /home/$USERNAME
ENV LANG=C.UTF-8
RUN cargo install --locked --version 0.20.1 cargo-pgrx && cargo pgrx init --pg19 download
