# Tiltfile for the Tamaki Actor VM project
#
# MERKLE DAG: This file defines the deployment topology for the autopoietic actor system
# It ensures that components are deployed in the correct order according to the process network DAG:
# 1. Docker image build (basis for all containers)
# 2. Kubernetes services deployment (VirtualHardwareTile → PhiOracle → TaskScheduler)
# 3. Port forwarding for development access
# This follows the supervision topology where system_supervisor oversees genesis_scheduler and genesis_phi_oracle

# Allow minikube context for local development
allow_k8s_contexts('minikube')

# Also allow the current context if it's minikube
allow_k8s_contexts(k8s_context())

# Define how to build our application's Docker image.
# Simple build without LiveUpdate to avoid configuration issues
docker_build(
    'tamaki-app',
    '.',
    dockerfile='Dockerfile'
)

# Apply the Kubernetes configurations defined in k8s.yml
k8s_yaml('k8s.yml')

# Define Kubernetes resources that Tilt will manage in deployment order.
# This allows Tilt to track their status (e.g., pod logs, crashes).
# MERKLE DAG: Resource deployment order follows process network topology:
# 1. gnn-service-deployment (VirtualHardwareTile actors) - provides computational tiles
# 2. teacher-service-deployment (PhiOracle) - monitors metrics and calculates Φ scores
# 3. vm-cli-deployment (TaskScheduler) - schedules tasks and oversees system
k8s_resource('gnn-service-deployment', port_forwards='8080:8080')
k8s_resource('teacher-service-deployment', port_forwards='8081:8081')
k8s_resource('vm-cli-deployment', port_forwards='3000:3000')

# You can also create secrets directly from the Tiltfile.
# For this to work, you'd need an `openrouter.key` file with your API key.
# k8s_secret('openrouter-secret', {'api_key': read_file('openrouter.key')})

# MERKLE DAG: Deployment completion - all components in process network now available
print("Tiltfile loaded. Run 'tilt up' to start the development environment.")
print("GNN service (VirtualHardwareTile) will be available at http://localhost:8080")
print("Teacher service (PhiOracle) will be available at http://localhost:8081")
print("API Gateway (TaskScheduler) will be available at http://localhost:3000")
print("All components follow the supervision topology defined in dag.jsonnet")
