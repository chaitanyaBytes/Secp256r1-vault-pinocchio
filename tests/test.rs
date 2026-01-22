use litesvm::LiteSVM;
use p256::ecdsa::signature::Signer as EcdsaSigner;
use p256::ecdsa::{SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    sysvar,
    transaction::Transaction,
};
use solana_system_interface::program;
use std::str::FromStr;

const SECP256R1_PROGRAM_ID: &str = "Secp256r1SigVerify1111111111111111111111111";

#[test]
pub fn test_secp256r1_vault_deposit() {
    let mut svm = LiteSVM::new()
        .with_precompiles()
        .with_sysvars()
        .with_sigverify(false);

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL)
        .expect("failed to airdrop");

    let program_id_bytes: [u8; 32] = [
        0x0f, 0x1e, 0x6b, 0x14, 0x21, 0xc0, 0x4a, 0x07, 0x04, 0x31, 0x26, 0x5c, 0x19, 0xc5, 0xbb,
        0xee, 0x19, 0x92, 0xba, 0xe8, 0xaf, 0xd1, 0xcd, 0x07, 0x8e, 0xf8, 0xaf, 0x70, 0x47, 0xdc,
        0x11, 0xf7,
    ];
    let program_id = Pubkey::from(program_id_bytes);
    let program_bytes = include_bytes!("../../target/deploy/secp256r1_vault_pinocchio.so");

    svm.add_program(program_id, program_bytes)
        .expect("failed to add program");

    // Generate Secp256r1 keypair
    let signing_key = SigningKey::random(&mut rand::thread_rng());
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_point = verifying_key.to_encoded_point(true); // Compressed format (33 bytes)
    let secp256r1_pubkey: [u8; 33] = pubkey_point.as_bytes().try_into().unwrap();

    // Derive vault PDA
    let (vault_address, _bump) = Pubkey::find_program_address(
        &[b"vault", &secp256r1_pubkey[..1], &secp256r1_pubkey[1..33]],
        &program_id,
    );

    // Test deposit instruction
    let deposit_amount = 5 * LAMPORTS_PER_SOL;
    let mut deposit_ix_data = vec![0u8]; // Discriminator
    deposit_ix_data.extend_from_slice(&secp256r1_pubkey);
    deposit_ix_data.extend_from_slice(&deposit_amount.to_le_bytes());

    let deposit_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(vault_address, false),
            AccountMeta::new_readonly(program::ID, false),
        ],
        data: deposit_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[deposit_ix],
        Some(&payer.pubkey()),
        &[&payer],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    if let Ok(response) = &result {
        let logs = response.pretty_logs();
        println!("deposit transaction logs:\n{}", logs);
    } else if let Err(e) = &result {
        eprintln!("deposit transaction failed: {:?}", e);
    }
    result.expect("Failed to deposit");

    // Verify vault has funds
    let vault_account = svm.get_account(&vault_address).unwrap();
    assert_eq!(vault_account.lamports, deposit_amount);
}

