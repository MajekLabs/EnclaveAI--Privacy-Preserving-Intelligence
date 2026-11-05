# EnclaveAI — Privacy-Preserving Confidential Intelligence Network on Stellar

[![CI](https://github.com/MajekLabs/EnclaveAI--Privacy-Preserving-Intelligence/actions/workflows/ci.yml/badge.svg)](https://github.com/MajekLabs/EnclaveAI--Privacy-Preserving-Intelligence/actions/workflows/ci.yml)
[![Stellar Protocol 26](https://img.shields.io/badge/Stellar-Protocol%2026-blue.svg)](https://stellar.org)
[![CAP-0080 BN254](https://img.shields.io/badge/Soroban-CAP--0080%20BN254-purple.svg)](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0080.md)
[![Noir ZK](https://img.shields.io/badge/Noir-UltraPlonk-orange.svg)](https://noir-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

> **EnclaveAI** is a decentralized confidential AI inference and verification network built natively on Stellar. By combining hardware-grade Trusted Execution Environments (Intel SGX / AMD SEV) with UltraPlonk BN254 zero-knowledge proofs verified on-chain via **Stellar Protocol 26 (CAP-0080)**, EnclaveAI ensures that sensitive user prompts, weights, and responses remain cryptographically protected in-transit, at-rest, and during execution.

---

## Table of Contents

- [The Problem](#the-problem)
- [The EnclaveAI Solution](#the-enclaveai-solution)
- [System Architecture](#system-architecture)
- [Protocol 26 Innovations](#protocol-26-innovations)
- [Deployed Contracts (Stellar Testnet)](#deployed-contracts-stellar-testnet)
- [Repository Structure](#repository-structure)
- [Developer Quickstart](#developer-quickstart)
- [Testing & Verification](#testing--verification)
- [Docker & Container Sandbox](#docker--container-sandbox)
- [Contributing to EnclaveAI](#contributing-to-enclaveai)
- [Security & Governance](#security--governance)
- [License](#license)

---

## The Problem

Traditional cloud AI models require users to transmit sensitive plain-text queries (medical diagnostics, financial records, proprietary algorithms) to centralized data centers where data is vulnerable to surveillance, data poisoning, model extraction, and vendor breach. Furthermore, consumers have zero cryptographic proof that the requested model actually produced the returned answer.

---

## The EnclaveAI Solution

EnclaveAI solves this dilemma through a multi-layered trust model:
1. **End-to-End Client Encryption**: Raw prompts are encrypted in-browser using AES-256-GCM with the enclave's attested public key before touching the network.
2. **Confidential Hardware Isolation**: Model inference executes exclusively inside sealed hardware memory enclaves (Intel SGX / AMD SEV) attested by cryptographic measurements (`MRENCLAVE`).
3. **UltraPlonk BN254 Proofs**: A Noir ZK circuit proves that the output hashes bind to the attested model without revealing confidential weights or input content.
4. **On-Chain Native Verification**: Stellar Protocol 26 verifier contracts execute native elliptic curve pairings (`pairing_check`) at a fraction of standard Wasm execution costs.
5. **Economic Collateral & Treasury Custody**: Compute nodes stake XLM collateral; malicious or faulty nodes are slashed by 20%, with slashed funds transferred directly to the protocol treasury and bounties refunded to clients.

---

## System Architecture

```
User Client (AES-256-GCM E2EE Browser Encryption)
        │
        ▼
Stellar Soroban (`auranode-pool` / `enclaveai-contract`)
  - Submits task with encrypted payload hash and escrow bounty
  - Manages operator staking, unstaking, and slashing to Treasury
        │
        │ Horizon SSE Contract Event Stream (`task_sub`)
        ▼
EnclaveAI Node Daemon (`node-daemon`)
  - Listens for assigned task events on Stellar testnet
  - Validates operator assignments and forwards to enclave runner
        │
        ▼
Hardware Enclave (Intel SGX / AMD SEV Confidential Compute)
  - Decrypts client payload using enclave-held private key
  - Executes AI/LLM model inference inside tamper-proof hardware memory
  - Computes deterministic `output_hash` and execution trace
        │
        ▼
Noir UltraPlonk Prover (`circuits/src/main.nr`)
  - Generates BN254 UltraPlonk proof (64-byte uncompressed G1 affine points)
  - Commits to public inputs: `task_id`, `output_hash`, `model_hash`
        │
        ▼
Stellar Verifier Contract (`auranode-verifier`)
  - Verifies proof using CAP-0080 BN254 host functions (`g1_mul`, `g1_add`, `pairing_check`)
  - Prevents arithmetic replay attacks via CAP-0082 checked arithmetic
        │
        ├─ [PASS] ──► `auranode-pool.complete_task()` ──► Bounty released to operator
        │
        └─ [FAIL] ──► `auranode-pool.slash_node()`    ──► 20% slashed to Treasury, client refunded
```

---

## Protocol 26 Innovations

EnclaveAI is engineered specifically to exploit the new capabilities introduced in **Stellar Protocol 26**:

| Proposal | Title | EnclaveAI Application |
|---|---|---|
| **CAP-0080** | Native BN254 Cryptographic Host Functions | Native MSM, point addition, and pairing checks (`env.crypto().bn254().pairing_check()`) executing UltraPlonk ZK verification on-chain at ~90% lower CPU fee. |
| **CAP-0078** | Precise TTL Storage Controls | Transient task escrows auto-purge after 24 hours (`TASK_TTL_LEDGERS = 17,280`), and proof verification audit trails auto-expire after 48 hours to minimize ledger rent. |
| **CAP-0082** | Checked 256-bit Arithmetic | All staking calculations, slashing ratios, and escrow bounties utilize checked mathematical operations (`checked_mul`, `checked_add`, `checked_sub`) preventing integer overflows. |

---

## Deployed Contracts (Stellar Testnet)

The EnclaveAI smart contract suite is deployed and live on Stellar Testnet (Protocol 26):

| Contract | Address | Explorer |
|---|---|---|
| **auranode-pool** | `CDGW4Y626MRU3MSXH4HUKEQWIQS6UAKAOTZCE7PR7OVAUK5J7UDRFLXB` | [View on Stellar.Expert](https://stellar.expert/explorer/testnet/contract/CDGW4Y626MRU3MSXH4HUKEQWIQS6UAKAOTZCE7PR7OVAUK5J7UDRFLXB) |
| **auranode-verifier** | `CDT4P3FKFLT7K7R6S3VVDXTTDE4SKOOFN4C4LIU7TI37U7LSRX4TRJBS` | [View on Stellar.Expert](https://stellar.expert/explorer/testnet/contract/CDT4P3FKFLT7K7R6S3VVDXTTDE4SKOOFN4C4LIU7TI37U7LSRX4TRJBS) |
| **enclaveai-contract** | `CC6EZQDTQJK3BEDNQ7BXFI5SW4LQAE2BF4RJF4VHBJJ4L4CTVE3PDDUV` | [View on Stellar.Expert](https://stellar.expert/explorer/testnet/contract/CC6EZQDTQJK3BEDNQ7BXFI5SW4LQAE2BF4RJF4VHBJJ4L4CTVE3PDDUV) |

- **Network**: Stellar Testnet · Protocol 26
- **Soroban RPC URL**: `https://soroban-testnet.stellar.org`
- **Horizon URL**: `https://horizon-testnet.stellar.org`
- **Deployer Identity**: `GDAVI7UVKQNRGWEAMS6FIYHIFOO3XVOWMWS4P3BJHEN22MK357AVA37B`

---

## Repository Structure

```
EnclaveAI/
├── .github/
│   ├── workflows/ci.yml         # Matrix CI: contracts, node-daemon, frontend, backend
│   ├── ISSUE_TEMPLATE/          # Standardized bug report and feature request templates
│   └── PULL_REQUEST_TEMPLATE.md # Strict contributor PR checklist
├── contracts/
│   ├── auranode-pool/           # Core pool: staking, treasury custody, task cancellation
│   └── auranode-verifier/       # CAP-0080 UltraPlonk BN254 pairing verifier
├── smart-contracts/             # Top-level EnclaveAI contract with caller authorization
├── circuits/                    # Noir UltraPlonk ZK circuit
│   ├── src/main.nr              # Pedersen hash constraints and execution trace validation
│   ├── Prover.toml              # Prover witness inputs
│   └── Nargo.toml               # Noir package manifest
├── node-daemon/                 # Rust async compute daemon
│   ├── src/main.rs              # Horizon SSE listener and Soroban RPC simulation
│   ├── src/enclave/secure_run.rs# 64-byte uncompressed BN254 G1 affine curve derivation
│   └── Dockerfile               # Production multi-stage container
├── frontend/                    # Next.js 15 web application
│   ├── src/app/playground/      # Interactive E2EE confidential inference playground
│   ├── src/app/validators/      # Staking validator nodes and network metrics
│   ├── src/hooks/               # @stellar/freighter-api wallet and TEE hooks
│   └── src/__tests__/           # Vitest frontend unit tests
├── backend/                     # Node.js Express cluster coordinator
│   ├── src/server.js            # REST API with port-guarded test lifecycle
│   └── package.json             # Cleaned production dependencies
├── tests/                       # Integration test suite
│   └── integration/api.test.js  # Supertest integration tests
├── scripts/
│   ├── setup.sh                 # Developer environment bootstrap script
│   ├── launch-sandbox.sh        # Local full-stack orchestration
│   ├── deploy-contracts.sh      # Stellar contract deployer and config updater
│   ├── deploy.sh                # Production container deployment script
│   └── prove.sh                 # Portable UltraPlonk prover shell
├── docs/
│   ├── ARCHITECTURE.md          # Technical specifications and cryptographic schemas
│   └── DEPLOYMENT.md            # Production deployment and operational runbooks
├── CODE_OF_CONDUCT.md           # Contributor Covenant v2.1
├── CONTRIBUTING.md              # Contributor onboarding and Conventional Commits guide
├── SECURITY.md                  # Vulnerability disclosure and bug bounty guidelines
├── docker-compose.yml           # Multi-service local cluster orchestration
└── package.json                 # Monorepo npm workspaces configuration
```

---

## Developer Quickstart

### Prerequisites
- [Rust](https://rustup.rs) (1.80+) with `wasm32v1-none` or `wasm32-unknown-unknown`
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli) (`stellar` >= 26.0)
- [Noir (nargo)](https://noir-lang.org/docs/getting_started/installation) (>= 0.36)
- [Node.js](https://nodejs.org) (v20+)

### 1. Clone & Bootstrap
```bash
git clone https://github.com/MajekLabs/EnclaveAI--Privacy-Preserving-Intelligence.git
cd EnclaveAI--Privacy-Preserving-Intelligence

# Automatically setup toolchains and configuration files
bash scripts/setup.sh
```

### 2. Launch Local Development Stack
```bash
# Start local development sandbox
bash scripts/launch-sandbox.sh

# Or start the Next.js playground directly
npm run dev
```
Visit [http://localhost:3000](http://localhost:3000) to access the confidential AI playground.

---

## Testing & Verification

EnclaveAI enforces rigorous automated testing across all layers of the monorepo:

```bash
# 1. Run Soroban smart contract tests (auranode-pool, verifier, enclaveai)
npm run test:contracts

# 2. Run Rust node-daemon tests (SSE parser, BN254 G1 derivation)
cargo test -p node-daemon

# 3. Compile and verify Noir ZK circuit
npm run build:circuits

# 4. Run frontend unit tests (Vitest)
npm run test:frontend

# 5. Run backend integration tests
npm run test:backend
```

---

## Docker & Container Sandbox

To run the entire full-stack system (Frontend, Backend, and Node-Daemon) in Docker:
```bash
docker-compose up --build
```

---

## Contributing to EnclaveAI

We warmly welcome community contributions! Please review our [Contributing Guidelines](CONTRIBUTING.md) before submitting pull requests.

### Issue Workflow
1. Browse open issues tagged `good first issue` or `help wanted` on our [Issues](https://github.com/MajekLabs/EnclaveAI--Privacy-Preserving-Intelligence/issues) board.
2. If proposing a new capability or reporting a bug, please use our standardized [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml) or [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml) templates.
3. Adhere strictly to [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `ci:`).

---

## Security & Governance

Security is paramount in confidential computing and cryptographic verification:
- Review our comprehensive [Security Policy](SECURITY.md) for vulnerability disclosure details and bug bounty guidelines.
- Community standards and values are outlined in our [Code of Conduct](CODE_OF_CONDUCT.md).

---

## License

This project is licensed under the [MIT License](LICENSE).
