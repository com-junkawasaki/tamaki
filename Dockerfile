# Use the official Rust image as a build environment.
# Specify the Rust version to ensure consistent builds.
FROM rust:1.78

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
