# Multi-stage builder commented out for ultra-fast builds using the local precompiled binary.
# If you want to compile from source inside Docker, uncomment the block below and adjust the COPY command.
#
# FROM docker.io/paritytech/ci-unified:latest as builder
# WORKDIR /polkadot
# COPY . /polkadot
# ENV CARGO_BUILD_JOBS=2
# ENV WASM_BUILD_RUSTFLAGS="-C link-arg=--import-undefined"
# RUN cargo fetch
# RUN cargo build --locked --release --jobs 2

FROM debian:bookworm-slim

# Install standard runtime dependencies (libstdc++6, certificates, etc.)
RUN apt-get update && apt-get install -y \
    libstdc++6 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY ./target/release/solochain-template-node /usr/local/bin

USER root
RUN useradd -m -u 1001 -U -s /bin/sh -d /polkadot polkadot && \
	mkdir -p /data /polkadot/.local/share && \
	chown -R polkadot:polkadot /data && \
	ln -s /data /polkadot/.local/share/polkadot && \
# check if executable works in this container
	/usr/local/bin/solochain-template-node --version

USER polkadot

EXPOSE 30333 9933 9944 9615
VOLUME ["/data"]

ENTRYPOINT ["/usr/local/bin/solochain-template-node"]
