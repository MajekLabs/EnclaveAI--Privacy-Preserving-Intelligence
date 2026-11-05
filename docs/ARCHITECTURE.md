# EnclaveAI Protocol Architecture

## Overview

**EnclaveAI** is a decentralized privacy-preserving confidential intelligence network on Stellar. It unites hardware-grade Trusted Execution Environments (Intel SGX / AMD SEV) with BN254 zero-knowledge proofs verified natively on-chain using **Stellar Protocol 26 (CAP-0080)**.

The network guarantees that:
1. **Client prompts and inference inputs** remain completely private and encrypted in-transit, at-rest, and during execution.
2. **Model proprietary weights** are secured inside hardware enclaves (MRENCLAVE cryptographic attestation).
3. **Execution integrity** is mathematically validated on Stellar smart contracts using Noir UltraPlonk BN254 proofs without revealing inputs or model parameters.

---

## High-Level Architecture

```
User Browser / Client (AES-256-GCM E2EE Encryption)
        │
        ▼
Stellar Soroban (`auranode-pool` / `enclaveai-contract`)
  - Submits task with encrypted payload hash and escrow bounty
  - Enforces operator staking, unstaking, and slashing to protocol treasury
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

## Core Components

### 1. Smart Contracts (`contracts/` and `smart-contracts/`)

Built on Rust and Soroban SDK 26:
- **`auranode-pool`**:
  - Node registration with XLM / SAC token collateral staking.
  - Operator unstaking (`unstake`) and node deregistration (`deregister_node`).
  - Client task submission with bounty locked in contract escrow.
  - Client task cancellation (`cancel_task`) if node execution times out.
  - Slashed collateral automatic custody transfer directly to the protocol `treasury`.
  - CAP-0078 storage rent lifecycle: persistent storage for node registrations (30 days) and temporary storage for active tasks (24 hours).
  - CAP-0082 checked arithmetic: eliminates integer overflow/underflow vulnerabilities.
- **`auranode-verifier`**:
  - Verifies UltraPlonk BN254 proofs via CAP-0080 native host functions (`env.crypto().bn254().pairing_check(...)`).
  - Proof points schema: BN254 G1 affine uncompressed points ($64$ bytes $X \mathbin{\Vert} Y$) and Fr scalar ($32$ bytes).
  - Emits `proof_ok` or `proof_bad` contract events.
- **`enclaveai-contract`**:
  - Top-level contract providing caller authorization checks enforcing verifier-only triggers on `complete_task` and `slash_node`.

### 2. Zero-Knowledge Circuit (`circuits/src/main.nr`)

Written in Noir:
- Proves knowledge of private witness `model_output` whose Pedersen hash equals public `output_hash`.
- Validates model binding: derives `model_key_nonce` from MRENCLAVE measurement (`model_hash`) and `task_id`.
- Validates execution trace consistency over internal computational steps.
- Asserts strict boundary validation and non-zero `task_id` preventing replay attacks.

### 3. Compute Node Daemon (`node-daemon/`)

Rust async daemon:
- Subscribes to Stellar Horizon SSE event streams with exponential back-off reconnection.
- Coordinates hardware enclave attestation and confidential model execution.
- Generates 64-byte affine curve points conforming to Soroban `PlonkProof` struct.
- Prepares and simulates Soroban RPC transactions for automated on-chain submission.

### 4. Frontend Web Application (`frontend/`)

Next.js 15, Tailwind CSS, and React 19:
- Interactive Confidential AI Playground (`/playground`): client-side AES-256-GCM encryption before on-chain dispatch.
- Decentralized Node Pool Explorer (`/validators`): real-time node staking, slashing, and health metrics.
- Native Freighter Wallet integration via official `@stellar/freighter-api`.
- Client WASM support enabled in Next.js configuration for browser cryptographic hashing.

### 5. Backend Cluster Orchestrator (`backend/`)

Node.js & Express:
- Provides REST API for TEE cluster status, heartbeat registration, and task tracking.
- Modular server architecture guarded against port collisions during integration testing.
