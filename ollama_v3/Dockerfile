# --- Frontend stage: build the Ratzilla WASM app with trunk -----------------
FROM rust:1-slim-bookworm AS frontend
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add wasm32-unknown-unknown \
    && cargo install --locked trunk
WORKDIR /build/frontend
COPY frontend/ .
# Produces /build/frontend/dist (index.html + wasm + JS glue).
RUN trunk build --release

# --- Backend stage: build the axum server -----------------------------------
FROM rust:1-slim-bookworm AS backend
WORKDIR /build/backend
# Cache dependencies against the manifest first.
COPY backend/Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src
COPY backend/src ./src
RUN touch src/main.rs && cargo build --release

# --- Runtime stage ----------------------------------------------------------
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /build/backend/target/release/ollama_v3_backend /app/ollama_v3_backend
COPY --from=frontend /build/frontend/dist /app/dist

ENV OLLAMA_HOSTS=http://host.docker.internal:11434,http://ollama:11434
EXPOSE 8080
CMD ["/app/ollama_v3_backend"]
