# Stage 1: Builder
# Use the official Rust image as a build environment.
# Specify the Rust version to ensure consistent builds.
FROM rust:1.78 as builder

# Create a new empty workspace in the build environment.
WORKDIR /usr/src/tamaki
COPY . .

# Install dependencies needed for building
RUN apt-get update && apt-get install -y protobuf-compiler

# Build all binaries in release mode.
# This will compile gnn-service, teacher-service, vm-cli, etc.
RUN cargo build --release --workspace

# Stage 2: Final image
# Use a slim Debian image for a smaller final container size.
FROM debian:bullseye-slim

# Install necessary runtime dependencies.
RUN apt-get update && apt-get install -y libprotobuf-dev && rm -rf /var/lib/apt/lists/*

# Copy the compiled binaries from the builder stage.
COPY --from=builder /usr/src/tamaki/target/release/gnn-service /usr/local/bin/gnn-service
COPY --from=builder /usr/src/tamaki/target/release/teacher-service /usr/local/bin/teacher-service
COPY --from=builder /usr/src/tamaki/target/release/vm-cli /usr/local/bin/vm-cli

# Set the entrypoint for the container (can be overridden in docker-compose).
# Default to starting the GNN service.
CMD ["gnn-service"]
