//! The signature check. It is the one the Tauri updater does: the public key and the signature are both the base64 of the text of a
//! minisign file. Nothing is installed that does not pass.

use std::fs;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};

use crate::error::{Error, Result};

fn decode_text(label: &str, base64_text: &str) -> Result<String> {
    let bytes = STANDARD
        .decode(base64_text.trim())
        .map_err(|e| Error::Signature(format!("{label} is not base64: {e}")))?;
    String::from_utf8(bytes).map_err(|_| Error::Signature(format!("{label} is not text")))
}

/// Checks `data` against the signature of the feed and the public key of the catalogue.
pub fn verify(data: &[u8], pubkey_base64: &str, signature_base64: &str) -> Result<()> {
    let key = PublicKey::decode(&decode_text("the public key", pubkey_base64)?)
        .map_err(|e| Error::Signature(format!("the public key is unusable: {e}")))?;
    let signature = Signature::decode(&decode_text("the signature", signature_base64)?)
        .map_err(|e| Error::Signature(format!("the signature is unusable: {e}")))?;
    // Legacy signatures (not pre-hashed) are what the Tauri signer writes, as for the updater itself.
    key.verify(data, &signature, true)
        .map_err(|e| Error::Signature(e.to_string()))
}

/// Checks a downloaded file. The whole file is read: legacy signatures cover the bytes as a whole.
pub fn verify_file(path: &Path, pubkey_base64: &str, signature_base64: &str) -> Result<()> {
    let data = fs::read(path)?;
    verify(&data, pubkey_base64, signature_base64)
}

#[cfg(test)]
pub(crate) mod tests {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;

    use super::verify;

    /// A fresh key pair and the signature of `data`, both in the form the catalogue and the feed carry them.
    pub(crate) fn sign(data: &[u8]) -> (String, String) {
        let pair = minisign::KeyPair::generate_unencrypted_keypair(minisign::KeyAlgorithm::Ed25519)
            .unwrap();
        let signature = minisign::sign(
            Some(&pair.pk),
            &pair.sk,
            data,
            Some("trusted"),
            Some("untrusted"),
        )
        .unwrap();
        (
            STANDARD.encode(pair.pk.to_box().unwrap().to_string()),
            STANDARD.encode(signature.to_string()),
        )
    }

    #[test]
    fn a_matching_signature_passes() {
        let (key, signature) = sign(b"the app");
        assert!(verify(b"the app", &key, &signature).is_ok());
    }

    #[test]
    fn changed_data_fails() {
        let (key, signature) = sign(b"the app");
        assert!(verify(b"the app!", &key, &signature).is_err());
    }

    #[test]
    fn a_signature_of_another_key_fails() {
        let (_, signature) = sign(b"the app");
        let (other_key, _) = sign(b"the app");
        assert!(verify(b"the app", &other_key, &signature).is_err());
    }

    #[test]
    fn garbage_in_place_of_key_or_signature_fails_instead_of_passing() {
        let (key, signature) = sign(b"the app");
        assert!(verify(b"the app", "%%%", &signature).is_err());
        assert!(verify(b"the app", &key, "%%%").is_err());
        assert!(verify(b"the app", &key, &STANDARD.encode("not a signature")).is_err());
        assert!(verify(b"the app", "", "").is_err());
    }

    /// The key of Siderea Show in the catalogue and a signature made up of nothing: both parse, the check fails at the match.
    #[test]
    fn the_catalogue_keys_are_usable_keys() {
        let catalog = crate::catalog::Catalog::embedded();
        for app in catalog.visible().filter(|app| !app.coming_soon) {
            let key = app.pubkey.as_deref().unwrap();
            let (_, foreign) = sign(b"x");
            let err = verify(b"x", key, &foreign).unwrap_err().to_string();
            assert!(err.contains("signature"), "{}: {err}", app.id);
            assert!(!err.contains("unusable"), "{}: {err}", app.id);
        }
    }
}
