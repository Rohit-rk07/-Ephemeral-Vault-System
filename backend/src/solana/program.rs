use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

/// Program ID and IDL management
pub struct ProgramConfig {
    pub program_id: Pubkey,
}

impl ProgramConfig {
    pub fn new(program_id_str: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let program_id = Pubkey::from_str(program_id_str)?;
        Ok(ProgramConfig { program_id })
    }

    /// TODO: Load IDL from on-chain
    pub async fn load_idl() -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        Err("Not yet implemented".into())
    }
}
