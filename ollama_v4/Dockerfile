# --- Build stage -------------------------------------------------------------
# edition 2024 needs Rust >= 1.85; the latest stable image satisfies that.
FROM rust:1-slim-bookworm AS builder
WORKDIR /build

# Cache dependencies: build a throwaway binary against just the manifest, so
# `cargo build` for the real sources only recompiles this crate.
COPY Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src

COPY src ./src
# Touch main.rs so cargo sees the real sources as newer than the cached build.
RUN touch src/main.rs && cargo build --release

# --- Runtime stage -----------------------------------------------------------
FROM debian:bookworm-slim
# reqwest (via ollama-rs) needs CA certs + OpenSSL at runtime.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /build/target/release/ollama_v4 /app/ollama_v4
COPY static /app/static

ENV OLLAMA_HOST=http://ollama:11434
EXPOSE 8080
CMD ["/app/ollama_v4"]
