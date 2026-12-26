use semver::Version;
use serde::Deserialize;

// Discovery only. Never treat a version comparison as authorization to install.
#[derive(Deserialize)]
#[serde(tag = "channel")]
pub enum Release {
    #[serde(rename = "native-windows-x86_64")]
    Windows { version: Version },
}

pub fn available_version(json: &str, installed: &Version) -> Result<Option<Version>, serde_json::Error> {
    let Release::Windows { version } = serde_json::from_str(json)?;
    Ok(version.cmp_precedence(installed).is_gt().then_some(version))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(available_version(json, &Version::new(1, 9, 0)).unwrap(), Some(next));
    }
}
