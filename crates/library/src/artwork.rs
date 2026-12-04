//! On-disk artwork cache with resized variants and LRU eviction.
//!
//! Originals are stored as received; resized variants keep the aspect ratio
//! and are written as JPEG (PNG when the image has transparency). Every file
//! is tracked in the `artwork_cache` table so the total size can be bounded.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{DynamicImage, ImageFormat};

use crate::db::Library;
use crate::error::{Error, Result};

/// Size key of the original image.
const ORIGINAL: u32 = 0;
/// Default size bound: 512 MiB.
pub const DEFAULT_MAX_BYTES: u64 = 512 * 1024 * 1024;

/// A size-bounded artwork cache.
#[derive(Clone)]
pub struct ArtworkCache {
    library: Arc<Library>,
    dir: PathBuf,
    max_bytes: u64,
}

fn file_stem(cover_id: &str) -> String {
    let mut out = String::with_capacity(cover_id.len());
    for b in cover_id.bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02x}"));
        }
    }
    out
}

impl ArtworkCache {
    /// The default cache directory (`ProjectDirs("nl", "bsgb", "segue")`).
    pub fn default_dir() -> Option<PathBuf> {
        directories::ProjectDirs::from("nl", "bsgb", "segue").map(|d| d.cache_dir().join("artwork"))
    }

    /// Opens a cache in `dir` (created if needed), indexed in `library`.
    pub fn new(library: Arc<Library>, dir: impl Into<PathBuf>, max_bytes: u64) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self {
            library,
            dir,
            max_bytes,
        })
    }

    /// Removes every cached file and index row, recreating the directory.
    pub fn clear(&self) -> Result<()> {
        match fs::remove_dir_all(&self.dir) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        fs::create_dir_all(&self.dir)?;
        self.library.artwork_clear()?;
        Ok(())
    }

    /// The cached file for `cover_id` at `size` (longest edge in pixels, `0`
    /// for the original), if present. Marks it as recently used.
    pub fn get(&self, cover_id: &str, size: u32) -> Option<PathBuf> {
        let entry = self.library.artwork_get(cover_id, size).ok()??;
        if !entry.path.is_file() {
            let _ = self.library.artwork_remove(cover_id, size);
            return None;
        }
        let _ = self.library.artwork_touch(cover_id, size);
        Some(entry.path)
    }

    /// Stores the original bytes for `cover_id` (replacing any earlier
    /// original and dropping its resized variants).
    pub fn put_original(&self, cover_id: &str, bytes: &[u8]) -> Result<PathBuf> {
        // Reject data that is not an image so a bad response never poisons the cache.
        image::guess_format(bytes)?;
        self.drop_variants(cover_id)?;
        let path = self.dir.join(format!("{}.orig", file_stem(cover_id)));
        self.write_file(&path, bytes)?;
        self.library
            .artwork_put(cover_id, ORIGINAL, &path, bytes.len() as u64)?;
        self.evict(Some((cover_id, ORIGINAL)))?;
        Ok(path)
    }

    /// The variant of `cover_id` fitting in `size` x `size` pixels, creating
    /// it from the original when needed. Images are never enlarged.
    pub fn resized(&self, cover_id: &str, size: u32) -> Result<PathBuf> {
        if size == ORIGINAL {
            return self
                .get(cover_id, ORIGINAL)
                .ok_or_else(|| Error::NotFound(format!("artwork {cover_id}")));
        }
        if let Some(p) = self.get(cover_id, size) {
            return Ok(p);
        }
        let original = self
            .get(cover_id, ORIGINAL)
            .ok_or_else(|| Error::NotFound(format!("artwork {cover_id}")))?;
        let image = image::load_from_memory(&fs::read(original)?)?;
        let small = if image.width() <= size && image.height() <= size {
            image
        } else {
            image.resize(size, size, image::imageops::FilterType::Lanczos3)
        };
        let (bytes, ext) = encode(&small)?;
        let path = self
            .dir
            .join(format!("{}@{size}.{ext}", file_stem(cover_id)));
        self.write_file(&path, &bytes)?;
        self.library
            .artwork_put(cover_id, size, &path, bytes.len() as u64)?;
        self.evict(Some((cover_id, size)))?;
        Ok(path)
    }

    /// Total bytes tracked in the cache.
    pub fn total_bytes(&self) -> Result<u64> {
        self.library.artwork_total_bytes()
    }

    fn write_file(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    fn drop_variants(&self, cover_id: &str) -> Result<()> {
        // Variants are few per cover, so scan the LRU list rather than add a query.
        for e in self.library.artwork_lru(u32::MAX)? {
            if e.cover_id == cover_id {
                let _ = fs::remove_file(&e.path);
                self.library.artwork_remove(&e.cover_id, e.size)?;
            }
        }
        Ok(())
    }

    /// Deletes least recently used files until the cache fits its bound.
    /// `keep` (the entry just written) is never evicted.
    fn evict(&self, keep: Option<(&str, u32)>) -> Result<()> {
        let mut total = self.library.artwork_total_bytes()?;
        if total <= self.max_bytes {
            return Ok(());
        }
        for e in self.library.artwork_lru(u32::MAX)? {
            if total <= self.max_bytes {
                break;
            }
            if keep == Some((e.cover_id.as_str(), e.size)) {
                continue;
            }
            let _ = fs::remove_file(&e.path);
            self.library.artwork_remove(&e.cover_id, e.size)?;
            total = total.saturating_sub(e.bytes);
            tracing::debug!(cover = %e.cover_id, size = e.size, "evicted artwork");
        }
        Ok(())
    }
}

fn encode(img: &DynamicImage) -> Result<(Vec<u8>, &'static str)> {
    let mut out = Cursor::new(Vec::new());
    if img.color().has_alpha() {
        img.write_to(&mut out, ImageFormat::Png)?;
        Ok((out.into_inner(), "png"))
    } else {
        DynamicImage::ImageRgb8(img.to_rgb8()).write_to(&mut out, ImageFormat::Jpeg)?;
        Ok((out.into_inner(), "jpg"))
    }
}
