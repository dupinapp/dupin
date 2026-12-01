//! Thumbnails of extension images, decoded and scaled down with ImageIO or resvg. Call it off the
//! panel's thread.

use std::io::Read;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use objc2_core_foundation::{CFBoolean, CFData, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_image_io::{
    CGImageSource, kCGImagePropertyPixelHeight, kCGImagePropertyPixelWidth,
    kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform,
    kCGImageSourceShouldCache, kCGImageSourceThumbnailMaxPixelSize,
};

use crate::clipboard::image::{dimension, encode};

/// The largest encoded image read, as large as a copied image clipboard history reads.
const MAX_SOURCE_BYTES: usize = 64 * 1024 * 1024;
/// The most pixels an image may have: ImageIO may decode a PNG whole before scaling it down, so
/// this bounds what one thumbnail holds in memory while it is made.
const MAX_SOURCE_PIXELS: u64 = 64 * 1024 * 1024;

/// The image in `data` as PNG, scaled down to fit `fit` pixels (width, height), keeping its aspect
/// ratio and its orientation, never scaled up. Raster images may be PNG, TIFF, HEIC, HEIF, JPEG,
/// GIF or WebP; SVG is rendered without external resources. `None` when it can't be decoded or is
/// larger than [`MAX_SOURCE_BYTES`], or when a raster image exceeds [`MAX_SOURCE_PIXELS`].
pub fn from_bytes(data: &[u8], fit: (u32, u32)) -> Option<Vec<u8>> {
    if data.is_empty() || data.len() > MAX_SOURCE_BYTES || fit.0 == 0 || fit.1 == 0 {
        return None;
    }
    if let Some(svg) = svg_text(data) {
        return svg_thumbnail(svg, fit);
    }
    let source = image_source(data)?;
    // SAFETY: The options dictionaries map ImageIO's keys to CF values of the documented types;
    // `source` has an image at index 0.
    unsafe {
        let properties = source.properties_at_index(0, None)?;
        let properties: &CFDictionary<CFString, CFType> = properties.cast_unchecked();
        let width = dimension(properties, kCGImagePropertyPixelWidth)?;
        let height = dimension(properties, kCGImagePropertyPixelHeight)?;
        if u64::from(width) * u64::from(height) > MAX_SOURCE_PIXELS {
            return None;
        }
        let scale = (f64::from(fit.0) / f64::from(width))
            .min(f64::from(fit.1) / f64::from(height))
            .min(1.0);
        let longest = (f64::from(width.max(height)) * scale).ceil().max(1.0) as i64;
        let longest = CFNumber::new_i64(longest);
        let options = CFDictionary::<CFString, CFType>::from_slices(
            &[
                kCGImageSourceCreateThumbnailFromImageAlways,
                kCGImageSourceCreateThumbnailWithTransform,
                kCGImageSourceThumbnailMaxPixelSize,
                kCGImageSourceShouldCache,
            ],
            &[
                CFBoolean::new(true).as_ref(),
                CFBoolean::new(true).as_ref(),
                longest.as_ref(),
                CFBoolean::new(false).as_ref(),
            ],
        );
        let image = source.thumbnail_at_index(0, Some(options.as_opaque()))?;
        encode(&image, "public.png")
    }
}

/// Whether the bytes look like an XML SVG document. SVGZ is intentionally not accepted, so a
/// small compressed document cannot expand beyond the source byte limit while parsing.
fn svg_text(data: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(data).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).trim_start();
    let opening = text.strip_prefix("<?xml").map_or(text, |xml| {
        xml.find("?>").map_or("", |end| &xml[end + 2..]).trim_start()
    });
    (opening.starts_with('<') || text.starts_with("<?xml")).then_some(text)
}

/// Rasterizes a vector image directly at its display size, so its declared dimensions never
/// cause an unbounded pixel allocation. SVG references cannot read files or load embedded data.
fn svg_thumbnail(data: &str, fit: (u32, u32)) -> Option<Vec<u8>> {
    if data.contains("<!DOCTYPE") {
        return None;
    }
    static FONTS: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let mut database = resvg::usvg::fontdb::Database::new();
        database.load_system_fonts();
        Arc::new(database)
    });
    let options = resvg::usvg::Options {
        fontdb: Arc::clone(fonts),
        image_href_resolver: resvg::usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(data, &options).ok()?;
    let size = tree.size();
    let scale = (fit.0 as f32 / size.width())
        .min(fit.1 as f32 / size.height())
        .min(1.0);
    let width = (size.width() * scale).round().max(1.0) as u32;
    let height = (size.height() * scale).round().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(width as f32 / size.width(), height as f32 / size.height()),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().ok()
}

