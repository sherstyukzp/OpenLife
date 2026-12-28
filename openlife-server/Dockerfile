FROM rust:bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rustfmt.toml rust-toolchain.toml ./
COPY crates ./crates
RUN cargo build --release -p openlife-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/openlife-server /usr/local/bin/openlife-server
ENV DATA_DIR=/data
ENV BIND_ADDR=0.0.0.0:8787
VOLUME ["/data"]
EXPOSE 8787
CMD ["openlife-server"]
