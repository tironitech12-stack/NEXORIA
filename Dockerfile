FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY apps/world-server apps/world-server
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates python3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/world-server /app/world-server
COPY scripts/advisor.py scripts/advisor.py
COPY web /app/web
RUN test -s web/index.wasm && test -s web/index.pck && test -s web/index.js && test -s web/config.js
ENV PORT=8080
ENV NEXORIA_BIND=0.0.0.0
ENV NEXORIA_PUBLIC=1
ENV NEXORIA_WEB=/app/web
ENV NEXORIA_DB=/data/terra.sqlite
EXPOSE 8080
VOLUME ["/data"]
CMD ["/app/world-server"]
