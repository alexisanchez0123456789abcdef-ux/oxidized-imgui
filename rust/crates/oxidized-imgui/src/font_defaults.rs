//! The values `ImFontAtlas` and `ImFontConfig` start with (`imgui_draw.cpp`). They are what the atlas
//! builder consumes before anything is loaded, so they are data the rest of the font path reads.

/// `ImTextureFormat_RGBA32`: the format a freshly built atlas asks for.
pub const TEX_FORMAT_RGBA32: i32 = 0;

/// The atlas defaults, as `ImFontAtlas::ImFontAtlas` sets them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FontAtlasDefaults {
    pub tex_desired_format: i32,
    pub tex_glyph_padding: i32,
    pub tex_min_width: i32,
    pub tex_min_height: i32,
    pub tex_max_width: i32,
    pub tex_max_height: i32,
    /// `ImTextureID_Invalid`: no texture is bound until the atlas builds one.
    pub tex_ref_id_is_invalid: bool,
    /// Off by default, because an application may build the atlas before the backend reports its flags.
    pub renderer_has_textures: bool,
    pub tex_next_unique_id: i32,
    pub font_next_unique_id: i32,
}

pub const FONT_ATLAS_DEFAULTS: FontAtlasDefaults = FontAtlasDefaults {
    tex_desired_format: TEX_FORMAT_RGBA32,
    tex_glyph_padding: 1,
    tex_min_width: 512,
    tex_min_height: 128,
    tex_max_width: 8192,
    tex_max_height: 8192,
    tex_ref_id_is_invalid: true,
    renderer_has_textures: false,
    tex_next_unique_id: 1,
    font_next_unique_id: 1,
};

/// The font source defaults, as `ImFontConfig::ImFontConfig` sets them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FontConfigDefaults {
    pub font_data_owned_by_atlas: bool,
    /// `0` means "auto": one or two horizontally depending on the size.
    pub oversample_h: i32,
    /// `0` means "auto": one.
    pub oversample_v: i32,
    pub extra_size_scale: f32,
    pub glyph_max_advance_x: f32,
    pub rasterizer_multiply: f32,
    pub rasterizer_density: f32,
    pub ellipsis_char: u32,
}

pub const FONT_CONFIG_DEFAULTS: FontConfigDefaults = FontConfigDefaults {
    font_data_owned_by_atlas: true,
    oversample_h: 0,
    oversample_v: 0,
    extra_size_scale: 1.0,
    glyph_max_advance_x: f32::MAX,
    rasterizer_multiply: 1.0,
    rasterizer_density: 1.0,
    ellipsis_char: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_reference() {
        let a = FONT_ATLAS_DEFAULTS;
        let c = FONT_CONFIG_DEFAULTS;
        let port = format!(
            "atlas format {} padding {} min {} {} max {} {} texinvalid {} textures {} \
texid {} fontid {}\nconfig owned {} os {} {} extra {} advance {} multiply {} density {} ellipsis {}\n",
            a.tex_desired_format,
            a.tex_glyph_padding,
            a.tex_min_width,
            a.tex_min_height,
            a.tex_max_width,
            a.tex_max_height,
            a.tex_ref_id_is_invalid as i32,
            a.renderer_has_textures as i32,
            a.tex_next_unique_id,
            a.font_next_unique_id,
            c.font_data_owned_by_atlas as i32,
            c.oversample_h,
            c.oversample_v,
            c.extra_size_scale,
            c.glyph_max_advance_x.to_bits(),
            c.rasterizer_multiply,
            c.rasterizer_density,
            c.ellipsis_char
        );
        let golden = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/font_defaults.txt"
        ))
        .expect("font defaults golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the font defaults must match the reference");
    }
}
/// `ImFontAtlasBuildGetOversampleFactors`: how many samples the glyph baker takes on each axis.
///
/// The reference disables horizontal oversampling above 36 pixels of raster size and honours an explicit
/// value when the source asks for one; vertically it always takes one sample unless the source asks for
/// more, because vertical oversampling is rarely worth the texels.
pub fn oversample_factors(
    baked_size: f32,
    baked_rasterizer_density: f32,
    source_oversample_h: i32,
    source_oversample_v: i32,
    source_pixel_snap_h: bool,
    source_rasterizer_density: f32,
) -> (i32, i32) {
    let raster_size = baked_size * baked_rasterizer_density * source_rasterizer_density;
    let h = if source_oversample_h != 0 {
        source_oversample_h
    } else if raster_size > 36.0 || source_pixel_snap_h {
        1
    } else {
        2
    };
    let v = if source_oversample_v != 0 {
        source_oversample_v
    } else {
        1
    };
    (h, v)
}

/// `ImTextureDataGetFormatBytesPerPixel`.
pub fn texture_format_bytes_per_pixel(format: i32) -> i32 {
    match format {
        // ImTextureFormat_Alpha8
        1 => 1,
        // ImTextureFormat_RGBA32 is what the atlas builds.
        _ => 4,
    }
}

#[cfg(test)]
mod oversample_tests {
    use super::*;

    #[test]
    fn oversample_follows_the_reference() {
        // A small size takes two horizontal samples and one vertical.
        assert_eq!(oversample_factors(13.0, 1.0, 0, 0, false, 1.0), (2, 1));
        // Above 36 pixels of raster size the horizontal oversampling is dropped.
        assert_eq!(oversample_factors(36.0, 1.0, 0, 0, false, 1.0), (2, 1));
        assert_eq!(oversample_factors(37.0, 1.0, 0, 0, false, 1.0), (1, 1));
        // PixelSnapH also forces one horizontal sample.
        assert_eq!(oversample_factors(13.0, 1.0, 0, 0, true, 1.0), (1, 1));
        // An explicit value always wins.
        assert_eq!(oversample_factors(13.0, 1.0, 3, 2, false, 1.0), (3, 2));
        // Both densities scale the raster size.
        assert_eq!(oversample_factors(20.0, 1.0, 0, 0, false, 2.0), (1, 1));
        assert_eq!(oversample_factors(20.0, 2.0, 0, 0, false, 1.0), (1, 1));
        assert_eq!(oversample_factors(10.0, 1.0, 0, 0, false, 1.0), (2, 1));
    }

    #[test]
    fn texture_formats_have_the_reference_sizes() {
        assert_eq!(texture_format_bytes_per_pixel(0), 4);
        assert_eq!(texture_format_bytes_per_pixel(1), 1);
    }
}
