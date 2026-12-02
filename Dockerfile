# syntax=docker/dockerfile:1
FROM node:24.11.0-bookworm@sha256:e5bbac0e9b8a6e3b96a86a82bbbcf4c533a879694fd613ed616bae5116f6f243 AS node

FROM rust:1.99.0-bookworm@sha256:114c7a4425406451c2866b6aafe69fe29b1b298832db1277d411ac73c82d04d6 AS development

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl git pkg-config libssl-dev sqlite3 \
    && rm -rf /var/lib/apt/lists/*
RUN rustup component add rustfmt clippy

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

ENV CARGO_TARGET_DIR=/app/target \
    CARGO_BUILD_JOBS=2
WORKDIR /app
RUN mkdir -p /data
COPY docker/start.sh /usr/local/bin/wedding-start
COPY docker/healthcheck.sh /usr/local/bin/wedding-healthcheck
EXPOSE 8000 5173
ENTRYPOINT ["sh", "/usr/local/bin/wedding-start"]
CMD ["develop"]
