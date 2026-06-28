# Runner stage
FROM debian:bookworm-slim

# Install runtime dependencies (OpenSSL, certificates, etc.)
RUN apt-get update && apt-get install -y \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy the precompiled binary from local target/release
COPY ./target/release/compute-node /usr/local/bin/compute-node

# Run the binary
CMD ["/usr/local/bin/compute-node"]
