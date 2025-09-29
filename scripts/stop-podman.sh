#!/bin/bash

# Tamaki Actor VM - Podman Compose Stop Script
# This script stops the autopoietic actor system

echo "⏹️  Stopping Tamaki Actor VM with Podman Compose..."

# Stop services
podman-compose down

echo "✅ Services stopped successfully"

# Optional: Clean up containers and images
echo ""
echo "🧹 Optional cleanup:"
echo "   • podman-compose down --volumes (remove volumes)"
echo "   • podman-compose down --rmi all (remove images)"
echo "   • podman system prune -a (clean up all unused containers, images, volumes)"
