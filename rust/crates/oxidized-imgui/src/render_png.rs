//! Writing a rendered image to a PNG, so it can be looked at.
//!
//! The renderer produces pixels and the goldens compare draw lists; neither lets a person see what the
//! port drew. A PNG does, and a PNG needs no dependency: the format's structure is a signature, three
//! chunks with a CRC each, and a zlib stream that may use *stored* (uncompressed) deflate blocks. Writing
//! it that way costs a few dozen lines and makes every file a byte-exact function of the image, which is
//! what a regression test needs -- a compressed PNG depends on the compressor's version.
//!
//! What this is not: a general PNG writer. No interlacing, no palettes, no compression beyond the stored
//! blocks above, and always eight bits per channel RGBA.

use crate::render_cpu::Image;

/// The eight bytes every PNG starts with.
const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// CRC-32 as the PNG specification defines it: reflected, polynomial `0xEDB88320`.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Adler-32, which is what a zlib stream ends with.
pub fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in bytes {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// One chunk: length, type, data and the CRC over type and data.
fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 12);
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut checked = Vec::with_capacity(data.len() + 4);
    checked.extend_from_slice(kind);
    checked.extend_from_slice(data);
    out.extend_from_slice(&checked);
    out.extend_from_slice(&crc32(&checked).to_be_bytes());
    out
}

/// A zlib stream of stored deflate blocks: the image bytes, uncompressed, with the checks appended.
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    // CMF 0x78, FLG 0x01: deflate, 32K window, no dictionary, fastest level.
    let mut out = vec![0x78, 0x01];
    let mut offset = 0usize;
    if raw.is_empty() {
        // An empty stream is one final empty stored block.
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xFF, 0xFF]);
    }
    while offset < raw.len() {
        let take = (raw.len() - offset).min(65535);
        let last = offset + take == raw.len();
        out.push(if last { 0x01 } else { 0x00 });
        out.extend_from_slice(&(take as u16).to_le_bytes());
        out.extend_from_slice(&(!(take as u16)).to_le_bytes());
        out.extend_from_slice(&raw[offset..offset + take]);
        offset += take;
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// Encode `image` as a PNG file's bytes.
pub fn encode_png(image: &Image) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&SIGNATURE);
    // IHDR: width, height, eight bits per channel, colour type six (RGBA), no filter or interlace.
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&(image.width() as u32).to_be_bytes());
    header.extend_from_slice(&(image.height() as u32).to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    out.extend_from_slice(&chunk(b"IHDR", &header));
    // The image data: each row prefixed with filter type zero, which is "none".
    let mut raw = Vec::with_capacity(image.height() * (image.width() * 4 + 1));
    for y in 0..image.height() {
        raw.push(0);
        let row = y * image.width() * 4;
        raw.extend_from_slice(&image.pixels()[row..row + image.width() * 4]);
    }
    out.extend_from_slice(&chunk(b"IDAT", &zlib_stored(&raw)));
    out.extend_from_slice(&chunk(b"IEND", &[]));
    out
}

