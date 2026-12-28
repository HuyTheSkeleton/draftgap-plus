use crate::ui::DraftWindow;
use base64::{engine::general_purpose::STANDARD, Engine};
use draftgap_native::{league, updates};
use reqwest::{blocking::Client, redirect::Policy};
use semver::Version;
use slint::ComponentHandle;
use std::{
    env, fs,
    io::{self, Read},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, SystemTime},
};
use tempfile::TempDir;

const RELEASES: &str = "https://github.com/HuyTheSkeleton/draftgap-plus/releases";
const MANIFEST: &str = "native-windows-x86_64.json";
const MAX_MSI: u64 = 128 * 1024 * 1024;
const NETWORK: &str = "Update download failed. Check your connection and try again later.";
const INVALID: &str = "Update verification failed. Retry later or contact support.";
const DISK: &str = "Cannot stage update. Check free space and permissions, then retry.";
const DEFER: &str = "Update postponed. Close League, then check for updates again.";
type Result<T> = std::result::Result<T, &'static str>;

fn installed() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap()
}

struct Feed {
    key: [u8; 32],
    local: Option<PathBuf>,
}

impl Feed {
    fn configured() -> Result<Self> {
        let (key, local) = match option_env!("DRAFTGAP_REHEARSAL_DIR") {
            Some(dir) if installed().pre.starts_with("dev.") && Path::new(dir).is_absolute() => (
                option_env!("NATIVE_ED25519_PUBLIC_KEY").unwrap_or_default(),
                Some(PathBuf::from(dir)),
            ),
            Some(_) => {
                return Err("Invalid rehearsal build. Use an absolute directory and a dev version.")
            }
            None => (updates::NATIVE_PUBLIC_KEY, None),
        };
        let key = STANDARD
            .decode(key)
            .ok()
            .and_then(|v| v.try_into().ok())
            .ok_or("Updates are not configured in this build. Use a trusted installer.")?;
        Ok(Self { key, local })
    }

