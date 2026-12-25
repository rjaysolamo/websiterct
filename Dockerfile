# syntax=docker/dockerfile:1

# Build both the Leptos server binary and the browser-side WASM bundle.
FROM rust:1.88-bookworm AS builder

WORKDIR /app

RUN rustup target add wasm32-unknown-unknown \
    && cargo install cargo-leptos --locked

COPY . .

RUN cargo leptos build --release

# Keep the runtime image small: only the server binary and generated site assets.
FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/server/release/rjay-portfolio /usr/local/bin/rjay-portfolio
COPY --from=builder /app/target/site /app/target/site
COPY --from=builder /app/Cargo.toml /app/Cargo.toml

ENV HOST=0.0.0.0
ENV PORT=10000
ENV LEPTOS_SITE_ROOT=target/site
ENV LEPTOS_SITE_PKG_DIR=pkg

EXPOSE 10000

CMD ["/usr/local/bin/rjay-portfolio"]
