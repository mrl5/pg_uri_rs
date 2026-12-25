ARG PG_MAJOR=18
ARG DISTRO=trixie
FROM ghcr.io/cloudnative-pg/postgresql:${PG_MAJOR}-minimal-${DISTRO} AS package
ARG PG_MAJOR
ARG DISTRO
ARG EXT_VERSION
ARG TARGETARCH
USER 0
COPY packages/ /tmp/packages/
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        "/tmp/packages/postgresql-${PG_MAJOR}-pg-uri-rs_${EXT_VERSION}_${DISTRO}_${TARGETARCH}.deb" \
    && mkdir -p /extension/lib /extension/share/extension /extension/licenses/pg_uri_rs \
    && cp /usr/lib/postgresql/${PG_MAJOR}/lib/pg_uri_rs.so /extension/lib/ \
    && cp /usr/share/postgresql/${PG_MAJOR}/extension/pg_uri_rs* /extension/share/extension/
COPY LICENSE /extension/licenses/pg_uri_rs/LICENSE

# Test the ImageVolume layout, not just the package's system installation.
FROM ghcr.io/cloudnative-pg/postgresql:${PG_MAJOR}-minimal-${DISTRO} AS tested
ARG PG_MAJOR
ARG EXT_VERSION
ENV PATH="/usr/lib/postgresql/${PG_MAJOR}/bin:${PATH}"
COPY --from=package /extension/ /extension/
USER postgres
RUN set -eu; \
    initdb -D /tmp/pg-uri-test --auth=trust; \
    trap 'pg_ctl -D /tmp/pg-uri-test -m immediate stop >/dev/null 2>&1 || true' EXIT; \
    pg_ctl -D /tmp/pg-uri-test -l /tmp/pg-uri-test.log \
        -o "-k /tmp -c listen_addresses='' -c extension_control_path=/extension/share -c dynamic_library_path=/extension/lib" -w start; \
    psql -h /tmp -d postgres -v ON_ERROR_STOP=1 -c 'CREATE EXTENSION pg_uri_rs'; \
    test "$(psql -h /tmp -d postgres -Atc "SELECT extversion FROM pg_extension WHERE extname = 'pg_uri_rs'")" = "${EXT_VERSION}"

FROM scratch
COPY --from=tested /extension/ /
USER 65532:65532
