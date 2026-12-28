use base64::{engine::general_purpose::STANDARD, Engine};
use ring::{digest, signature};
use semver::Version;
use serde::Deserialize;

/// Standard padded Base64 of the native Ed25519 public key, never the seed.
pub const NATIVE_PUBLIC_KEY: &str = "SwJD9gClpM6aHs0HyIamiFPK5o7FRQ6GSsNvch9+010=";

// Discovery only. Never treat a version comparison as authorization to install.
#[derive(Deserialize)]
#[serde(tag = "channel")]
pub enum Release {
    #[serde(rename = "native-windows-x86_64")]
    Windows { version: Version },
}

pub fn available_version(
    json: &str,
    installed: &Version,
) -> Result<Option<Version>, serde_json::Error> {
    let Release::Windows { version } = serde_json::from_str(json)?;
    Ok(version.cmp_precedence(installed).is_gt().then_some(version))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedRelease {
    channel: String,
    version: Version,
    sha256: String,
    signature: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum VerificationError {
    InvalidManifest,
    InvalidSignature,
    NotNewer,
    DigestMismatch,
}

/// The trusted key must come from the application, never from release metadata.
pub fn verify_update(
    json: &str,
    installed: &Version,
    artifact: &[u8],
    trusted_key: &[u8; 32],
) -> Result<Version, VerificationError> {
    let signed = verify_manifest(json, installed, trusted_key)?;
    if STANDARD.encode(digest::digest(&digest::SHA256, artifact)) != signed.sha256 {
        return Err(VerificationError::DigestMismatch);
    }
    Ok(signed.version)
}

/// Authenticate metadata before offering an update. Still requires verify_update on the MSI.
pub fn verified_version(
    json: &str,
    installed: &Version,
    key: &[u8; 32],
) -> Result<Version, VerificationError> {
    verify_manifest(json, installed, key).map(|signed| signed.version)
}

fn verify_manifest(
    json: &str,
    installed: &Version,
    trusted_key: &[u8; 32],
) -> Result<SignedRelease, VerificationError> {
    use VerificationError::*;
    let signed: SignedRelease = serde_json::from_str(json).map_err(|_| InvalidManifest)?;
    let SignedRelease {
        channel,
        version,
        sha256,
        signature,
    } = &signed;
    if channel != "native-windows-x86_64"
        || STANDARD
            .decode(sha256)
            .map_or(true, |hash| hash.len() != 32)
    {
        return Err(InvalidManifest);
    }
    let message = format!("draftgap-update-v1\n{channel}\n{version}\n{sha256}");
    let signature = STANDARD.decode(signature).map_err(|_| InvalidSignature)?;
    signature::UnparsedPublicKey::new(&signature::ED25519, trusted_key)
        .verify(message.as_bytes(), &signature)
        .map_err(|_| InvalidSignature)?;
    if !version.cmp_precedence(installed).is_gt() {
        return Err(NotNewer);
    }
    Ok(signed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use serde_json::{json, Value};
    use VerificationError::*;

    const ARTIFACT: &[u8] = b"test executable";
    const CHANNEL: &str = "native-windows-x86_64";

    fn signed(channel: &str) -> (Value, [u8; 32]) {
        let key = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
        let sha256 = STANDARD.encode(digest::digest(&digest::SHA256, ARTIFACT));
        let payload = ["draftgap-update-v1", channel, "1.10.0", &sha256].join("\n");
        let manifest = json!({
            "channel": channel,
            "version": "1.10.0",
            "sha256": sha256,
            "signature": STANDARD.encode(key.sign(payload.as_bytes()).as_ref()),
        });
        (manifest, key.public_key().as_ref().try_into().unwrap())
    }

    fn verify(manifest: &Value, key: &[u8; 32]) -> Result<Version, VerificationError> {
        verify_update(&manifest.to_string(), &Version::new(1, 9, 0), ARTIFACT, key)
    }

    #[test]
    fn accepts_only_the_signed_artifact_and_trusted_key() {
        let (manifest, key) = signed(CHANNEL);
        assert_eq!(verify(&manifest, &key), Ok(Version::new(1, 10, 0)));
        assert_eq!(verify(&manifest, &[0; 32]), Err(InvalidSignature));
        assert_eq!(
            verify_update(
                &manifest.to_string(),
                &Version::new(1, 9, 0),
                b"changed",
                &key
            ),
            Err(DigestMismatch)
        );
    }

    #[test]
    fn rejects_tampered_metadata_and_missing_signature() {
        let (mut manifest, key) = signed(CHANNEL);
        for (field, value) in [
            ("version", json!("1.11.0")),
            ("sha256", json!(STANDARD.encode([0; 32]))),
            ("signature", json!(STANDARD.encode([0; 64]))),
            ("signature", json!("%%%")),
        ] {
            let mut changed = manifest.clone();
            changed[field] = value;
            assert_eq!(verify(&changed, &key), Err(InvalidSignature));
        }
        manifest.as_object_mut().unwrap().remove("signature");
        assert_eq!(verify(&manifest, &key), Err(InvalidManifest));
    }

    #[test]
    fn rejects_other_channels_even_if_signed_or_relabelled() {
        let (mut manifest, key) = signed("native-windows-arm64");
        assert_eq!(verify(&manifest, &key), Err(InvalidManifest));
        manifest["channel"] = json!(CHANNEL);
        assert_eq!(verify(&manifest, &key), Err(InvalidSignature));
    }

    #[test]
    fn rejects_signed_downgrades_and_replays() {
        let (manifest, key) = signed(CHANNEL);
        for installed in ["2.0.0", "1.10.0", "1.10.0+local"] {
            let installed = Version::parse(installed).unwrap();
            assert_eq!(
                verify_update(&manifest.to_string(), &installed, ARTIFACT, &key),
                Err(NotNewer)
            );
        }
    }

    #[test]
    fn rejects_legacy_tauri_releases() {
        let legacy = r#"{"version":"4.6.0","platforms":{"windows-x86_64":{}}}"#;
        assert!(available_version(legacy, &Version::new(0, 1, 0)).is_err());
    }

    #[test]
    fn compares_numeric_versions() {
        let json = r#"{"channel":"native-windows-x86_64","version":"1.10.0"}"#;
        let next = Version::new(1, 10, 0);
        assert_eq!(available_version(json, &next).unwrap(), None);
        assert_eq!(
            available_version(json, &Version::new(1, 9, 0)).unwrap(),
            Some(next)
        );
    }
}
