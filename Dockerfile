# Stage 1: Build the Vue.js Frontend
FROM node:20 AS ui-builder
WORKDIR /app/ui
COPY ui/package*.json ./
RUN npm install
COPY ui/ ./
RUN npm run build

# Stage 2: Build the Rust Backend
FROM rust:1.75 AS rust-builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY privaxy/Cargo.toml privaxy/
COPY privaxy/src privaxy/src
# Create a dummy UI dist directory so include_dir macro succeeds
# We'll copy the actual files right after
RUN mkdir -p ui/dist
COPY --from=ui-builder /app/ui/dist ./ui/dist

WORKDIR /app/privaxy
RUN cargo build --release

# Stage 3: Final Runtime Image
FROM ubuntu:24.04
WORKDIR /app

RUN apt-get update && apt-get install -y openssl ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=rust-builder /app/target/release/privaxy /usr/local/bin/privaxy

EXPOSE 8000
EXPOSE 8100

CMD ["privaxy"]
