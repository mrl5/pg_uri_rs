# base
ARG DISTRO=trixie
FROM docker.io/library/rust:${DISTRO} AS builder-base
RUN apt-get update \
    && apt-get install -y --no-install-recommends postgresql-common \
    && echo | /usr/share/postgresql-common/pgdg/apt.postgresql.org.sh \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
        # pgrx deps
        libclang-dev build-essential libreadline-dev zlib1g-dev flex bison \
        libxml2-dev libxslt-dev libssl-dev libxml2-utils xsltproc ccache \
        pkg-config \
        git ca-certificates
WORKDIR /app
COPY rust-toolchain.toml /app/
RUN rustup toolchain install \
    && cargo install --locked --version 0.20.1 cargo-pgrx

# PostgreSQL 18.x
FROM builder-base AS pg18
ARG PG_MAJOR=18
ARG TARGETARCH
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        postgresql-${PG_MAJOR} postgresql-server-dev-${PG_MAJOR} \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY rust-toolchain.toml Cargo.lock Cargo.toml pg_uri_rs.control LICENSE /app/
COPY src/ /app/src/
COPY sql/ /app/sql/
COPY .cargo/ /app/.cargo/
RUN cargo pgrx init --pg${PG_MAJOR} $(which pg_config) \
    && cargo pgrx package \
        --pg-config="$(which pg_config)" \
        --out-dir="/out/${TARGETARCH}/pg${PG_MAJOR}"

# PostgreSQL 19.x
FROM builder-base AS pg19
ARG PG_MAJOR=19
ARG TARGETARCH
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        postgresql-${PG_MAJOR} postgresql-server-dev-${PG_MAJOR} \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY rust-toolchain.toml Cargo.lock Cargo.toml pg_uri_rs.control LICENSE /app/
COPY src/ /app/src/
COPY sql/ /app/sql/
COPY .cargo/ /app/.cargo/
RUN cargo pgrx init --pg${PG_MAJOR} $(which pg_config) \
    && cargo pgrx package \
        --pg-config="$(which pg_config)" \
        --out-dir="/out/${TARGETARCH}/pg${PG_MAJOR}"

# collector
FROM scratch AS artifacts
ARG TARGETARCH
COPY --from=pg18 /out/${TARGETARCH}/pg18/ /${TARGETARCH}/pg18/
COPY --from=pg19 /out/${TARGETARCH}/pg19/ /${TARGETARCH}/pg19/