    fn fetch(&self, version: Option<&Version>) -> Result<Vec<u8>> {
        let (name, url, limit) = asset(version);
        if let Some(dir) = &self.local {
            return bounded(fs::File::open(dir.join(name)).map_err(|_| NETWORK)?, limit);
        }

        let client = Client::builder()
            .https_only(true)
            .redirect(Policy::custom(|attempt| {
                let url = attempt.url();
                if attempt.previous().len() < 5
                    && url.scheme() == "https"
                    && url.port().is_none()
                    && matches!(
                        url.host_str(),
                        Some(
                            "github.com"
                                | "release-assets.githubusercontent.com"
                                | "objects.githubusercontent.com"
                        )
                    )
                {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(if limit == MAX_MSI { 120 } else { 15 }))
            .build()
            .map_err(|_| NETWORK)?;
        retry(
            || {
                let response = client.get(&url).send().map_err(io::Error::other)?;
                if response.status() != reqwest::StatusCode::OK
                    || response.content_length().is_some_and(|n| n > limit)
                {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                Ok(response)
            },
            thread::sleep,
        )
        .and_then(|response| bounded(response, limit))
    }

    fn check(self) -> Result<Option<Offer>> {
        let json = String::from_utf8(self.fetch(None)?).map_err(|_| INVALID)?;
        let Some(version) = updates::available_version(&json, &installed()).map_err(|_| INVALID)?
        else {
            return Ok(None);
        };
        if !eligible(&version, self.local.is_some()) {
            return Ok(None);
        }
        updates::verified_version(&json, &installed(), &self.key).map_err(|_| INVALID)?;
        Ok(Some(Offer {
            feed: self,
            json,
            version,
        }))
    }
}

fn asset(version: Option<&Version>) -> (String, String, u64) {
    match version {
        None => (
            MANIFEST.into(),
            format!("{RELEASES}/latest/download/{MANIFEST}"),
            16384,
        ),
        Some(v) => {
            let name = format!("DraftGapPlus-{v}-windows-x86_64.msi");
            let url = format!("{RELEASES}/download/native-v{v}/{name}");
            (name, url, MAX_MSI)
        }
    }
}

fn eligible(v: &Version, rehearsal: bool) -> bool {
    v.build.is_empty()
        && (1..=255).contains(&v.major)
        && v.minor <= 255
        && v.patch <= 654
        && if rehearsal {
            v.pre
                .strip_prefix("dev.")
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|n| (1..=98).contains(&n))
        } else {
            v.pre.is_empty()
        }
}

fn retry<T>(mut get: impl FnMut() -> io::Result<T>, sleep: impl Fn(Duration)) -> Result<T> {
    for delay in [1, 2, 0] {
        match get() {
            Ok(response) => return Ok(response),
            Err(e) if delay == 0 || e.kind() == io::ErrorKind::InvalidData => break,
            Err(_) => sleep(Duration::from_secs(delay)),
        }
    }
    Err(NETWORK)
}

fn bounded(reader: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| NETWORK)?;
    if bytes.is_empty() || bytes.len() as u64 > limit {
        return Err(INVALID);
    }
    Ok(bytes)
}

struct Offer {
    feed: Feed,
    json: String,
    version: Version,
}

impl Offer {
    fn verify(&self, bytes: &[u8]) -> Result<()> {
        let verified = updates::verify_update(&self.json, &installed(), bytes, &self.feed.key)
            .map_err(|_| INVALID)?;
        if verified != self.version {
            return Err(INVALID);
        }
        Ok(())
    }

    fn stage(self, root: &Path) -> Result<Staged> {
        let bytes = self.feed.fetch(Some(&self.version))?;
        self.verify(&bytes)?;
        let dir = tempfile::Builder::new()
            .prefix("update-")
            .tempdir_in(root)
            .map_err(|_| DISK)?;
        fs::write(dir.path().join("update.msi"), bytes).map_err(|_| DISK)?;
        Ok(Staged { dir, offer: self })
    }
}

pub struct Staged {
    dir: TempDir,
    offer: Offer,
}

impl Staged {
    // The helper owns cleanup only after it confirms it has locked the very same bytes.
    fn handoff(self, launch: impl FnOnce(&Path, &str) -> Result<()>) -> Result<()> {
        let path = self.dir.path().join("update.msi");
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .map_err(|_| DISK)?;
        let bytes = bounded(&lock, MAX_MSI)?;
        self.offer.verify(&bytes)?;
        let hash = STANDARD.encode(ring::digest::digest(&ring::digest::SHA256, &bytes));
        launch(&path, &hash)?;
        let _ = self.dir.keep();
        Ok(())
    }

    pub fn finish(self) {
        if let Err(reason) = self.handoff(launch_installer) {
            let text: Vec<_> = format!("{reason} Reopen DraftGap+ from Start.\0")
                .encode_utf16()
                .collect();
            // SAFETY: both strings are NUL terminated and live through the call.
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    windows_sys::w!("DraftGap+"),
                    0x10,
                );
            }
        }
    }
}

fn local_app_data() -> Result<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or(DISK)
}

fn launch_installer(path: &Path, hash: &str) -> Result<()> {
    const FAILURE: &str =
        "Windows update helper failed. Check PowerShell permissions and try again.";
    if !league::clear_for_update() {
        return Err(DEFER);
    }
    let system = PathBuf::from(env::var_os("SystemRoot").ok_or(FAILURE)?).join("System32");
    let script = include_str!("install_update.ps1")
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    let mut child = Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
        .arg(STANDARD.encode(script))
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .env("DG_PARENT", std::process::id().to_string())
        .env("DG_MSI", path)
        .env("DG_HASH", hash)
        .env(
            "DG_APP",
            local_app_data()?.join(r"Programs\DraftGapPlusNative\draftgap-native.exe"),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| FAILURE)?;
    let mut stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut ready = [0];
        let _ = tx.send(stdout.read_exact(&mut ready).is_ok() && ready == [1]);
    });
    if rx.recv_timeout(Duration::from_secs(20)) != Ok(true) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(FAILURE);
    }
    Ok(())
}

