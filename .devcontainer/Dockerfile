# Start from the official VS Code Rust development image (based on Debian Bookworm)
FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

# Install additional system dependencies required for Substrate (Polkadot SDK) compilation.
# - clang & libclang-dev: Required for compiling C/C++ bindings (bindgen).
# - protobuf-compiler: Required for generating serialization code (SCALE codec).
# - pkg-config & libssl-dev: Required for compiling crates that link to OpenSSL.
# - cmake & build-essential: Essential build tools.
RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends \
        clang \
        libclang-dev \
        protobuf-compiler \
        pkg-config \
        libssl-dev \
        build-essential \
        cmake \
        git \
    && apt-get clean && rm -rf /var/lib/apt/lists/*

# Set standard environment variables for Rust compilers to locate system tools
ENV PROTOC=/usr/bin/protoc

# Switch to the pre-configured non-root user "vscode" to install Rust components and CLI
USER vscode

# Pre-install Rust target and tooling components required by the Polkadot SDK
RUN rustup target add wasm32-unknown-unknown && \
    rustup component add rust-src rustc-dev

# Install the Antigravity CLI (agy) inside the container
RUN curl -fsSL https://antigravity.google/cli/install.sh | bash

# Add the Antigravity CLI installation directory to the system PATH
ENV PATH="/home/vscode/.local/bin:${PATH}"