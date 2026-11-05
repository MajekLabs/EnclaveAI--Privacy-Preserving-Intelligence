# EnclaveAI Soroban Smart Contracts

This directory contains the core smart contracts powering EnclaveAI on Stellar:

- **`auranode-pool`**: Compute node registry, collateral staking, task escrow, operator unstaking, client task cancellation, and automatic slashing to protocol treasury.
- **`auranode-verifier`**: CAP-0080 native BN254 UltraPlonk zero-knowledge proof verification.

---

## 1. auranode-pool

### Key Capabilities
- **Collateral Staking**: Compute nodes stake XLM or custom SAC tokens (`register_node`).
- **Unstaking & Deregistration**: Operators can partially unstake (`unstake`) or fully deregister (`deregister_node`), unlocking collateral after task completion.
- **Task Escrow**: Clients submit inference tasks with bounty escrow (`submit_task`).
- **Client Cancellation**: If a node fails to process or times out, the client can cancel and recover their bounty (`cancel_task`).
- **Slashing to Treasury**: Invalid execution triggers a 20% slash (`slash_node`), transferring slashed collateral directly to the protocol `Treasury` account and refunding the client.

### Storage Layout (CAP-0078 Precise TTL Controls)
- **`DataKey::Node(node_id)`**: Persistent storage with 30-day rent extension (`NODE_TTL_LEDGERS = 518,400`).
- **`DataKey::Task(task_id)`**: Temporary storage auto-purging after 24 hours (`TASK_TTL_LEDGERS = 17,280`).
- **Instance Storage**: Holds `Admin`, `Treasury`, `VerifierContract`, `MinStake`, `NodeCount`, and `TaskCount`.

---

## 2. auranode-verifier

### CAP-0080 Native Host Functions
Verifies UltraPlonk BN254 proofs natively using Soroban SDK 26:
- `env.crypto().bn254().g1_mul()`: Scalar multiplication for KZG linearisation.
- `env.crypto().bn254().g1_add()`: Affine point addition for quotient evaluation.
- `env.crypto().bn254().pairing_check()`: Native elliptic curve pairing checking $e(W_\zeta, [x]_2) \cdot e(-L, [1]_2) = 1$.

### Cryptographic Proof Point Schema
- **`w_comm`, `t_comm`, `r_comm`, `w_zeta`, `w_zeta_w`**: `BytesN<64>` (BN254 G1 affine uncompressed coordinates $X \mathbin{\Vert} Y$).
- **`z_eval`**: `BytesN<32>` (BN254 Fr field scalar).

---

## 3. Building & Testing

```bash
# Build WASM binaries
cargo build --release --target wasm32v1-none -p auranode-pool -p auranode-verifier

# Run unit tests
cargo test -p auranode-pool -p auranode-verifier
```
