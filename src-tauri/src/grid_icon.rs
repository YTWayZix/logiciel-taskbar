//! Icône d'un groupe : composition en grille et écriture `.ico`. Pur (hors écriture fichier).

use std::io::Cursor;
use std::path::Path;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::imageops::{self, FilterType};
use image::{ExtendedColorType, ImageEncoder, RgbaImage};

pub const CANVAS: u32 = 256;
const PAD: u32 = 12;
const GAP: u32 = 8;
/// Tailles embarquées dans le `.ico` : Windows choisit selon l'échelle d'affichage.
pub const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

/// Une icône : 256 × 256, fond transparent.
/// 0 image → `None` ; 1 → pleine taille ; 2 à 4 et plus → grille 2 × 2 des quatre premières.
pub fn compose(icons: &[RgbaImage]) -> Option<RgbaImage> {
    match icons {
        [] => None,
        [only] => {
            let mut canvas = RgbaImage::new(CANVAS, CANVAS);
            let side = CANVAS - PAD * 2;
            let scaled = imageops::resize(only, side, side, FilterType::Lanczos3);
            imageops::overlay(&mut canvas, &scaled, PAD as i64, PAD as i64);
            Some(canvas)
        }
        many => {
            let mut canvas = RgbaImage::new(CANVAS, CANVAS);
            let cell = (CANVAS - PAD * 2 - GAP) / 2;
            for (i, icon) in many.iter().take(4).enumerate() {
                let scaled = imageops::resize(icon, cell, cell, FilterType::Lanczos3);
                let col = (i % 2) as u32;
                let row = (i / 2) as u32;
                let x = PAD + col * (cell + GAP);
                let y = PAD + row * (cell + GAP);
                imageops::overlay(&mut canvas, &scaled, x as i64, y as i64);
            }
            Some(canvas)
        }
    }
}

