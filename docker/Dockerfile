FROM --platform=linux/amd64 rust:1.78-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown

WORKDIR /workspace
COPY Cargo.toml Cargo.lock* ./
COPY contracts/ contracts/

RUN cargo build --target wasm32-unknown-unknown --release --package amm-pool

FROM scratch AS wasm-artifacts
COPY --from=builder /workspace/target/wasm32-unknown-unknown/release/amm_pool.wasm /amm_pool.wasm

FROM --platform=linux/amd64 stellar/soroban-tools:latest AS runtime
COPY --from=builder /workspace/target/wasm32-unknown-unknown/release/amm_pool.wasm /opt/soroban/amm_pool.wasm
ENTRYPOINT ["soroban"]
CMD ["--help"]
