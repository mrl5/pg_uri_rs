FROM docker.io/library/rust:trixie

RUN apt-get update \
    && apt-get install -y --no-install-recommends postgresql-common ca-certificates \
    && echo | /usr/share/postgresql-common/pgdg/apt.postgresql.org.sh

ENV PATH="/usr/lib/postgresql/19/bin:${PATH}"

# https://github.com/pgcentralfoundation/pgrx#system-requirements
RUN apt-get update && apt-get install -y \
    postgresql-19 postgresql-server-dev-19 \
    git sudo \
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

# Repair ownership after Dev Containers remaps the dev user's UID.
RUN printf '%s\n' \
        '#!/bin/sh' \
        'set -eu' \
        ': "${SUDO_UID:?Run through sudo}" "${SUDO_GID:?Run through sudo}"' \
        'chown -Rh "$SUDO_UID:$SUDO_GID" /usr/lib/postgresql/19/lib /usr/share/postgresql/19/extension' \
        > /usr/local/sbin/fix-pgrx-permissions \
    && chmod 755 /usr/local/sbin/fix-pgrx-permissions \
    && printf '%s ALL=(root) NOPASSWD: /usr/local/sbin/fix-pgrx-permissions\n' "${USERNAME}" \
        > /etc/sudoers.d/pgrx-permissions \
    && chmod 440 /etc/sudoers.d/pgrx-permissions \
    && visudo -cf /etc/sudoers.d/pgrx-permissions

# Allow pgrx tests to install extensions into the packaged PostgreSQL instance.
RUN chown "${USERNAME}" \
    "$(pg_config --pkglibdir)" \
    "$(pg_config --sharedir)/extension"

USER $USERNAME
WORKDIR /home/$USERNAME
ENV LANG=C.UTF-8
ENV CARGO_HOME="/home/${USERNAME}/.cargo"
ENV PATH="${CARGO_HOME}/bin:${PATH}"
RUN cargo install --locked --version 0.20.1 cargo-pgrx \
    && cargo pgrx init --pg19 "$(command -v pg_config)"
