# Stage 1: Build Leptos WASM + Tailwind CSS Frontend
FROM rust:1.83-bookworm AS frontend-builder
RUN rustup target add wasm32-unknown-unknown \
    && cargo install trunk --locked
WORKDIR /app
COPY Cargo.toml Trunk.toml tailwind.config.js index.html ./
COPY src ./src
RUN trunk build --release

# Stage 2: Build Axum + SQLx Backend
FROM rust:1.83-bookworm AS backend-builder
WORKDIR /app/backend
COPY backend/Cargo.toml ./
COPY backend/migrations ./migrations
COPY backend/src ./src
RUN cargo build --release

# Stage 3: Minimal Production Runtime (Single Container for Railway / Render)
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=backend-builder /app/backend/target/release/pyq-notebook-backend /usr/local/bin/pyq-notebook-backend
COPY --from=frontend-builder /app/dist /app/dist

RUN mkdir -p /app/data /app/uploads

ENV PORT=8080
ENV DATABASE_URL=sqlite:///app/data/pyq_notebook.db?mode=rwc
ENV UPLOADS_DIR=/app/uploads
ENV STATIC_DIR=/app/dist

EXPOSE 8080
CMD ["pyq-notebook-backend"]