/// Write `image` to `path` as a PNG.
pub fn write_png(path: &std::path::Path, image: &Image) -> std::io::Result<()> {
    std::fs::write(path, encode_png(image))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw_list::{DrawCmd, DrawList, DrawVert, Vec2};
    use crate::render_walk::render_list;

    fn pixel(x: f32, y: f32, col: u32) -> DrawVert {
        DrawVert {
            pos: Vec2 { x, y },
            uv: Vec2 { x: 0.5, y: 0.5 },
            col,
        }
    }

    /// The CRC and Adler checks are the ones the format specifies: the well known test vectors.
    #[test]
    fn the_checks_match_the_specification() {
        // CRC-32 of "123456789" is 0xCBF43926.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        // Adler-32 of "Wikipedia" is 0x11E60398.
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(crc32(b""), 0);
        assert_eq!(adler32(b""), 1);
    }

    /// A one pixel image encodes to the expected signature, an IHDR of one by one RGBA and an IEND, each
    /// chunk with a CRC that verifies.
    #[test]
    fn a_one_pixel_image_has_the_expected_chunks() {
        let mut image = Image::new(1, 1);
        let bytes = encode_png(&image);
        assert_eq!(&bytes[0..8], &SIGNATURE);
        // IHDR is the first chunk: length 13, then "IHDR".
        assert_eq!(&bytes[8..12], &13u32.to_be_bytes());
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(&bytes[16..20], &1u32.to_be_bytes(), "width");
        assert_eq!(&bytes[20..24], &1u32.to_be_bytes(), "height");
        assert_eq!(
            &bytes[24..29],
            &[8, 6, 0, 0, 0],
            "eight bits, RGBA, no filter"
        );
        // The CRC over "IHDR" plus the data verifies, which is what a reader checks first.
        let checked = &bytes[12..29];
        let stored = u32::from_be_bytes([bytes[29], bytes[30], bytes[31], bytes[32]]);
        assert_eq!(stored, crc32(checked), "the IHDR CRC");
        // And the file ends with IEND and its CRC.
        assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
        assert_eq!(
            &bytes[bytes.len() - 8..],
            &{
                let mut tail = chunk(b"IEND", &[]);
                tail.drain(..4);
                tail
            }[..]
        );

        // The image is black and transparent, and the encoder is a pure function of it.
        image.set(0, 0, [0, 0, 0, 0]);
        assert_eq!(encode_png(&image), bytes);
    }

    /// A bigger image keeps its bytes: the PNG of a two by two block is a function of exactly those
    /// pixels, so two different images cannot produce the same file.
    #[test]
    fn different_pixels_produce_different_files() {
        let mut a = Image::new(2, 2);
        a.set(0, 0, [1, 2, 3, 4]);
        let mut b = Image::new(2, 2);
        b.set(0, 0, [1, 2, 3, 5]);
        assert_ne!(encode_png(&a), encode_png(&b));
    }

    /// A draw list rendered and written out: the file exists and starts like a PNG. This is the path a
    /// person uses to look at what the port drew.
    #[test]
    fn a_rendered_list_writes_a_file() {
        let mut list = DrawList::default();
        list.vtx_buffer = vec![
            pixel(1.0, 1.0, 0xFF00_00FF),
            pixel(6.0, 1.0, 0xFF00_00FF),
            pixel(6.0, 6.0, 0xFF00_00FF),
            pixel(1.0, 6.0, 0xFF00_00FF),
        ];
        list.idx_buffer = vec![0, 1, 2, 0, 2, 3];
        list.cmd_buffer = vec![DrawCmd {
            clip_rect: [0.0, 0.0, 8.0, 8.0],
            elem_count: 6,
            ..Default::default()
        }];
        let mut image = Image::new(8, 8);
        render_list(&list, &mut image, None);
        // The build directory, not the machine's temporary one: a test that writes outside the tree
        // fails under a sandbox or a restricted account for a reason that has nothing to do with the
        // code under test, and the build directory is always writable when the test is running.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        let path = dir.join("oxidized_imgui_render_test.png");
        write_png(&path, &image).expect("write");
        let written = std::fs::read(&path).expect("read back");
        assert_eq!(&written[0..8], &SIGNATURE);
        assert!(written.len() > 40);
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod glyph_tests {
    use crate::draw_list::{DrawCmd, DrawList, DrawVert, Vec2};
    use crate::font_atlas::build_atlas;
    use crate::render_cpu::{Image, Texture};
    use crate::render_walk::render_list;

    /// A glyph from the real font atlas, drawn through the renderer.
    ///
    /// The pieces have each been tested where they live; this is the one path that puts them in the same
    /// breath: the atlas builds a glyph out of `ProggyClean.ttf`, its coverage becomes a texture, a draw list
    /// holds the quad that samples it at the atlas's own coordinates, and the walk renders it. If the texture
    /// coordinate, the interpolation or the atlas layout disagreed anywhere, the glyph would come out empty or
    /// shifted.
    #[test]
    fn a_glyph_from_the_atlas_is_drawn() {
        const PROGGY: &[u8] = include_bytes!("../../../../misc/fonts/ProggyClean.ttf");
        let atlas = build_atlas(PROGGY, &['H' as u32], 32.0, 128, 128, 1).expect("an atlas");
        let glyph = atlas.glyph('H' as u32).expect("the glyph");
        let texture_image = Image::from_atlas_coverage(&atlas.texture);
        let texture = Texture {
            image: &texture_image,
        };

        // A quad the size of the glyph's rectangle, placed clear of the atlas edge, sampling exactly the
        // atlas rectangle the glyph occupies.
        let (x0, y0) = (10.0f32, 10.0f32);
        let (w, h) = (glyph.rect.w as f32, glyph.rect.h as f32);
        let mut list = DrawList::default();
        let corner = |x: f32, y: f32, u: f32, v: f32| DrawVert {
            pos: Vec2 { x, y },
            uv: Vec2 { x: u, y: v },
            col: 0xFFFF_FFFF,
        };
        list.vtx_buffer = vec![
            corner(x0, y0, glyph.uv[0], glyph.uv[1]),
            corner(x0 + w, y0, glyph.uv[2], glyph.uv[1]),
            corner(x0 + w, y0 + h, glyph.uv[2], glyph.uv[3]),
            corner(x0, y0 + h, glyph.uv[0], glyph.uv[3]),
        ];
        list.idx_buffer = vec![0, 1, 2, 0, 2, 3];
        list.cmd_buffer = vec![DrawCmd {
            clip_rect: [0.0, 0.0, 200.0, 200.0],
            elem_count: 6,
            ..Default::default()
        }];

        let mut image = Image::new(200, 200);
        let stats = render_list(&list, &mut image, Some(&texture));
        assert_eq!(stats.triangles, 2);

        // The glyph left ink: some pixel in the quad is more opaque than the background, and the atlas
        // itself has coverage to give.
        let covered = atlas.texture.pixels().iter().filter(|&&p| p > 0).count();
        assert!(covered > 0, "the atlas glyph has coverage");
        let inside = (0..h as usize)
            .flat_map(|row| (0..w as usize).map(move |col| (row, col)))
            .any(|(row, col)| {
                image
                    .pixel(x0 as usize + col, y0 as usize + row)
                    .is_some_and(|pixel| pixel[3] > 0)
            });
        assert!(inside, "the glyph quad rendered at least one covered pixel");
        assert_eq!(
            image.pixel(199, 199),
            Some([0, 0, 0, 0]),
            "and nothing outside the quad"
        );
    }
}
