# Stage 1: Build the Vue.js Frontend
FROM node:20-alpine AS ui-builder
WORKDIR /app/ui
COPY ui/package*.json ./
RUN npm install
COPY ui/ ./
RUN npm run build

# Stage 2: Build the Rust Backend
FROM rust:1.75-alpine AS rust-builder
WORKDIR /app
# Install build dependencies including musl-dev for static compilation
RUN apk add --no-cache musl-dev pkgconfig openssl-dev

COPY Cargo.toml Cargo.lock ./
COPY privaxy/Cargo.toml privaxy/
COPY privaxy/src privaxy/src
# Create a dummy UI dist directory so include_dir macro succeeds
# We'll copy the actual files right after
RUN mkdir -p ui/dist
COPY --from=ui-builder /app/ui/dist ./ui/dist

WORKDIR /app/privaxy
RUN RUSTFLAGS="-C target-feature=-crt-static" cargo build --release

# Stage 3: Final Runtime Image
FROM alpine:3.19
WORKDIR /app

RUN apk add --no-cache libgcc openssl ca-certificates

COPY --from=rust-builder /app/target/release/privaxy /usr/local/bin/privaxy

EXPOSE 8000
EXPOSE 8100

CMD ["privaxy"]
