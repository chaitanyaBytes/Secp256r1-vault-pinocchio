# Secp256r1 Vault Design

## 1. What Problem This Design Solves

Traditional Solana programs assume:

- Ed25519 wallets
- Users pay fees
- Authorization = fee payer

This leads to:

- Wallet installs
- Seed phrases
- Poor mobile UX
- Friction for non-crypto users

Your design breaks this coupling.

## 2. What Secp256r1 Brings to the Table

Secp256r1 (P-256) is the elliptic curve used by:

- Passkeys (WebAuthn)
- Secure Enclave / TPM
- Face ID / Touch ID–backed authentication
- Enterprise identity systems

**Key property:**

The private key never leaves secure hardware — it can only sign.

This makes it ideal for user authentication, not for paying fees.

## 3. Core Idea: Separate Authorization from Fee Payment

You split roles cleanly:

| Role          | Who                                  |
|---------------|--------------------------------------|
| Authorization | User (Secp256r1 signature)           |
| Fee payment   | Service provider (normal Solana key) |

This enables:

- Gasless UX
- Walletless onboarding
- Biometric authentication

## 4. How Authorization Works Technically

Instead of relying on Solana's runtime signer model:

1. The user signs a message using Secp256r1 (via passkey / biometric)
2. The signature is passed in instruction data
3. Your program verifies the signature itself
4. If verification fails → instruction fails.

**There is no `is_signer` for Secp256r1.**

## 5. Why Signatures Must Be in Instruction Data

**Normal Solana:**

- Runtime verifies Ed25519 signatures
- Program sees only `is_signer = true`

**Your model:**

- Runtime does NOT understand Secp256r1
- Program must:
  - receive signature bytes
  - verify them explicitly

**So:**

The signature itself becomes the authorization proof.

## 6. The Vault Model

The vault stores:

- A Secp256r1 public key (or its hash)
- Minimal state

Every sensitive instruction:

1. Reconstructs the message
2. Verifies the Secp256r1 signature
3. Applies state change only if valid

The vault does not care who pays gas.

## 7. What the Service Provider Does

The service provider is:

- A backend
- A relayer
- An exchange
- A DAO treasury

They:

- Submit transactions
- Pay fees
- Relay user intent

They cannot:

- Forge signatures
- Change parameters
- Steal funds

They are just a courier.

## 8. Why This Is Secure

**Security invariant:**

No valid Secp256r1 signature → no state change

Even a malicious relayer:

- Can't modify signed data
- Can't act without user consent

**Worst case:**

DoS (user switches relayer)

## 9. What This Enables (Real Use Cases)

This model unlocks:

- Walletless payments (Apple Pay–like UX)
- Gasless onboarding for Web2 apps
- Enterprise treasury approvals
- Biometric DAO voting
- Subscription payments
- Secure recovery without seed phrases
- Non-custodial exchanges with Web2 UX

All without weakening cryptography.

## 10. How This Differs from Account Abstraction Elsewhere

Compared to Ethereum-style AA:

- No new account type
- No protocol changes
- Just program-level verification

Solana stays fast and simple.
