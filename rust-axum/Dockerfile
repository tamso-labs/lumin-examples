FROM rust:1.96-slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src target/release/deps/axum_demo*
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/axum-demo /usr/local/bin/axum-demo
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/axum-demo"]
