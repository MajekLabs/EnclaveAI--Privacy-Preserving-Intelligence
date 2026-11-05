# Security Policy

EnclaveAI is a confidential computing and zero-knowledge artificial intelligence network deployed on the Stellar blockchain. We treat the confidentiality, integrity, and safety of client data, hardware enclave boundaries, ZK proofs, and escrowed assets with the highest priority.

---

## 1. Supported Versions

Security updates and critical patches are actively supported on the following branches:

| Component | Version / Branch | Supported |
| :--- | :--- | :---: |
| **Soroban Smart Contracts** | Protocol 26 (main) | :white_check_mark: |
| **Noir ZK Circuits** | UltraPlonk >= 0.36.0 | :white_check_mark: |
| **Node Daemon (TEE Enclave)** | v1.x (main) | :white_check_mark: |
| **Frontend Web Application** | Next.js 15.x (main) | :white_check_mark: |
| **Backend Services** | Node.js 20.x (main) | :white_check_mark: |

---

## 2. Reporting a Vulnerability

If you discover a potential vulnerability, cryptographic weakness, memory safety issue, or unauthorized state access in EnclaveAI, please disclose it responsibly. **Do NOT open a public GitHub issue.**

### Reporting Channels

1. **Email:** Send your report to **`security@majeklabs.com`** or contact the core maintainers privately.
2. **PGP Encryption (Optional):** For sensitive reports containing functional exploits or zero-day vulnerabilities, please request our PGP public key before sending raw payload traces.

### Information to Include

Please provide:
- A descriptive summary of the vulnerability.
- Affected component(s) (`contracts/`, `node-daemon/`, `circuits/`, `frontend/`, `backend/`).
- Detailed steps to reproduce the issue, including input parameters, contract addresses, or transaction payloads.
- Proof of Concept (PoC) code or test case demonstrating the vulnerability.
- An assessment of the potential impact (e.g., unauthorized funds withdrawal, state corruption, enclave breakout, invalid proof acceptance).

### Response SLA

- **Initial Response:** Within 24–48 hours of receipt.
- **Triage & Reproduction:** Within 5 business days.
- **Resolution & Release:** Coordinated disclosure timeline determined based on severity (typically 14–30 days for smart contract upgrades).

---

## 3. Scope of Security Review

### In Scope
- **Soroban Contracts (`contracts/auranode-pool`, `contracts/auranode-verifier`, `smart-contracts/`)**:
  - Unauthorized stake slashing or bounty release.
  - Collateral draining, reentrancy, or unauthorized state manipulation.
  - BN254 pairing check bypass or verification key tampering.
  - Storage rent exploitation or arbitrary TTL expiration handling.
- **Noir ZK Circuits (`circuits/`)**:
  - Under-constrained circuits allowing forged witnesses or dummy traces.
  - Soundness and completeness bugs in Pedersen hash verification.
  - Public input manipulation (`task_id`, `output_hash`, `model_hash`).
- **Node Daemon & SGX Enclave Runner (`node-daemon/`)**:
  - Payload decryption leaks outside the SGX enclave boundary.
  - MRENCLAVE / MRSIGNER attestation spoofing.
  - Unauthorized Horizon SSE stream injection.
- **Frontend & Web3 Integration (`frontend/`)**:
  - Client-side AES-256-GCM key leakage or improper randomness generation.
  - Insecure transaction signing or malicious XDR injection.

### Out of Scope
- Denial of Service (DoS) attacks requiring massive network bandwidth against third-party public Stellar Horizon/RPC nodes.
- Social engineering, phishing, or attacks targeting infrastructure not directly controlled by EnclaveAI.
- Vulnerabilities in third-party wallet browser extensions (e.g., Freighter) unless caused by our client integration.

---

## 4. Bug Bounty Program

We recognize and reward security researchers who assist us in securing the EnclaveAI protocol:

| Severity (CVSS v3.1) | Smart Contracts & ZK Circuits | Node Daemon & TEE | Frontend & Backend |
| :--- | :--- | :--- | :--- |
| **Critical** (9.0–10.0) | Up to $25,000 | Up to $15,000 | Up to $5,000 |
| **High** (7.0–8.9) | Up to $10,000 | Up to $6,000 | Up to $2,500 |
| **Medium** (4.0–6.9) | Up to $3,000 | Up to $1,500 | Up to $1,000 |
| **Low** (0.1–3.9) | Recognition / Swag | Recognition / Swag | Recognition |

---

## 5. Safe Harbor

EnclaveAI considers security research conducted under this policy to be:
- Authorized under applicable anti-hacking laws.
- Exempt from anti-circumvention claims under copyright law.
- Lawful and helpful to the overall safety of the Web3 ecosystem.

We commit not to pursue legal action against researchers who adhere to responsible disclosure principles.
