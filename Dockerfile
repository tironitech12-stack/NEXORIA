FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY apps/world-server apps/world-server
# As regras do jogo entram no binário e saem em /regras.
COPY docs/REGRAS.md docs/REGRAS.md
RUN cargo build --locked --release

# O servidor entrega estas cópias comprimidas a quem aceita: o jogo abre com cerca de 1/3 do download.
FROM debian:bookworm-slim AS web
RUN apt-get update && apt-get install -y --no-install-recommends brotli && rm -rf /var/lib/apt/lists/*
COPY web /web
RUN cd /web && for f in index.wasm index.pck index.js index.html; do gzip -9 -k "$f" && brotli -q 11 -k "$f" || exit 1; done

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates python3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/world-server /app/world-server
COPY scripts/advisor.py scripts/advisor.py
COPY --from=web /web /app/web
RUN test -s web/index.wasm && test -s web/index.pck && test -s web/index.js && test -s web/config.js && test -s web/index.wasm.br && test -s web/index.musica-menu.ogg
ENV PORT=8080
ENV NEXORIA_BIND=0.0.0.0
ENV NEXORIA_PUBLIC=1
ENV NEXORIA_WEB=/app/web
ENV NEXORIA_DB=/data/terra.sqlite
EXPOSE 8080
VOLUME ["/data"]
CMD ["/app/world-server"]
