#!/bin/bash

# Stop Services Script
# This script stops the external GNN and Teacher services

echo "Stopping Actor Services..."

# Kill GNN service
if pgrep -f "gnn-service" > /dev/null; then
    echo "Stopping GNN service..."
    pkill -f "gnn-service"
    echo "GNN service stopped."
else
    echo "GNN service not running."
fi

# Kill Teacher service
if pgrep -f "teacher-service" > /dev/null; then
    echo "Stopping Teacher service..."
    pkill -f "teacher-service"
    echo "Teacher service stopped."
else
    echo "Teacher service not running."
fi

echo "All services stopped."

