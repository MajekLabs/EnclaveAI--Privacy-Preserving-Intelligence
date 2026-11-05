#!/bin/bash
# scripts/setup.sh — Sets up the developer environment for EnclaveAI
# Usage: ./scripts/setup.sh

set -euo pipefail

echo "=========================================================="
echo "    Setting up EnclaveAI Development Environment         "
echo "=========================================================="
echo ""

# 1. Check Node.js
echo "==> Checking Node.js runtime..."
if ! command -v node &> /dev/null; then
    echo "ERROR: Node.js is not installed. Please install Node.js 20+ (https://nodejs.org)"
    exit 1
fi
echo "✓ Node.js $(node -v) detected"

# 2. Check Rust & Cargo
echo "==> Checking Rust toolchain..."
if ! command -v cargo &> /dev/null; then
    echo "Rust is not installed. Installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi
echo "✓ Cargo $(cargo --version) detected"

# Ensure wasm target is installed
rustup target add wasm32v1-none 2>/dev/null || rustup target add wasm32-unknown-unknown 2>/dev/null || true

# 3. Check / Install Stellar CLI (replaces deprecated soroban-cli)
echo "==> Checking Stellar CLI..."
if ! command -v stellar &> /dev/null; then
    echo "Stellar CLI not found. Installing stellar-cli..."
    cargo install --locked stellar-cli --features opt || {
        echo "WARNING: Could not auto-install stellar-cli. Please install from https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli"
    }
else
    echo "✓ Stellar CLI $(stellar --version 2>/dev/null || echo 'installed') detected"
fi

# 4. Check Noir (nargo)
echo "==> Checking Noir toolchain (nargo)..."
if ! command -v nargo &> /dev/null; then
    echo "nargo not found. Installing via noirup..."
    curl -L https://raw.githubusercontent.com/noir-lang/noirup/main/install | bash || true
    export PATH="$HOME/.nargo/bin:$PATH"
fi

# 5. Install root and workspace dependencies
echo ""
echo "==> Installing workspace dependencies (frontend & backend)..."
npm install --legacy-peer-deps

# 6. Build smart contracts
echo ""
echo "==> Building Soroban smart contracts..."
cargo build --release --target wasm32v1-none \
    --package auranode-pool \
    --package auranode-verifier \
    --package enclaveai-contract 2>/dev/null || {
    cargo build --release --target wasm32-unknown-unknown \
        --package auranode-pool \
        --package auranode-verifier \
        --package enclaveai-contract
}

# 7. Create environment configuration files
echo ""
echo "==> Creating local environment files..."
if [ ! -f backend/.env ]; then
    cp backend/.env.example backend/.env 2>/dev/null || cat > backend/.env <<EOF
PORT=3001
NODE_ENV=development
STELLAR_HORIZON_URL=https://horizon-testnet.stellar.org
FRONTEND_URL=http://localhost:3000
JWT_SECRET=enclaveai-development-jwt-secret-key-32chars
ENCRYPTION_KEY=enclaveai-dev-aes-encryption-key-32chars
EOF
    echo "Created backend/.env"
fi

if [ ! -f frontend/.env.local ]; then
    cp frontend/.env.example frontend/.env.local 2>/dev/null || cat > frontend/.env.local <<EOF
NEXT_PUBLIC_STELLAR_NETWORK=testnet
NEXT_PUBLIC_API_URL=http://localhost:3001
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
NEXT_PUBLIC_POOL_CONTRACT_ID=CDGW4Y626MRU3MSXH4HUKEQWIQS6UAKAOTZCE7PR7OVAUK5J7UDRFLXB
NEXT_PUBLIC_VERIFIER_CONTRACT_ID=CDT4P3FKFLT7K7R6S3VVDXTTDE4SKOOFN4C4LIU7TI37U7LSRX4TRJBS
EOF
    echo "Created frontend/.env.local"
fi

mkdir -p backend/logs

echo ""
echo "=========================================================="
echo "✓ EnclaveAI setup completed successfully!"
echo "=========================================================="
echo ""
echo "Next steps:"
echo "1. Run unit tests: npm run test:contracts && npm run test:frontend"
echo "2. Start development sandbox: bash scripts/launch-sandbox.sh"
echo "3. Or start via Docker: docker-compose up -d"
echo "4. Visit http://localhost:3000 to launch the E2EE confidential playground"
echo ""
