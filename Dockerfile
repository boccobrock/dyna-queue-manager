# syntax=docker/dockerfile:1

FROM rust:1-slim-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked --bin dyna-queue-manager

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home appuser

COPY --from=builder /app/target/release/dyna-queue-manager /usr/local/bin/dyna-queue-manager

ENV BIND_ADDR=0.0.0.0 \
    PORT=3000 \
    RUST_LOG=info

EXPOSE 3000

USER 10001:10001

ENTRYPOINT ["/usr/local/bin/dyna-queue-manager"]
