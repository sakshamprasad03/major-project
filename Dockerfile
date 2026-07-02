# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM rust:1.78-slim AS builder

WORKDIR /app

# Install system deps for sqlx/OpenSSL
RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Cache dependency compilation separately from source
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release
RUN rm src/main.rs

# Build the real source
COPY src ./src
COPY migrations ./migrations
COPY config ./config

# Force recompile of the real binary
RUN touch src/main.rs
RUN cargo build --release

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update && apt-get install -y \
    ca-certificates libssl3 libpq5 \
    && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary
COPY --from=builder /app/target/release/iam-platform ./iam-platform

# Copy migrations and config (needed at runtime for sqlx migrate)
COPY --from=builder /app/migrations ./migrations
COPY --from=builder /app/config ./config

EXPOSE 8080

CMD ["./iam-platform"]
