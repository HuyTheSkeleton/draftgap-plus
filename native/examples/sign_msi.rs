//! Offline packaging tool. The release public key is pinned at compile time, not read from assets.
use base64::{engine::general_purpose::STANDARD, Engine};
use draftgap_native::updates;
use ring::{
    digest,
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use semver::Version;
use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

const CHANNEL: &str = "native-windows-x86_64";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn write_new(path: &Path, data: &[u8]) {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap()
        .write_all(data)
        .unwrap();
}

fn main() {
    let mut args = env::args().skip(1);
    let mode = args.next().expect("expected dry-run or release");
    let directory = args.next().expect("expected output directory");
    let dir = Path::new(&directory);
    let name = format!("DraftGapPlus-{VERSION}-windows-x86_64.msi");
    let artifact = fs::read(dir.join(&name)).expect("missing final MSI");
    assert!(!artifact.is_empty());
    let (key, trusted): (_, [u8; 32]) = match mode.as_str() {
        "dry-run" => {
            let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
            let key = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
            let public = key.public_key().as_ref().try_into().unwrap();
            (key, public)
        }
        "release" => {
            let public =
                option_env!("NATIVE_ED25519_PUBLIC_KEY").expect("missing pinned public key");
            if Version::parse(VERSION).unwrap().pre.is_empty() {
                assert_eq!(
                    public,
                    updates::NATIVE_PUBLIC_KEY,
                    "app and release pins differ"
                );
            }
            let seed = STANDARD
                .decode(env::var("NATIVE_ED25519_SEED").expect("missing signing seed"))
                .expect("invalid signing seed");
            let key = Ed25519KeyPair::from_seed_unchecked(&seed).expect("expected a 32-byte seed");
            (
                key,
                STANDARD
                    .decode(public)
                    .unwrap()
                    .try_into()
                    .expect("expected a 32-byte public key"),
            )
        }
        _ => panic!("unknown signing mode"),
    };
    let hash = digest::digest(&digest::SHA256, &artifact);
    let sha256 = STANDARD.encode(hash);
    let message = format!("draftgap-update-v1\n{CHANNEL}\n{VERSION}\n{sha256}");
    let manifest = serde_json::json!({
        "channel": CHANNEL, "version": VERSION, "sha256": sha256,
        "signature": STANDARD.encode(key.sign(message.as_bytes()).as_ref()),
    })
    .to_string();
    // Simulate an older installation; the app verifier checks both signature and final bytes.
    updates::verify_update(&manifest, &Version::new(0, 0, 0), &artifact, &trusted)
        .expect("MSI verification failed");
    let hex: String = hash
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    write_new(&dir.join(format!("{CHANNEL}.json")), manifest.as_bytes());
    write_new(
        &dir.join("SHA256SUMS.txt"),
        format!("{hex}  {name}\n").as_bytes(),
    );
}
