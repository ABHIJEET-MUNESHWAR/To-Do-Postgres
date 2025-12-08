FROM rust:1.72-slim-bullseye AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y libpq-dev pkg-config ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release

FROM debian:bullseye-slim
RUN apt-get update && apt-get install -y libpq5 ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/todo-postgres /usr/local/bin/todo-postgres
ENV RUST_LOG=info
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/todo-postgres"]