fn startup_due(root: &Path) -> bool {
    let stamp = root.join("last-update-check");
    if fs::metadata(&stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < Duration::from_secs(6 * 3600))
    {
        return false;
    }
    fs::write(stamp, []).is_ok()
}

fn directory() -> Result<PathBuf> {
    let root = local_app_data()?.join("DraftGapPlus");
    fs::create_dir_all(&root).map_err(|_| DISK)?;
    Ok(root)
}

// Invalidate queued worker completions when the user cancels or starts another check.
fn reset(app: &DraftWindow, message: &str) -> i32 {
    app.set_update_job(app.get_update_job().wrapping_add(1));
    app.set_update_status(message.into());
    app.set_update_offered(false);
    app.set_update_working(!message.is_empty());
    app.get_update_job()
}

fn check(app: &DraftWindow, automatic: bool, ready: mpsc::Sender<Staged>) {
    if app.get_update_working() {
        return;
    }
    let job = if automatic {
        app.get_update_job()
    } else {
        reset(app, "Checking for updates…")
    };
    let app = app.as_weak();
    thread::spawn(move || {
        let result = Feed::configured().and_then(|feed| {
            if automatic && !startup_due(&directory()?) {
                return Ok(None);
            }
            feed.check()
        });
        let clear = league::clear_for_update();
        let _ = app.upgrade_in_event_loop(move |app| {
            if job != app.get_update_job() {
                return;
            }
            app.set_update_working(false);
            match result {
                Ok(Some(offer)) if clear || !app.get_disable_lcu() => {
                    app.set_update_status(
                        format!(
                            "DraftGap+ {} available. Close League before updating.",
                            offer.version
                        )
                        .into(),
                    );
                    app.set_update_offered(true);
                    let weak = app.as_weak();
                    let offer = std::cell::RefCell::new(Some(offer));
                    app.on_install_update(move || {
                        let app = weak.unwrap();
                        if job != app.get_update_job() || app.get_update_blocked() {
                            return;
                        }
                        if let Some(offer) = offer.take() {
                            install(&app, offer, ready.clone());
                        }
                    });
                }
                Ok(Some(_)) if !automatic => app.set_update_status(DEFER.into()),
                Ok(None) if !automatic => {
                    app.set_update_status("No newer update available.".into())
                }
                Err(reason) if !automatic => app.set_update_status(reason.into()),
                _ => {}
            }
        });
    });
}

fn install(app: &DraftWindow, offer: Offer, ready: mpsc::Sender<Staged>) {
    let job = reset(app, "Downloading and verifying update…");
    let app = app.as_weak();
    thread::spawn(move || {
        let result = (|| {
            if !league::clear_for_update() {
                return Err(DEFER);
            }
            let staged = offer.stage(&directory()?)?;
            if !league::clear_for_update() {
                return Err(DEFER);
            }
            Ok(staged)
        })();
        let _ = app.upgrade_in_event_loop(move |app| {
            if job != app.get_update_job() {
                return;
            }
            app.set_update_working(false);
            match result {
                Ok(_) if app.get_update_blocked() => app.set_update_status(DEFER.into()),
                Ok(staged) => {
                    if ready.send(staged).is_ok() {
                        let _ = slint::quit_event_loop();
                    }
                }
                Err(reason) => app.set_update_status(reason.into()),
            }
        });
    });
}

