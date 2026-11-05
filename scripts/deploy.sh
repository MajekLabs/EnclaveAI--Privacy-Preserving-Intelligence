#!/bin/bash
# scripts/deploy.sh — Production container build and deployment script for EnclaveAI
# Usage: ./scripts/deploy.sh [environment] [network]

set -euo pipefail

ENVIRONMENT=${1:-production}
NETWORK=${2:-testnet}
REGION=${3:-us-east-1}

echo "=========================================================="
echo "    Deploying EnclaveAI ($ENVIRONMENT environment / $NETWORK)   "
echo "=========================================================="

# 1. Build Production Docker Images
echo ""
echo "==> [1/3] Building container images..."
docker build -t enclaveai/frontend:latest ./frontend
docker build -t enclaveai/backend:latest ./backend
docker build -t enclaveai/node-daemon:latest -f node-daemon/Dockerfile .

echo "✓ Frontend, Backend, and Node-Daemon Docker images built successfully."

# 2. Deploy Smart Contracts to Stellar
echo ""
echo "==> [2/3] Deploying smart contracts to Stellar ($NETWORK)..."
if [ "$NETWORK" = "testnet" ]; then
    bash scripts/deploy-contracts.sh
else
    echo "For mainnet deployment, ensure DEPLOYER secret key and funded account are set."
    echo "Execute: stellar contract deploy --wasm <wasm-path> --network mainnet --source <mainnet-secret>"
fi

# 3. Production Deployment Execution
echo ""
echo "==> [3/3] Orchestrating service deployment..."
if command -v docker-compose &>/dev/null; then
    echo "Starting production services via docker-compose..."
    docker-compose -f docker-compose.yml up -d --remove-orphans
    echo "✓ Services running in background:"
    docker-compose ps
else
    echo "Docker compose not found. Images are built and ready for container orchestration."
fi

echo ""
echo "=========================================================="
echo "✓ EnclaveAI Deployment process completed!"
echo "=========================================================="
