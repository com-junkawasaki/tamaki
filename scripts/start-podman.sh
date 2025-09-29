#!/bin/bash

# Tamaki Actor VM - Podman Compose Startup Script
# This script starts the autopoietic actor system using Podman Compose

set -e

echo "🚀 Starting Tamaki Actor VM with Podman Compose..."
echo "📋 Process Network Topology:"
echo "   1. VirtualHardwareTile (GNN Service)"
echo "   2. PhiOracle (Teacher Service)"
echo "   3. TaskScheduler (API Gateway)"
echo ""

# Check if .env file exists
if [ ! -f .env ]; then
    echo "⚠️  Warning: .env file not found. Creating from template..."
    if [ -f .env.example ]; then
        cp .env.example .env
        echo "✅ Created .env file from template"
        echo "📝 Please edit .env file and set your OPENROUTER_API_KEY"
        echo "   Example: OPENROUTER_API_KEY=sk-...your_key_here"
        exit 1
    else
        echo "❌ Error: .env.example file not found"
        exit 1
    fi
fi

# Load environment variables
set -a
source .env
set +a

# Check if required environment variables are set
if [ -z "$OPENROUTER_API_KEY" ] || [ "$OPENROUTER_API_KEY" = "your_openrouter_api_key_here" ]; then
    echo "❌ Error: OPENROUTER_API_KEY not set in .env file"
    echo "📝 Please edit .env file and set a valid OpenRouter API key"
    exit 1
fi

echo "✅ Environment configuration loaded"
echo "🔧 Building and starting services..."

# Start services with Podman Compose
podman-compose up --build -d

echo ""
echo "🎉 Services started successfully!"
echo "📊 Service URLs:"
echo "   • GNN Service (VirtualHardwareTile): http://localhost:8080"
echo "   • Teacher Service (PhiOracle): http://localhost:8081"
echo "   • API Gateway (TaskScheduler): http://localhost:3000"
echo ""
echo "🔍 Health Check:"
echo "   • curl http://localhost:8080/health"
echo "   • curl http://localhost:8081/health"
echo "   • curl http://localhost:3000/health"
echo ""
echo "📈 Monitoring:"
echo "   • podman-compose logs -f (follow logs)"
echo "   • podman-compose ps (service status)"
echo ""
echo "⏹️  To stop services: podman-compose down"
