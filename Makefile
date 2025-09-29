.PHONY: all build run check test clean release

all: build

build:
	@echo "Building the VM..."
	@cargo build

run:
	@echo "Running the VM..."
	@cargo run

check:
	@echo "Checking the VM code..."
	@cargo check

test:
	@echo "Testing the VM..."
	@cargo test

clean:
	@echo "Cleaning the project..."
	@cargo clean

release: check test
	@echo "Building for release..."
	@cargo build --release

# Podman Compose targets
podman-up: check-podman-env
	@echo "Starting services with Podman Compose..."
	@./scripts/start-podman.sh

podman-down:
	@echo "Stopping services with Podman Compose..."
	@./scripts/stop-podman.sh

podman-logs:
	@echo "Following Podman Compose logs..."
	@podman-compose logs -f

podman-status:
	@echo "Podman Compose service status..."
	@podman-compose ps

check-podman-env:
	@if [ ! -f .env ]; then \
		echo "Warning: .env file not found. Creating from template..."; \
		cp .env.example .env; \
		echo "Please edit .env file and set your OPENROUTER_API_KEY"; \
		exit 1; \
	fi
	@if [ -z "$$OPENROUTER_API_KEY" ] || [ "$$OPENROUTER_API_KEY" = "your_openrouter_api_key_here" ]; then \
		echo "Error: OPENROUTER_API_KEY not set in .env file"; \
		echo "Please edit .env file and set a valid OpenRouter API key"; \
		exit 1; \
	fi
	@echo "Podman environment configured correctly"
