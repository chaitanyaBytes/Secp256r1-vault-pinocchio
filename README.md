# Secp256r1 Vault

A Solana vault program built with Pinocchio that uses Secp256r1 (P-256) elliptic curve signatures for authorization, enabling gasless transactions and walletless onboarding.

## Overview

This program implements a vault system where:

- **Authorization** uses Secp256r1 signatures (compatible with Passkeys, WebAuthn, Face ID, Touch ID)
- **Fee payment** is separate and can be handled by a service provider
- Users can authorize withdrawals without needing a Solana wallet or seed phrase

## Key Concepts

### Secp256r1 vs Ed25519

- **Ed25519**: Solana's native signature scheme, requires wallet installation and seed phrase management
- **Secp256r1 (P-256)**: Standard curve used by:
  - Passkeys (WebAuthn)
  - Secure Enclave / TPM
  - Face ID / Touch ID
  - Enterprise identity systems

The key advantage: Secp256r1 private keys never leave secure hardware—they can only sign, making them ideal for user authentication.

## Instructions

### Deposit (Discriminator: 0)

Deposits lamports into a vault associated with a Secp256r1 public key.

**Accounts:**

- `payer` (signer, writable): Account funding the deposit
- `vault` (writable): PDA vault account to receive funds
- `system_program`: System program

**Instruction Data:**

- `pubkey` (33 bytes): Secp256r1 public key (compressed point format)
- `amount` (8 bytes): Amount of lamports to deposit (little-endian u64)

**Process:**

1. Verifies vault is empty (prevents double deposits)
2. Derives vault PDA using seeds: `["vault", pubkey[0..1], pubkey[1..33]]`
3. Validates the provided vault account matches the derived PDA
4. Transfers lamports from payer to vault via CPI

**Vault PDA Derivation:**

```rust
find_program_address(
    &[
        b"vault",
        &pubkey[..1],      // First byte of Secp256r1 pubkey
        &pubkey[1..33],    // Remaining 32 bytes
    ],
    &program_id,
)
```

### Withdraw (Discriminator: 1)

Withdraws all lamports from a vault, authorized by a Secp256r1 signature.

**Accounts:**

- `payer` (signer, writable): Account receiving the withdrawal (can pay fees)
- `vault` (writable): PDA vault account containing funds
- `instructions` (readonly): Instructions sysvar account
- `system_program`: System program

**Instruction Data:**

- `bump` (1 byte): PDA derivation bump seed

**Process:**

1. Deserializes the Instructions sysvar
2. Gets the instruction at index +1 (the next instruction in the transaction)
3. Parses it as a Secp256r1 instruction containing the authorization signature
4. Validates:
   - Exactly one Secp256r1 signature
   - Signature signer matches the vault owner (derived from vault PDA)
   - Message data contains the correct payer public key (first 32 bytes)
   - Signature hasn't expired (expiry timestamp in message data, bytes 32-40)
5. Derives vault PDA signer seeds
6. Transfers all lamports from vault to payer via CPI with PDA signature

**Signature Message Format:**
The Secp256r1 signature signs a message containing:

- Bytes 0-31: Payer's public key (32 bytes)
- Bytes 32-39: Expiry timestamp (8 bytes, little-endian i64)

**Vault PDA Signer Seeds:**

```rust
[
    b"vault",
    signer_pubkey[..1],           // First byte of Secp256r1 signer
    signer_pubkey[1..],          // Remaining 32 bytes
    bump,                         // From instruction data
]
```

## How It Works

### Deposit Flow

1. User generates a Secp256r1 keypair (via Passkey, Secure Enclave, etc.)
2. Client derives the vault PDA address
3. Client constructs deposit instruction with Secp256r1 pubkey and amount
4. Program verifies vault is empty and derives PDA to validate account
5. Program transfers funds to vault

### Withdraw Flow

1. User signs a message containing:
   - Payer's public key (who will receive funds)
   - Expiry timestamp (when signature becomes invalid)
2. Client constructs transaction with two instructions:
   - Instruction 0: Secp256r1 instruction (contains signature)
   - Instruction 1: Withdraw instruction (reads Instruction 0 via introspection)
3. Service provider (or user) pays transaction fees
4. Program:
   - Introspects Instruction 0 to get Secp256r1 signature
   - Verifies signature and extracts signer (vault owner)
   - Validates payer and expiry from message data
   - Derives vault PDA and signs transfer on behalf of vault
5. Funds are transferred to payer

### Instruction Introspection

The withdraw instruction uses Solana's instruction introspection capability:

- Accesses the `Instructions` sysvar to read other instructions in the transaction
- Gets the instruction at relative index +1 (the Secp256r1 instruction)
- Extracts and parses the Secp256r1 signature data

This allows the authorization signature to be in a separate instruction, enabling flexible transaction construction.

## Security Model

**Core Security Invariant:**
No valid Secp256r1 signature → no state change

**Protections:**

- Signature verification ensures only the vault owner can authorize withdrawals
- Payer validation prevents signature replay to different recipients
- Expiry timestamps prevent indefinite signature reuse
- PDA derivation ensures vault accounts are cryptographically bound to Secp256r1 keys

**What a Malicious Relayer Cannot Do:**

- Forge signatures (requires private key in secure hardware)
- Modify signed message data (signature verification would fail)
- Change withdrawal parameters (payer is in signed message)
- Steal funds (signature must match vault owner)

**Worst Case:**
DoS attack (relayer refuses to submit transaction). User can switch to a different relayer.

## Building

```bash
cargo build-sbf
```

## Testing

The project includes test dependencies for local testing with `litesvm`. See the test files for examples of:

- Generating Secp256r1 keypairs
- Deriving vault PDAs
- Constructing deposit and withdraw transactions
- Using instruction introspection

## Dependencies

- `pinocchio`: Core Pinocchio framework
- `pinocchio-secp256r1-instruction`: Secp256r1 instruction parsing and verification
- `pinocchio-system`: System program CPI helpers

## Use Cases

This design enables:

- Walletless payments (Apple Pay-like UX)
- Gasless onboarding for Web2 apps
- Enterprise treasury approvals
- Biometric DAO voting
- Subscription payments
- Secure recovery without seed phrases
- Non-custodial exchanges with Web2 UX

## Differences from Ethereum Account Abstraction

Unlike Ethereum-style account abstraction:

- No new account type required
- No protocol changes needed
- Just program-level signature verification
- Solana stays fast and simple

## See Also

For more details on the design philosophy, see `src/secp256r1.md`.