pub fn start(app: &DraftWindow) -> mpsc::Receiver<Staged> {
    let (ready, staged) = mpsc::channel();
    check(app, true, ready.clone());
    let weak = app.as_weak();
    app.on_check_update(move || check(&weak.unwrap(), false, ready.clone()));
    let weak = app.as_weak();
    app.on_dismiss_update(move || {
        reset(&weak.unwrap(), "");
    });
    staged
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::{
        digest,
        signature::{Ed25519KeyPair, KeyPair},
    };
    use serde_json::json;

    #[test]
    fn offline_and_timeout_back_off_then_stop() {
        for kind in [io::ErrorKind::NotConnected, io::ErrorKind::TimedOut] {
            let delays = std::cell::RefCell::new(Vec::new());
            let failure = retry::<()>(
                || Err(kind.into()),
                |d| delays.borrow_mut().push(d.as_secs()),
            );
            assert_eq!(failure, Err(NETWORK));
            assert_eq!(delays.into_inner(), [1, 2]);
        }
        assert!(bounded(&b"abcd"[..], 3).is_err());
        let root = tempfile::tempdir().unwrap();
        assert!(startup_due(root.path()));
        assert!(!startup_due(root.path()));
    }

    #[test]
    fn stable_assets_are_pinned() {
        assert_eq!(
            asset(None).1,
            format!("{RELEASES}/latest/download/native-windows-x86_64.json")
        );
        let v = Version::new(2, 3, 4);
        assert!(eligible(&v, false));
        assert_eq!(
            asset(Some(&v)).1,
            format!("{RELEASES}/download/native-v2.3.4/DraftGapPlus-2.3.4-windows-x86_64.msi")
        );
        for v in ["2.3.4-dev.2", "2.3.4-rc.1", "2.3.4+build", "256.0.0"] {
            assert!(!eligible(&Version::parse(v).unwrap(), false));
        }
    }

    fn fixture(root: &Path) -> Feed {
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
        let key = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let v = Version::parse("255.255.654-dev.98").unwrap();
        let bytes = b"signed test MSI";
        let hash = STANDARD.encode(digest::digest(&digest::SHA256, bytes));
        let payload = format!("draftgap-update-v1\nnative-windows-x86_64\n{v}\n{hash}");
        let json = json!({"channel": "native-windows-x86_64", "version": v, "sha256": hash,
            "signature": STANDARD.encode(key.sign(payload.as_bytes()).as_ref())});
        fs::write(root.join(MANIFEST), json.to_string()).unwrap();
        fs::write(root.join(asset(Some(&v)).0), bytes).unwrap();
        Feed {
            local: Some(root.into()),
            key: key.public_key().as_ref().try_into().unwrap(),
        }
    }

    #[test]
    fn wrong_pin_and_mismatched_artifact_never_reach_handoff() {
        let root = tempfile::tempdir().unwrap();
        let mut feed = fixture(root.path());
        feed.key = [0; 32];
        assert!(matches!(feed.check(), Err(INVALID)));
        let offer = fixture(root.path()).check().unwrap().unwrap();
        fs::write(
            root.path().join(asset(Some(&offer.version)).0),
            b"another build",
        )
        .unwrap();
        assert!(matches!(offer.stage(root.path()), Err(INVALID)));
    }

    #[test]
    fn rechecks_staged_bytes_and_cleans_up_failed_handoff() {
        let root = tempfile::tempdir().unwrap();
        for corrupt in [true, false] {
            let staged = fixture(root.path())
                .check()
                .unwrap()
                .unwrap()
                .stage(root.path())
                .unwrap();
            let dir = staged.dir.path().to_owned();
            if corrupt {
                fs::write(dir.join("update.msi"), b"corrupt").unwrap();
            }
            let result = staged.handoff(|path, _| {
                assert!(!corrupt);
                assert!(fs::write(path, b"replacement").is_err());
                Err("spawn failed")
            });
            assert_eq!(result, Err(if corrupt { INVALID } else { "spawn failed" }));
            assert!(!dir.exists());
        }
    }
}