/// Encode une image carrée en `.ico` multi-tailles (frames PNG).
pub fn to_ico(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut frames = Vec::with_capacity(ICO_SIZES.len());
    for size in ICO_SIZES {
        let scaled = imageops::resize(image, size, size, FilterType::Lanczos3);
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(scaled.as_raw(), size, size, ExtendedColorType::Rgba8)
            .map_err(|e| e.to_string())?;
        frames.push(
            IcoFrame::with_encoded(png, size, size, ExtendedColorType::Rgba8)
                .map_err(|e| e.to_string())?,
        );
    }
    let mut out = Cursor::new(Vec::new());
    IcoEncoder::new(&mut out)
        .encode_images(&frames)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

pub fn to_png(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    Ok(png)
}

/// Lit une image (.png, .ico, .jpg…) depuis le disque.
pub fn load(path: &Path) -> Result<RgbaImage, String> {
    image::open(path)
        .map(|i| i.to_rgba8())
        .map_err(|e| format!("Image illisible ({}) : {e}", path.display()))
}

/// Pixels BGRA à alpha prémultiplié (sortie de `GetDIBits`) → RGBA droit.
/// Alpha entièrement nul : bitmap sans canal alpha, rendu opaque.
pub fn from_bgra_premultiplied(w: u32, h: u32, mut buf: Vec<u8>) -> Option<RgbaImage> {
    if buf.len() != (w * h * 4) as usize {
        return None;
    }
    let has_alpha = buf.chunks_exact(4).any(|p| p[3] != 0);
    for p in buf.chunks_exact_mut(4) {
        p.swap(0, 2);
        if !has_alpha {
            p[3] = 255;
        } else if p[3] != 0 && p[3] != 255 {
            let a = p[3] as u32;
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    RgbaImage::from_raw(w, h, buf)
}

/// Icône classique (`HICON`) : couleur en BGRA prémultiplié + masque lu en BGRA 32 bits.
/// Sans canal alpha, la transparence vient du masque : pixel blanc = transparent.
pub fn from_bgra_with_mask(
    w: u32,
    h: u32,
    color: Vec<u8>,
    mask: Option<Vec<u8>>,
) -> Option<RgbaImage> {
    let has_alpha = color.chunks_exact(4).any(|p| p[3] != 0);
    let mut img = from_bgra_premultiplied(w, h, color)?;
    if !has_alpha
        && let Some(mask) = mask
        && mask.len() == (w * h * 4) as usize
    {
        for (px, m) in img.pixels_mut().zip(mask.chunks_exact(4)) {
            if m[0] > 127 {
                px[3] = 0;
            }
        }
    }
    Some(img)
}

/// Niveaux de gris (luminance BT.709), transparence conservée.
pub fn grayscale(img: &RgbaImage) -> RgbaImage {
    let mut out = img.clone();
    for p in out.pixels_mut() {
        let y = (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32).round() as u8;
        p[0] = y;
        p[1] = y;
        p[2] = y;
    }
    out
}

/// Vrai si l'image n'a aucun pixel visible (certaines extractions rendent un carré vide).
pub fn is_blank(img: &RgbaImage) -> bool {
    img.pixels().all(|p| p[3] == 0)
}

pub fn decode_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    image::load_from_memory(bytes)
        .map(|i| i.to_rgba8())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn solid(color: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(64, 64, Rgba(color))
    }

    #[test]
    fn nothing_to_compose() {
        assert!(compose(&[]).is_none());
    }

    #[test]
    fn single_icon_fills_canvas_with_padding() {
        let img = compose(&[solid([255, 0, 0, 255])]).unwrap();
        assert_eq!(img.dimensions(), (CANVAS, CANVAS));
        assert_eq!(img.get_pixel(0, 0)[3], 0, "le bord reste transparent");
        assert_eq!(*img.get_pixel(128, 128), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn grid_places_four_icons_in_quadrants() {
        let colors = [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [9, 9, 9, 255],
            [7, 7, 7, 255],
        ];
        let icons: Vec<_> = colors.iter().map(|c| solid(*c)).collect();
        let img = compose(&icons).unwrap();
        assert_eq!(*img.get_pixel(60, 60), Rgba(colors[0]));
        assert_eq!(*img.get_pixel(196, 60), Rgba(colors[1]));
        assert_eq!(*img.get_pixel(60, 196), Rgba(colors[2]));
        assert_eq!(*img.get_pixel(196, 196), Rgba(colors[3]));
        assert_eq!(
            img.get_pixel(128, 128)[3],
            0,
            "l'intervalle central reste transparent"
        );
    }

    #[test]
    fn bgra_conversion() {
        // Bleu pur opaque, puis rouge à 50 % prémultiplié (128 → 255 une fois divisé).
        let img = from_bgra_premultiplied(2, 1, vec![255, 0, 0, 255, 0, 0, 128, 128]).unwrap();
        assert_eq!(*img.get_pixel(0, 0), Rgba([0, 0, 255, 255]));
        assert_eq!(*img.get_pixel(1, 0), Rgba([255, 0, 0, 128]));
        // Aucun alpha : opaque.
        let img = from_bgra_premultiplied(1, 1, vec![1, 2, 3, 0]).unwrap();
        assert_eq!(*img.get_pixel(0, 0), Rgba([3, 2, 1, 255]));
        assert!(from_bgra_premultiplied(2, 2, vec![0; 4]).is_none());
    }

    #[test]
    fn legacy_icon_uses_mask() {
        // Deux pixels sans alpha ; le masque rend le second transparent.
        let color = vec![10, 20, 30, 0, 40, 50, 60, 0];
        let mask = vec![0, 0, 0, 0, 255, 255, 255, 0];
        let img = from_bgra_with_mask(2, 1, color.clone(), Some(mask)).unwrap();
        assert_eq!(*img.get_pixel(0, 0), Rgba([30, 20, 10, 255]));
        assert_eq!(img.get_pixel(1, 0)[3], 0);
        // Avec alpha, le masque est ignoré.
        let img = from_bgra_with_mask(1, 1, vec![1, 2, 3, 255], Some(vec![255; 4])).unwrap();
        assert_eq!(img.get_pixel(0, 0)[3], 255);
        assert!(from_bgra_with_mask(2, 1, color, None).is_some());
        assert!(is_blank(&RgbaImage::new(2, 2)));
        let g = grayscale(&RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 7])));
        assert_eq!(*g.get_pixel(0, 0), Rgba([54, 54, 54, 7]));
        assert!(!is_blank(&img));
    }

    #[test]
    fn ico_round_trip() {
        let img = compose(&[solid([10, 20, 30, 255])]).unwrap();
        let ico = to_ico(&img).unwrap();
        assert_eq!(&ico[..4], &[0, 0, 1, 0], "en-tête ICO");
        assert_eq!(
            u16::from_le_bytes([ico[4], ico[5]]) as usize,
            ICO_SIZES.len()
        );
        let decoded = image::load_from_memory_with_format(&ico, image::ImageFormat::Ico).unwrap();
        assert_eq!(decoded.width(), 256);
    }
}
