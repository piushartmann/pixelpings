FROM rust:1-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --locked --release

FROM gcr.io/distroless/cc-debian12:nonroot

WORKDIR /app
COPY --from=builder /app/target/release/pixelpings /usr/local/bin/pixelpings
COPY Mafia-bit.png ./Mafia-bit.png

ENTRYPOINT ["/usr/local/bin/pixelpings"]