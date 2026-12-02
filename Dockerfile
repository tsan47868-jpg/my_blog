FROM rust:1-bookworm AS builder
WORKDIR /app

# Build dependencies first so source edits do not recompile the whole tree.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home --uid 10001 app
WORKDIR /app
COPY --from=builder /app/target/release/between-homes /app/between-homes
COPY posts ./posts
COPY static ./static

ENV PORT=8080
EXPOSE 8080
USER app
CMD ["/app/between-homes"]
