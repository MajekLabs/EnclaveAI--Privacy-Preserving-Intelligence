# Multi-stage Dockerfile for EnclaveAI node-daemon
FROM rust:1.80-slim as builder

WORKDIR /usr/src/enclaveai
COPY Cargo.toml Cargo.lock ./
COPY contracts/ contracts/
COPY smart-contracts/ smart-contracts/
COPY node-daemon/ node-daemon/

RUN cargo build --release -p node-daemon

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/enclaveai/target/release/node-daemon /usr/local/bin/node-daemon

ENV RUST_LOG=info
ENTRYPOINT ["/usr/local/bin/node-daemon"]
