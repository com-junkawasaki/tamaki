# Tiltfile for the Tamaki Actor VM project

# Load extensions for common functionality
# load('ext://restart_process', 'restart_process') # Uncomment if you need to run local commands

# Define how to build our application's Docker image.
# We use custom_build to have more control over the build process,
# especially for a Rust workspace. It rebuilds the image only when source files change.
docker_build(
    'tamaki-app',
    '.',
    dockerfile='Dockerfile',
    # Rebuild the image if any of these files change
    live_update=[
        # Sync changes in source code to the container and recompile
        sync('crates/', '/usr/src/tamaki/crates/'),
        sync('Cargo.toml', '/usr/src/tamaki/Cargo.toml'),
        sync('Cargo.lock', '/usr/src/tamaki/Cargo.lock'),
        # Run the build inside the container when source code changes
        run('cargo build --release --workspace', trigger=['crates/', 'Cargo.toml', 'Cargo.lock']),
        # Restart the running services with the new binaries
        restart_container()
    ]
)

# Apply the Kubernetes configurations defined in k8s.yml
k8s_yaml('k8s.yml')

# Define Kubernetes resources that Tilt will manage.
# This allows Tilt to track their status (e.g., pod logs, crashes).
k8s_resource('gnn-service-deployment', port_forwards='8080:8080')
k8s_resource('teacher-service-deployment', port_forwards='8081:8081')
k8s_resource('vm-cli-deployment', port_forwards='3000:3000')

# You can also create secrets directly from the Tiltfile.
# For this to work, you'd need an `openrouter.key` file with your API key.
# k8s_secret('openrouter-secret', {'api_key': read_file('openrouter.key')})

print("Tiltfile loaded. Run 'tilt up' to start the development environment.")
print("GNN service will be available at http://localhost:8080")
print("Teacher service will be available at http://localhost:8081")
print("API Gateway will be available at http://localhost:3000")
