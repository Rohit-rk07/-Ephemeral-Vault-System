use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use rand::Rng;
use crate::errors::AppError;

const NONCE_SIZE: usize = 12; // 96 bits for GCM

/// Encrypt data using AES-256-GCM
pub fn encrypt(plaintext: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, AppError> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| AppError::EncryptionError("Invalid key size".to_string()))?;

    let mut rng = rand::thread_rng();
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    rng.fill(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, Payload::from(plaintext))
        .map_err(|_| AppError::EncryptionError("Encryption failed".to_string()))?;

    // Prepend nonce to ciphertext
    let mut result = nonce_bytes.to_vec();
    result.extend_from_slice(&ciphertext);

    Ok(result)
}

/// Decrypt data using AES-256-GCM
pub fn decrypt(ciphertext: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, AppError> {
    if ciphertext.len() < NONCE_SIZE {
        return Err(AppError::EncryptionError("Invalid ciphertext".to_string()));
    }

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| AppError::EncryptionError("Invalid key size".to_string()))?;

    let (nonce_bytes, encrypted_data) = ciphertext.split_at(NONCE_SIZE);
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, Payload::from(encrypted_data))
        .map_err(|_| AppError::EncryptionError("Decryption failed".to_string()))?;

    Ok(plaintext)
}

/// Derive a 256-bit key from a base64-encoded string
pub fn derive_key_from_base64(key_str: &str) -> Result<[u8; 32], AppError> {
    let key_bytes = base64::decode(key_str)
        .map_err(|_| AppError::EncryptionError("Invalid base64 key".to_string()))?;

    if key_bytes.len() != 32 {
        return Err(AppError::EncryptionError(
            "Key must be 32 bytes (256 bits)".to_string(),
        ));
    }

    let mut key = [0u8; 32];
    key.copy_from_slice(&key_bytes);
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let key = [0u8; 32];
        let plaintext = b"Hello, World!";

        let ciphertext = encrypt(plaintext, &key).unwrap();
        let decrypted = decrypt(&ciphertext, &key).unwrap();

        assert_eq!(plaintext, &decrypted[..]);
    }

    #[test]
    fn test_invalid_key_size() {
        // Provide a base64 key that's not 32 bytes when decoded
        let bad_key_b64 = base64::encode([0u8; 16]);
        let result = derive_key_from_base64(&bad_key_b64);
        assert!(result.is_err());
    }
}
