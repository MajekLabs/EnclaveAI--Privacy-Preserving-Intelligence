# Contributing to EnclaveAI

Thank you for your interest in contributing to **EnclaveAI** — the privacy-preserving confidential intelligence network on Stellar! We are excited to collaborate with open-source developers, researchers, and cryptography enthusiasts.

---

## Code of Conduct

All contributors and maintainers are expected to adhere to our [Code of Conduct](CODE_OF_CONDUCT.md). Please report any unacceptable behavior to the maintainers at `iyanumajekodunmi756@gmail.com`.

---

## Getting Started

### Prerequisites

- **Node.js**: v20.x or higher
- **Rust Toolchain**: 1.80+ with `wasm32v1-none` or `wasm32-unknown-unknown`
- **Stellar CLI**: 26.0+ (`cargo install --locked stellar-cli --features opt`)
- **Noir Toolchain**: `nargo` >= 0.36 (`noirup`)
- **Git** and **Docker**

### Quick Setup

```bash
# 1. Fork and clone the repository
git clone https://github.com/<your-username>/EnclaveAI--Privacy-Preserving-Intelligence.git
cd EnclaveAI--Privacy-Preserving-Intelligence

# 2. Run automated environment setup
bash scripts/setup.sh

# 3. Launch local developer sandbox
bash scripts/launch-sandbox.sh
```

---

## Finding & Creating Issues

We maintain active issue templates for the community:
- [Bug Report Template](.github/ISSUE_TEMPLATE/bug_report.yml)
- [Feature Request Template](.github/ISSUE_TEMPLATE/feature_request.yml)

### Finding Something to Work On
1. Check the [Issues tab](https://github.com/MajekLabs/EnclaveAI--Privacy-Preserving-Intelligence/issues).
2. Filter for `good first issue` or `help wanted` tags.
3. Leave a comment expressing your intent to work on the issue so maintainers can assign it to you.

---

## Development Workflow

### 1. Branch Naming
Create a feature branch from `main`:
```bash
git checkout -b feat/describe-your-feature
# or
git checkout -b fix/describe-your-bug
```

### 2. Commit Message Convention
We strictly follow [Conventional Commits](https://www.conventionalcommits.org/):
```
<type>(<scope>): <short imperative summary>

[optional body]

[optional footer(s)]
```
- `feat`: A new feature (e.g. `feat(contracts): add operator unstaking mechanism`)
- `fix`: A bug fix (e.g. `fix(daemon): correct BN254 G1 point schema`)
- `docs`: Documentation only changes
- `test`: Adding or updating tests
- `refactor`: Code change that neither fixes a bug nor adds a feature
- `ci`: Changes to CI/CD workflows and configuration
- `chore`: Maintenance tasks, dependencies, branding

### 3. Running Verification Suites
Before submitting a PR, verify all components pass:
```bash
# Run Soroban smart contract tests
npm run test:contracts

# Run frontend tests (Vitest)
npm run test:frontend

# Run backend integration tests
npm run test:backend

# Verify Noir ZK circuit
npm run build:circuits
```

---

## Pull Request Guidelines

1. Ensure your branch is rebased on the latest `main`.
2. Fill out the [Pull Request Template](.github/PULL_REQUEST_TEMPLATE.md) completely.
3. Link the associated issue (e.g. `Resolves #42`).
4. Ensure CI passes all checks (`contracts`, `node-daemon`, `frontend`, `backend`).
5. Maintainers will review and provide feedback promptly.

---

## Security Vulnerability Reporting

If you discover a security vulnerability, please do NOT file a public issue. Follow our [Security Policy](SECURITY.md) and report confidentially to `iyanumajekodunmi756@gmail.com`.

---

## License

By contributing to EnclaveAI, you agree that your contributions will be licensed under the [MIT License](LICENSE).
