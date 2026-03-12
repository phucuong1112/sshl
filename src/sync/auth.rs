//! PAT management using the system keyring.

use crate::utils::error::{Result, SshlError};

const SERVICE_NAME: &str = "sshl";
const USERNAME: &str = "github_pat";

/// Store a GitHub PAT in the system keyring.
pub fn store_token(token: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, USERNAME)
        .map_err(|e| SshlError::AuthFailed(format!("Keyring error: {}", e)))?;
    entry
        .set_password(token)
        .map_err(|e| SshlError::AuthFailed(format!("Failed to store token: {}", e)))?;
    Ok(())
}

/// Retrieve the GitHub PAT from the system keyring.
pub fn get_token() -> Result<String> {
    let entry = keyring::Entry::new(SERVICE_NAME, USERNAME)
        .map_err(|e| SshlError::AuthFailed(format!("Keyring error: {}", e)))?;
    entry
        .get_password()
        .map_err(|e| SshlError::AuthFailed(format!("No token found: {}", e)))
}

/// Delete the stored GitHub PAT.
pub fn delete_token() -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, USERNAME)
        .map_err(|e| SshlError::AuthFailed(format!("Keyring error: {}", e)))?;
    entry
        .delete_password()
        .map_err(|e| SshlError::AuthFailed(format!("Failed to delete token: {}", e)))?;
    Ok(())
}

/// Check if a token is stored.
pub fn has_token() -> bool {
    get_token().is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_service_name() {
        assert_eq!(super::SERVICE_NAME, "sshl");
        assert_eq!(super::USERNAME, "github_pat");
    }
}
