# sentinel-contracts

Sample vulnerable and secure Soroban smart contracts for security testing and education.

Part of [Sentinel Protocol Labs](https://github.com/Sentinel-Protocol-Labs) — a security toolkit for the Stellar/Soroban ecosystem.

---

## Overview

This repo provides side-by-side contract examples showing common Soroban vulnerabilities and their secure counterparts. It serves as:

- A **test corpus** for the `sentinel-core` detection engine
- An **educational resource** for Soroban developers
- A **reference** for secure contract patterns

---

## Contracts

### VulnerableVault (`src/vulnerable_vault.rs`)
A vault contract with intentional security flaws:
- ❌ Missing `require_auth()` on deposit — anyone can deposit on behalf of any user
- ❌ No balance check on withdraw — integer underflow risk

### SecureVault (`src/secure_vault.rs`)
The hardened version:
- ✅ `require_auth()` enforced on all state-mutating functions
- ✅ Balance validation before withdrawal
- ✅ Positive amount assertion

### Planned Contracts
- [ ] Vulnerable/secure token contract (auth bypass)
- [ ] Vulnerable/secure multisig (signature replay)
- [ ] Vulnerable/secure upgradeable contract (unprotected admin)

---

## Setup

```bash
# Install Rust + Soroban CLI
cargo install --locked soroban-cli

# Build
cargo build --target wasm32-unknown-unknown --release

# Test
cargo test
```

---

## Contributing

Open issues are tagged for [Drips Stellar Wave](https://drips.network). Pick an issue, fix it, earn rewards.

## License
MIT
