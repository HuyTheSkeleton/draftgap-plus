use draftgap_native::draft::Dataset;
use reqwest::blocking::Client;
use serde::Deserialize;
use std::{
    cell::LazyCell,
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

pub struct Data {
    pub current: Dataset,
    pub history: Dataset,
    pub cached: bool,
}

fn cache() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("DraftGapPlus")
        .join("native-v5")
}

fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent("DraftGapPlus/Native")
        .https_only(true)
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

fn download(client: &Client, url: &str) -> Result<Vec<u8>, String> {
    client
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.bytes())
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

fn save(path: &Path, bytes: &[u8]) {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    if fs::write(&tmp, bytes).is_ok() {
        let _ = fs::rename(tmp, path);
    }
}

pub fn thumbnail(bytes: &[u8], hovering: bool) -> Option<image::RgbImage> {
    let decoded = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok()?;
    let small = decoded.thumbnail(480, 300);
    Some(if hovering { small.grayscale() } else { small }.into_rgb8())
}

// Decode off the UI thread. Only the visible lineup needs to stay in memory.
pub fn splash_worker(
    send: impl Fn(String, bool, Option<image::RgbImage>) -> bool + Send + 'static,
) -> std::sync::mpsc::Sender<(String, bool)> {
    let (tx, rx) = std::sync::mpsc::channel::<(String, bool)>();
    std::thread::spawn(move || {
        let dir = cache().join("splash");
        let _ = fs::create_dir_all(&dir);
        let client = LazyCell::new(|| client().ok());
        for (id, hovering) in rx {
            let load = || {
                if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
                    return None;
                }
                let name = if id == "Fiddlesticks" {
                    "FiddleSticks"
                } else {
                    &id
                };
                let path = dir.join(format!("{name}_0.jpg"));
                if let Some(img) = fs::read(&path).ok().and_then(|b| thumbnail(&b, hovering)) {
                    return Some(img);
                }
                let url = format!(
                    "https://ddragon.leagueoflegends.com/cdn/img/champion/centered/{name}_0.jpg"
                );
                let bytes = client
                    .as_ref()?
                    .get(url)
                    .timeout(Duration::from_secs(7))
                    .send()
                    .ok()?
                    .error_for_status()
                    .ok()?
                    .bytes()
                    .ok()?;
                let img = thumbnail(&bytes, hovering)?;
                save(&path, &bytes);
                Some(img)
            };
            let image = load();
            if !send(id, hovering, image) {
                break;
            }
        }
    });
    tx
}

pub fn load() -> Result<Data, String> {
    let dir = cache();
    let _ = fs::create_dir_all(&dir);
    let client = LazyCell::new(client);
    let mut cached = false;
    let mut read = |name: &str| {
        let path = dir.join(format!("{name}.json"));
        let parse = |bytes: &[u8]| {
            let data = Dataset::parse(bytes)?;
            if data.champions.is_empty()
                || data.version.is_empty()
                || !data.version.chars().all(|c| c.is_ascii_digit() || c == '.')
            {
                return Err("Invalid dataset".to_string());
            }
            Ok(data)
        };
        let local = || fs::read(&path).ok().and_then(|b| parse(&b).ok());
        let fresh = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age.as_secs() < 3600);
        if fresh {
            if let Some(data) = local() {
                return Ok(data);
            }
        }
        let url = format!("https://bucket.draftgap.com/datasets/v5/{name}.json");
        client
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|client| download(client, &url))
            .and_then(|bytes| {
                let data = parse(&bytes)?;
                save(&path, &bytes);
                Ok(data)
            })
            .or_else(|err| {
                cached = true;
                local().ok_or(err)
            })
    };
    Ok(Data {
        current: read("current-patch")?,
        history: read("30-days")?,
        cached,
    })
}

// Riot packs the entire roster into a handful of sheets; avoid one HTTP request per champion.
#[derive(Deserialize)]
pub struct Sprite {
    pub sprite: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
#[derive(Deserialize)]
struct Entry {
    image: Sprite,
}
#[derive(Deserialize)]
struct Roster {
    data: HashMap<String, Entry>,
}
pub struct PortraitSheet {
    pub pixels: slint::SharedPixelBuffer<slint::Rgba8Pixel>,
    pub entries: Vec<(String, Sprite)>,
}
pub type Portraits = Vec<PortraitSheet>;

pub fn portraits(version: &str) -> Option<Portraits> {
    let dir = cache().join(format!("patch-{version}"));
    fs::create_dir_all(&dir).ok()?;
    let client = LazyCell::new(|| client().ok());
    let fetch = |name: &str, remote: &str| {
        let path = dir.join(name);
        if !path.exists() {
            let bytes = download(
                client.as_ref()?,
                &format!("https://ddragon.leagueoflegends.com/cdn/{version}/{remote}"),
            )
            .ok()?;
            save(&path, &bytes);
        }
        Some(path)
    };
    read_portraits(fetch)
}

pub fn read_portraits(fetch: impl Fn(&str, &str) -> Option<PathBuf>) -> Option<Portraits> {
    let roster: Roster = serde_json::from_slice(
        &fs::read(fetch("champion.json", "data/en_US/champion.json")?).ok()?,
    )
    .ok()?;
    let mut sheets: HashMap<String, Vec<_>> = HashMap::new();
    for (id, entry) in roster.data {
        let s = entry.image;
        if !s.sprite.ends_with(".png")
            || !s
                .sprite
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.')
        {
            continue;
        }
        sheets.entry(s.sprite.clone()).or_default().push((id, s));
    }
    // Decode each sheet once on the loader thread. Only Image creation needs Slint's UI thread.
    Some(
        sheets
            .into_iter()
            .filter_map(|(name, entries)| {
                let path = fetch(&name, &format!("img/sprite/{name}"))?;
                let rgba = image::open(path).ok()?.into_rgba8();
                let pixels = slint::SharedPixelBuffer::clone_from_slice(
                    rgba.as_raw(),
                    rgba.width(),
                    rgba.height(),
                );
                Some(PortraitSheet { pixels, entries })
            })
            .collect(),
    )
}