/// An ImageIO source for an explicitly allowed extension image type. Check the file signature
/// before asking ImageIO to inspect it, then confirm the type ImageIO found.
fn image_source(data: &[u8]) -> Option<CFRetained<CGImageSource>> {
    let allowed: &[&str] = if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        &["public.png"]
    } else if data.starts_with(b"\xff\xd8\xff") {
        &["public.jpeg"]
    } else if data.starts_with(b"II*\0") || data.starts_with(b"MM\0*") {
        &["public.tiff"]
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        &["com.compuserve.gif"]
    } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        &["org.webmproject.webp"]
    } else if data.get(4..8) == Some(b"ftyp")
        && data.get(8..12).is_some_and(|brand| {
            [
                b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"hevm", b"hevs", b"mif1", b"msf1",
            ]
            .iter()
            .any(|known| known.as_slice() == brand)
        })
    {
        &["public.heic", "public.heif"]
    } else {
        return None;
    };
    let no_cache = CFDictionary::<CFString, CFType>::from_slices(
        &[unsafe { kCGImageSourceShouldCache }],
        &[CFBoolean::new(false).as_ref()],
    );
    // SAFETY: The options dictionary maps ImageIO's cache key to a CFBoolean.
    let source = unsafe { CGImageSource::with_data(&CFData::from_bytes(data), Some(no_cache.as_opaque())) }?;
    // SAFETY: Reading the source type and image count does not decode image pixels.
    let found = unsafe { source.r#type() }?.to_string();
    (allowed.contains(&found.as_str()) && unsafe { source.count() } > 0).then_some(source)
}

/// As [`from_bytes`], for the image in the regular file at `path`, which is read only when it
/// is no larger than [`MAX_SOURCE_BYTES`].
pub fn from_file(path: &Path, fit: (u32, u32)) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX_SOURCE_BYTES as u64 {
        return None;
    }
    let mut data = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_SOURCE_BYTES as u64 + 1)
        .read_to_end(&mut data)
        .ok()?;
    from_bytes(&data, fit)
}

#[cfg(test)]
mod tests {
    use objc2_core_foundation::{CFData, CFRetained};
    use objc2_core_graphics::{
        CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
    };

    use super::*;

    fn encoded(width: usize, height: usize, kind: &str) -> Vec<u8> {
        let bytes: Vec<u8> = (0..width * height)
            .flat_map(|i| [(i % 251) as u8, (i % 13) as u8 * 19, 200, 255])
            .collect();
        let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(&bytes))).unwrap();
        // SAFETY: The buffer holds `height` rows of `width` RGBX pixels; no decode array.
        let image: CFRetained<CGImage> = unsafe {
            CGImage::new(
                width,
                height,
                8,
                32,
                width * 4,
                CGColorSpace::new_device_rgb().as_deref(),
                CGBitmapInfo(CGImageAlphaInfo::NoneSkipLast.0),
                Some(&provider),
                std::ptr::null(),
                false,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }
        .unwrap();
        encode(&image, kind).unwrap()
    }

    /// The width and height a PNG's header states.
    fn size(png: &[u8]) -> (u32, u32) {
        let header = png.strip_prefix(b"\x89PNG\r\n\x1a\n").expect("a PNG");
        let number = |at: usize| u32::from_be_bytes(header[at..at + 4].try_into().unwrap());
        (number(8), number(12))
    }

    #[test]
    fn images_shrink_to_fit_keeping_their_shape_and_never_grow() {
        let wide = encoded(400, 100, "public.png");
        assert_eq!(size(&from_bytes(&wide, (64, 64)).unwrap()), (64, 16));

        let tall = encoded(100, 400, "public.tiff");
        assert_eq!(size(&from_bytes(&tall, (600, 200)).unwrap()), (50, 200));

        let small = encoded(20, 10, "public.jpeg");
        assert_eq!(size(&from_bytes(&small, (64, 64)).unwrap()), (20, 10));
    }

    #[test]
    fn raster_image_type_is_checked_against_its_signature() {
        for kind in ["public.png", "public.tiff", "public.heic", "public.jpeg"] {
            assert!(from_bytes(&encoded(8, 8, kind), (4, 4)).is_some(), "{kind}");
        }
        let others = [
            "com.microsoft.bmp",
            "com.adobe.photoshop-image",
            "public.jpeg-2000",
        ];
        for kind in others {
            assert!(from_bytes(&encoded(8, 8, kind), (4, 4)).is_none(), "{kind}");
        }

        let folder = tempfile::tempdir().unwrap();
        let mislabelled = folder.path().join("a.png");
        std::fs::write(&mislabelled, encoded(8, 8, "com.compuserve.gif")).unwrap();
        assert!(from_file(&mislabelled, (4, 4)).is_some());
    }

    #[test]
    fn what_isnt_an_image_or_is_too_large_has_no_thumbnail() {
        assert!(from_bytes(b"not an image", (64, 64)).is_none());
        assert!(from_bytes(&[], (64, 64)).is_none());
        assert!(from_bytes(&encoded(4, 4, "public.png"), (0, 64)).is_none());

        let folder = tempfile::tempdir().unwrap();
        let png = folder.path().join("a.png");
        std::fs::write(&png, encoded(8, 8, "public.png")).unwrap();
        assert_eq!(from_file(&png, (4, 4)).map(|png| size(&png)), Some((4, 4)));
        assert!(from_file(folder.path(), (4, 4)).is_none(), "a folder");
        assert!(from_file(&folder.path().join("gone.png"), (4, 4)).is_none());
        let huge = folder.path().join("huge.png");
        std::fs::File::create(&huge)
            .unwrap()
            .set_len(MAX_SOURCE_BYTES as u64 + 1)
            .unwrap();
        assert!(from_file(&huge, (4, 4)).is_none());
    }
}