#[test]
pub fn test_secp256r1_vault_withdraw() {
    let mut svm = LiteSVM::new().with_precompiles().with_sysvars();

    let payer = Keypair::new();
    let service_provider = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL)
        .expect("failed to airdrop");
    svm.airdrop(&service_provider.pubkey(), 10 * LAMPORTS_PER_SOL)
        .expect("failed to airdrop");

    let program_id_bytes: [u8; 32] = [
        0x0f, 0x1e, 0x6b, 0x14, 0x21, 0xc0, 0x4a, 0x07, 0x04, 0x31, 0x26, 0x5c, 0x19, 0xc5, 0xbb,
        0xee, 0x19, 0x92, 0xba, 0xe8, 0xaf, 0xd1, 0xcd, 0x07, 0x8e, 0xf8, 0xaf, 0x70, 0x47, 0xdc,
        0x11, 0xf7,
    ];
    let program_id = Pubkey::from(program_id_bytes);
    let program_bytes = include_bytes!("../../target/deploy/secp256r1_vault_pinocchio.so");

    svm.add_program(program_id, program_bytes)
        .expect("failed to add program");

    // Generate Secp256r1 keypair (vault owner)
    let signing_key = SigningKey::random(&mut rand::thread_rng());
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_point_compressed = verifying_key.to_encoded_point(true); // Compressed for PDA
    let secp256r1_pubkey: [u8; 33] = pubkey_point_compressed.as_bytes().try_into().unwrap();

    // Derive vault PDA
    let (vault_address, bump) = Pubkey::find_program_address(
        &[b"vault", &secp256r1_pubkey[..1], &secp256r1_pubkey[1..33]],
        &program_id,
    );

    // 1. Deposit funds into vault
    let deposit_amount = 5 * LAMPORTS_PER_SOL;
    let mut deposit_ix_data = vec![0u8];
    deposit_ix_data.extend_from_slice(&secp256r1_pubkey);
    deposit_ix_data.extend_from_slice(&deposit_amount.to_le_bytes());

    let deposit_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(vault_address, false),
            AccountMeta::new_readonly(program::ID, false),
        ],
        data: deposit_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[deposit_ix],
        Some(&payer.pubkey()),
        &[&payer],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    if let Ok(response) = &result {
        let logs = response.pretty_logs();
        println!("deposit transaction logs:\n{}", logs);
    } else if let Err(e) = &result {
        eprintln!("deposit transaction failed: {:?}", e);
    }
    result.expect("Failed to deposit");

    let vault_account_before = svm.get_account(&vault_address).unwrap();
    assert_eq!(vault_account_before.lamports, deposit_amount);

    // 2. Create Secp256r1 signature for withdrawal
    // Message format: payer_pubkey (32 bytes) + expiry (8 bytes)
    let expiry_timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        + 3600; // 1 hour from now

    let mut message = [0u8; 40];
    message[0..32].copy_from_slice(payer.pubkey().as_ref());
    message[32..40].copy_from_slice(&expiry_timestamp.to_le_bytes());

    // Sign the message hash (Solana Secp256r1 program hashes the message data and verifies)
    // We sign the hash, but include the raw message in instruction data
    let message_hash = Sha256::digest(&message);
    let signature: p256::ecdsa::Signature = signing_key.sign(&message_hash);

    // Extract r and s values (32 bytes each)
    let (r, s) = signature.split_bytes();
    let r_bytes: [u8; 32] = r.into();
    let s_bytes: [u8; 32] = s.into();

    // Extract public key - use compressed format (33 bytes) for instruction
    // Compressed format: 1 byte (0x02 or 0x03) + 32 bytes x-coordinate
    let compressed_pubkey: [u8; 33] = pubkey_point_compressed.as_bytes().try_into().unwrap();

    // Create Secp256r1 instruction data
    // Solana Secp256r1 instruction format (similar to secp256k1):
    // - num_signatures (1 byte)
    // - For each signature:
    //   - recovery_id (1 byte)
    //   - r (32 bytes)
    //   - s (32 bytes)
    //   - pubkey (33 bytes) - compressed public key
    //   - message_data_offset (2 bytes, little-endian)
    //   - message_data_size (2 bytes, little-endian)
    // - message_data (variable length)
    let message_data_offset = 1 + (1 + 32 + 32 + 33 + 2 + 2); // Offset to message data
    let message_data_size = message.len() as u16;

    let mut secp256r1_ix_data = Vec::with_capacity(message_data_offset + message.len());
    secp256r1_ix_data.push(1); // Number of signatures
    secp256r1_ix_data.push(0); // Recovery ID (0-3, use 0 as default)
    secp256r1_ix_data.extend_from_slice(&r_bytes);
    secp256r1_ix_data.extend_from_slice(&s_bytes);
    secp256r1_ix_data.extend_from_slice(&compressed_pubkey); // Use compressed pubkey (33 bytes)
    secp256r1_ix_data.extend_from_slice(&message_data_offset.to_le_bytes());
    secp256r1_ix_data.extend_from_slice(&message_data_size.to_le_bytes());
    secp256r1_ix_data.extend_from_slice(&message); // Message data

    let secp256r1_program_id = Pubkey::from_str(SECP256R1_PROGRAM_ID).unwrap();

    let secp256r1_ix = Instruction {
        program_id: secp256r1_program_id,
        accounts: vec![],
        data: secp256r1_ix_data,
    };

    // 3. Create withdraw instruction
    let mut withdraw_ix_data = vec![1u8]; // Discriminator
    withdraw_ix_data.push(bump);

    let instructions_sysvar = sysvar::instructions::id();
    let withdraw_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(vault_address, false),
            AccountMeta::new_readonly(instructions_sysvar, false),
            AccountMeta::new_readonly(program::ID, false),
        ],
        data: withdraw_ix_data,
    };

    // Transaction: [Withdraw instruction, Secp256r1 instruction]
    // Withdraw instruction at index 0 will read Secp256r1 instruction at index 1 via introspection
    // Service provider pays fees, but payer must also sign since it's marked as signer in withdraw instruction
    let tx = Transaction::new_signed_with_payer(
        &[withdraw_ix, secp256r1_ix],
        Some(&service_provider.pubkey()),
        &[&service_provider, &payer],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    if let Ok(response) = &result {
        let logs = response.pretty_logs();
        println!("withdraw transaction logs:\n{}", logs);
    } else if let Err(e) = &result {
        eprintln!("withdraw transaction failed: {:?}", e);
    }
    result.expect("Failed to withdraw");

    let vault_account_after = svm.get_account(&vault_address);
    assert!(vault_account_after.is_none() || vault_account_after.unwrap().lamports == 0);

    let payer_account = svm.get_account(&payer.pubkey()).unwrap();
    assert!(payer_account.lamports > 10 * LAMPORTS_PER_SOL);
}
