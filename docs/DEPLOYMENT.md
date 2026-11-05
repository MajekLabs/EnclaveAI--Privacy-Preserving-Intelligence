# EnclaveAI Deployment Guide

This guide covers deployment procedures for EnclaveAI across local development, testnet staging, and production environments.

---

## 1. Prerequisites

- **Node.js**: v20.x or higher
- **Rust Toolchain**: 1.80+ with `wasm32v1-none` or `wasm32-unknown-unknown`
- **Stellar CLI**: 26.0+ (`cargo install --locked stellar-cli --features opt`)
- **Noir CLI (`nargo`)**: 0.36+ (`noirup`)
- **Docker & Docker Compose**: 24.0+
- **Freighter Wallet**: Browser extension for Stellar Testnet

---

## 2. Local Development Sandbox

### Quick Start with Launch Script
```bash
# Clone the repository
git clone https://github.com/MajekLabs/EnclaveAI--Privacy-Preserving-Intelligence.git
cd EnclaveAI--Privacy-Preserving-Intelligence

# Setup developer environment and dependencies
bash scripts/setup.sh

# Launch local sandbox orchestration
bash scripts/launch-sandbox.sh
```

### Docker Compose
To run the full stack (Frontend, Backend, and Node-Daemon) in Docker:
```bash
docker-compose up --build
```
- **Frontend Playground**: [http://localhost:3000](http://localhost:3000)
- **Backend API Server**: [http://localhost:3001](http://localhost:3001)

---

## 3. Smart Contracts Deployment (Stellar Testnet)

Deploy the contracts to Stellar Testnet using the automated deployment script:
```bash
bash scripts/deploy-contracts.sh
```

This script automatically:
1. Generates and funds a `deployer` key via Friendbot.
2. Builds `auranode-pool`, `auranode-verifier`, and `enclaveai-contract` to Wasm.
3. Deploys the Wasm binaries to Stellar Testnet using `stellar contract deploy`.
4. Initializes contract instances with admin addresses, min stake, and cross-contract authorizations.
5. Saves deployed addresses into `.env.contracts` and updates `frontend/.env.local`.

### Verified Testnet Contracts (Protocol 26)

| Contract | Address |
|---|---|
| **auranode-pool** | `CDGW4Y626MRU3MSXH4HUKEQWIQS6UAKAOTZCE7PR7OVAUK5J7UDRFLXB` |
| **auranode-verifier** | `CDT4P3FKFLT7K7R6S3VVDXTTDE4SKOOFN4C4LIU7TI37U7LSRX4TRJBS` |
| **enclaveai-contract** | `CB23VCR4X5Z4H7L66EQ3RXZWPM54WGYOGD2JFFZ75DFF672U3SNDL4F7` |

---

## 4. Running Node Daemon in Production

```bash
export HORIZON_URL="https://horizon-testnet.stellar.org"
export POOL_CONTRACT_ID="CDGW4Y626MRU3MSXH4HUKEQWIQS6UAKAOTZCE7PR7OVAUK5J7UDRFLXB"
export VERIFIER_CONTRACT_ID="CDT4P3FKFLT7K7R6S3VVDXTTDE4SKOOFN4C4LIU7TI37U7LSRX4TRJBS"
export SOROBAN_RPC_URL="https://soroban-testnet.stellar.org"
export NODE_SECRET_KEY="<YOUR_OPERATOR_SECRET_KEY>"

cargo run --release -p node-daemon
```

---

## 5. Running Tests

```bash
# Run contract unit tests
npm run test:contracts

# Run frontend tests (Vitest)
npm run test:frontend

# Run backend integration tests
npm run test:backend

# Run full CI test suite
cargo test --workspace
```
