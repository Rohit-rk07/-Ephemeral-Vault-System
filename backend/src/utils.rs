use chrono::Utc;

/// Calculate time remaining until expiry
pub fn time_remaining_seconds(expires_at: chrono::DateTime<Utc>) -> i64 {
    let now = Utc::now();
    let duration = expires_at.signed_duration_since(now);
    duration.num_seconds().max(0)
}

/// Validate Solana wallet address format
pub fn is_valid_solana_address(address: &str) -> bool {
    // Solana addresses are base58 encoded and 32-44 characters long
    if address.len() < 32 || address.len() > 44 {
        return false;
    }

    // Check if it's valid base58
    bs58::decode(address).into_vec().is_ok()
}

/// Validate email format (simple check)
pub fn is_valid_email(email: &str) -> bool {
    email.contains('@') && email.contains('.')
}

/// Generate a random nonce for replay attack prevention
pub fn generate_nonce() -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::thread_rng();

    (0..32)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_solana_address() {
        let valid_addr = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";
        assert!(is_valid_solana_address(valid_addr));
    }

    #[test]
    fn test_invalid_solana_address() {
        assert!(!is_valid_solana_address("invalid"));
        assert!(!is_valid_solana_address(""));
    }

    #[test]
    fn test_valid_email() {
        assert!(is_valid_email("user@example.com"));
    }

    #[test]
    fn test_invalid_email() {
        assert!(!is_valid_email("invalid"));
        assert!(!is_valid_email("user@"));
    }

    #[test]
    fn test_generate_nonce() {
        let nonce = generate_nonce();
        assert_eq!(nonce.len(), 32);
    }
}
