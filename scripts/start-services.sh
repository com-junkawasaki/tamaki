#!/bin/bash

# Start Services Script
# This script starts the external GNN and Teacher services for the actor system

set -e

echo "Starting Actor Services..."

# Function to wait for a service to be ready
wait_for_service() {
    local host=$1
    local port=$2
    local service_name=$3
    local max_attempts=30
    local attempt=1

    echo "Waiting for $service_name on $host:$port..."

    while [ $attempt -le $max_attempts ]; do
        if nc -z $host $port 2>/dev/null; then
            echo "$service_name is ready!"
            return 0
        fi
        echo "Attempt $attempt/$max_attempts: $service_name not ready yet..."
        sleep 1
        ((attempt++))
    done

    echo "ERROR: $service_name failed to start within $max_attempts seconds"
    return 1
}

# Build the services
echo "Building services..."
cargo build --release --bin gnn-service --bin teacher-service

# Start GNN service in background
echo "Starting GNN service..."
./target/release/gnn-service &
GNN_PID=$!

# Wait for GNN service to be ready
wait_for_service "127.0.0.1" "8080" "GNN Service"

# Start Teacher service in background
echo "Starting Teacher service..."
./target/release/teacher-service &
TEACHER_PID=$!

# Wait for Teacher service to be ready
wait_for_service "127.0.0.1" "8081" "Teacher Service"

echo ""
echo "🎉 All services are running!"
echo "GNN Service:     127.0.0.1:8080 (PID: $GNN_PID)"
echo "Teacher Service: 127.0.0.1:8081 (PID: $TEACHER_PID)"
echo ""
echo "Press Ctrl+C to stop all services"

# Wait for interrupt
trap "echo 'Stopping services...'; kill $GNN_PID $TEACHER_PID 2>/dev/null; exit" INT
wait
