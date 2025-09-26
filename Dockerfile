# Use the nightly Rust image as a build environment to support edition2024.
# The nightly version is required for edition2024 support.
FROM rustlang/rust:nightly

# Install dependencies needed for building
RUN apt-get update && apt-get install -y protobuf-compiler

# Create a new empty workspace in the build environment.
WORKDIR /usr/src/tamaki
COPY . .

# Build all binaries in release mode.
# This will compile gnn-service, teacher-service, vm-cli, etc.
RUN cargo build --release --workspace

# Set the entrypoint for the container (can be overridden in docker-compose).
# Default to starting the GNN service.
CMD ["./target/release/gnn-service"]
