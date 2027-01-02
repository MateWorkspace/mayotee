FROM rust:1.99-slim-bookworm AS build

RUN apt-get update \
    && apt-get install --yes --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app/backend

COPY proto /app/proto
COPY backend/Cargo.toml backend/Cargo.lock ./
RUN mkdir -p src \
    && printf 'fn main() {}\n' > src/main.rs \
    && printf 'pub fn placeholder() {}\n' > src/lib.rs \
    && cargo build --release \
    && rm -rf src

COPY backend/database ./database
COPY backend/src ./src
RUN touch src/main.rs src/lib.rs \
    && cargo build --release \
    && strip target/release/backend

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin mayotee

COPY --from=build /app/backend/target/release/backend /usr/local/bin/mayotee-backend

USER mayotee

ENV MAYOTEE_BE_HTTP_ADDR=0.0.0.0:8080
ENV MAYOTEE_BE_GRPC_ADDR=0.0.0.0:9090
EXPOSE 8080 9090

ENTRYPOINT ["/usr/local/bin/mayotee-backend"]
