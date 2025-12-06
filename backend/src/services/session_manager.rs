use solana_sdk::signer::keypair::Keypair;
use solana_sdk::signer::Signer;
use crate::errors::AppError;
use crate::crypto::encryption::{encrypt, decrypt, derive_key_from_base64};

/// Session manager handles ephemeral keypair generation and storage
pub struct SessionManager;

impl SessionManager {
    /// Generate a new ephemeral keypair
    pub fn generate_ephemeral_keypair() -> Result<Keypair, AppError> {
        Ok(Keypair::new())
    }

    /// Get the public key from a keypair
    pub fn get_public_key(keypair: &Keypair) -> String {
        keypair.pubkey().to_string()
    }

    /// Encrypt keypair for storage using AES-256-GCM
    pub fn encrypt_keypair(keypair: &Keypair, encryption_key: &str) -> Result<String, AppError> {
        // Derive 256-bit key from base64 string
        let key = derive_key_from_base64(encryption_key)?;

        // Get keypair bytes (secret key)
        let keypair_bytes = keypair.to_bytes();

        // Encrypt
        let encrypted_bytes = encrypt(&keypair_bytes, &key)?;

        // Encode as base64 for storage
        let encrypted_b64 = base64::encode(&encrypted_bytes);

        Ok(encrypted_b64)
    }

    /// Decrypt keypair from storage
    pub fn decrypt_keypair(encrypted_b64: &str, encryption_key: &str) -> Result<Keypair, AppError> {
        // Derive 256-bit key from base64 string
        let key = derive_key_from_base64(encryption_key)?;

        // Decode from base64
        let encrypted_bytes = base64::decode(encrypted_b64)
            .map_err(|_| AppError::EncryptionError("Invalid base64 encrypted keypair".to_string()))?;

        // Decrypt
        let keypair_bytes = decrypt(&encrypted_bytes, &key)?;

        // Reconstruct keypair
        if keypair_bytes.len() != 64 {
            return Err(AppError::EncryptionError(
                "Invalid keypair size after decryption".to_string(),
            ));
        }

        let mut bytes = [0u8; 64];
        bytes.copy_from_slice(&keypair_bytes);

        Keypair::from_bytes(&bytes)
            .map_err(|_| AppError::EncryptionError("Failed to reconstruct keypair".to_string()))
    }

    /// Create a new session with ephemeral keypair
    pub async fn create_session(
        encryption_key: &str,
    ) -> Result<(String, String), AppError> {
        // Generate ephemeral keypair
        let keypair = Self::generate_ephemeral_keypair()?;

        // Get public key
        let ephemeral_wallet = Self::get_public_key(&keypair);

        // Encrypt private key for storage
        let encrypted_private_key = Self::encrypt_keypair(&keypair, encryption_key)?;

        Ok((ephemeral_wallet, encrypted_private_key))
    }

    /// Retrieve and decrypt ephemeral keypair for signing
    pub fn get_ephemeral_keypair(
        encrypted_private_key: &str,
        encryption_key: &str,
    ) -> Result<Keypair, AppError> {
        Self::decrypt_keypair(encrypted_private_key, encryption_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_keypair() {
        let keypair = SessionManager::generate_ephemeral_keypair().unwrap();
        let pubkey = SessionManager::get_public_key(&keypair);
        assert!(!pubkey.is_empty());
        assert!((43..=44).contains(&pubkey.len())); // Solana pubkey base58 length can be 43 or 44
    }

    #[test]
    fn test_encrypt_decrypt_keypair() {
        let keypair = SessionManager::generate_ephemeral_keypair().unwrap();
        let encryption_key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="; // base64 32 bytes

        let encrypted = SessionManager::encrypt_keypair(&keypair, encryption_key).unwrap();
        let decrypted = SessionManager::decrypt_keypair(&encrypted, encryption_key).unwrap();

        assert_eq!(keypair.pubkey(), decrypted.pubkey());
    }

    #[test]
    fn test_create_session() {
        let encryption_key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        let (ephemeral_wallet, encrypted_key) =
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(SessionManager::create_session(encryption_key))
                .unwrap();

        assert!(!ephemeral_wallet.is_empty());
        assert!(!encrypted_key.is_empty());
    }

    #[test]
    fn test_invalid_encryption_key() {
        let keypair = SessionManager::generate_ephemeral_keypair().unwrap();
        let invalid_key = "invalid";

        let result = SessionManager::encrypt_keypair(&keypair, invalid_key);
        assert!(result.is_err());
    }
}
