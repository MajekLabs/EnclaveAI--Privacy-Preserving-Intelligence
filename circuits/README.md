# EnclaveAI Zero-Knowledge Circuits

This directory contains the Noir UltraPlonk zero-knowledge circuit for EnclaveAI confidential inference verification.

---

## 1. Circuit Overview (`src/main.nr`)

The circuit mathematically proves:
1. **Output Commitment**: The prover possesses a valid `model_output` whose Pedersen hash matches the public `output_hash.lo` and `output_hash.hi`.
2. **Model Binding**: The execution occurred within the hardware enclave running the exact model specified by `model_hash` (derived from `MRENCLAVE` measurement + `task_id`).
3. **Execution Trace Integrity**: Intermediate computation states form an unbroken Pedersen hash chain.
4. **Replay Protection**: The `task_id` must be non-zero, preventing replay of genesis state proofs.

---

## 2. Public vs. Private Inputs

### Public Inputs (Committed On-Chain)
- `task_id: pub Field`: Stellar task identifier.
- `output_hash: pub OutputHash`: BN254 field limbs (`lo`, `hi`) of inference output.
- `model_hash: pub ModelHash`: Enclave MRENCLAVE measurement limbs (`lo`, `hi`).

### Private Witnesses (Kept Secret Inside Enclave)
- `model_output: [u8; 64]`: Raw model inference output bytes.
- `model_key_nonce: Field`: Secret enclave derivation key.
- `execution_trace: [Field; 8]`: Execution step commitments.

---

## 3. Toolchain & Commands

Compiled with [Noir](https://noir-lang.org) (v0.36+) and Barretenberg backend:

```bash
# Compile circuit
nargo compile

# Run circuit unit tests (including negative tests)
nargo test

# Generate UltraPlonk proof
nargo prove
```
