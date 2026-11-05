#!/usr/bin/env bash
# scripts/launch-sandbox.sh — Orchestrates local full-stack development sandbox for EnclaveAI
# Usage: ./scripts/launch-sandbox.sh

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

echo "=========================================================="
echo "   EnclaveAI Privacy-Preserving Intelligence Sandbox     "
echo "=========================================================="
echo ""

# 1. Check prerequisites
echo "==> [1/4] Checking developer toolchain..."
for cmd in node npm cargo; do
  if ! command -v "$cmd" &>/dev/null; then
    echo "ERROR: Required command '$cmd' is not installed."
    exit 1
  fi
done

echo "✓ Core CLI tools found (node $(node -v), npm $(npm -v), cargo $(cargo --version | cut -d' ' -f2))"

# 2. Check and compile contracts
echo ""
echo "==> [2/4] Verifying Soroban smart contracts..."
cargo test -p auranode-pool -p auranode-verifier -p enclaveai-contract --quiet || {
  echo "WARNING: Contract tests failed or dependencies missing."
}

# 3. Setup environment files
echo ""
echo "==> [3/4] Initializing local environment configurations..."
if [ ! -f "backend/.env" ]; then
  cat > "backend/.env" <<EOF
PORT=3001
NODE_ENV=development
STELLAR_HORIZON_URL=https://horizon-testnet.stellar.org
FRONTEND_URL=http://localhost:3000
JWT_SECRET=enclaveai-local-sandbox-jwt-secret-key-32chars
ENCRYPTION_KEY=enclaveai-local-dev-aes-key-32chars-ok
EOF
  echo "Created backend/.env"
fi

if [ ! -f "frontend/.env.local" ]; then
  cat > "frontend/.env.local" <<EOF
NEXT_PUBLIC_STELLAR_NETWORK=testnet
NEXT_PUBLIC_API_URL=http://localhost:3001
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
NEXT_PUBLIC_POOL_CONTRACT_ID=CDGW4Y626MRU3MSXH4HUKEQWIQS6UAKAOTZCE7PR7OVAUK5J7UDRFLXB
NEXT_PUBLIC_VERIFIER_CONTRACT_ID=CDT4P3FKFLT7K7R6S3VVDXTTDE4SKOOFN4C4LIU7TI37U7LSRX4TRJBS
EOF
  echo "Created frontend/.env.local"
fi

# 4. Instructions for services
echo ""
echo "==> [4/4] Starting local EnclaveAI full-stack services..."
echo "  - Backend API: http://localhost:3001"
echo "  - Frontend UI: http://localhost:3000"
echo "  - Node-Daemon: Listening on Horizon Testnet SSE events"
echo ""
echo "To launch in Docker: docker-compose up --build"
echo "To start Next.js dev server: npm run dev"
echo ""
echo "EnclaveAI Sandbox is ready!"
