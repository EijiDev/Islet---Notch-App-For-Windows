// Shared WinRT helpers.

use base64::Engine;
use std::io::Cursor;
use windows::core::Interface;
use windows::Storage::Streams::{DataReader, IInputStream, IRandomAccessStreamReference};

const MAX_STREAM_BYTES: u64 = 8 * 1024 * 1024;

/// Reads an image stream reference (album art, app logo) and returns it as
/// a small PNG data: URL. Images are downscaled to `max_px` so a 1000×1000
/// album cover doesn't travel over IPC (and sit in webview memory) at full
/// size every time the track changes.
pub fn image_ref_to_data_url<T: Interface>(reference: &T, max_px: u32) -> Option<String> {
    // Accepts either the IRandomAccessStreamReference interface (media
    // thumbnails) or the RandomAccessStreamReference class (app logos).
    let reference: IRandomAccessStreamReference = reference.cast().ok()?;
    let stream = reference.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > MAX_STREAM_BYTES {
        return None;
    }
    let input: IInputStream = stream.cast().ok()?;
    let reader = DataReader::CreateDataReader(&input).ok()?;
    reader.LoadAsync(size as u32).ok()?.get().ok()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes).ok()?;

    let encoded = match image::load_from_memory(&bytes) {
        Ok(img) => {
            let thumb = img.thumbnail(max_px, max_px);
            let mut png = Vec::new();
            thumb
                .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
                .ok()?;
            png
        }
        // Formats we don't decode (e.g. BMP): pass through only if small.
        Err(_) if bytes.len() < 256 * 1024 => bytes,
        Err(_) => return None,
    };
    let mime = if encoded.starts_with(&[0x89, b'P', b'N', b'G']) { "image/png" } else { "image/jpeg" };
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(encoded)
    ))
}
