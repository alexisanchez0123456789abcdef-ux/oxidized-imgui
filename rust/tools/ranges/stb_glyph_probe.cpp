// stb_glyph_probe: the bitmaps stb_truetype makes for a handful of glyphs, byte for byte, so the Rust
// port's rasterizer can be compared against the reference's own on the real font.
//
// The numbers are the reference's: `stbtt_MakeGlyphBitmapSubpixel` at `stbtt_ScaleForPixelHeight(13)`,
// baked into the box `stbtt_GetGlyphBitmapBoxSubpixel` reports.
#define STB_TRUETYPE_IMPLEMENTATION
#include "imstb_truetype.h"
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char** argv)
{
    const char* path = (argc > 1) ? argv[1] : "ProggyClean.ttf";
    FILE* f = fopen(path, "rb");
    if (!f) { fprintf(stderr, "no font: %s\n", path); return 1; }
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    unsigned char* data = (unsigned char*)malloc((size_t)size);
    if (fread(data, 1, (size_t)size, f) != (size_t)size) { fprintf(stderr, "read\n"); return 1; }
    fclose(f);

    stbtt_fontinfo info;
    if (!stbtt_InitFont(&info, data, 0)) { fprintf(stderr, "init\n"); return 1; }
    const float scale = stbtt_ScaleForPixelHeight(&info, 13.0f);

    const char glyphs[] = { '0', '1', '8', 'O', 'S', 'e', 'a', 'W', '.', '-', 'x', 'g' };
    const int count = (int)(sizeof(glyphs) / sizeof(glyphs[0]));
    for (int i = 0; i < count; i++)
    {
        const int glyph = stbtt_FindGlyphIndex(&info, (unsigned char)glyphs[i]);
        int ix0 = 0, iy0 = 0, ix1 = 0, iy1 = 0;
        stbtt_GetGlyphBitmapBoxSubpixel(&info, glyph, scale, scale, 0.0f, 0.0f, &ix0, &iy0, &ix1, &iy1);
        const int w = ix1 - ix0, h = iy1 - iy0;
        unsigned char* bitmap = (unsigned char*)calloc((size_t)w * h, 1);
        stbtt_MakeGlyphBitmapSubpixel(&info, bitmap, w, h, w, scale, scale, 0.0f, 0.0f, glyph);
        printf("glyph %c %d %d\n", glyphs[i], w, h);
        for (int y = 0; y < h; y++)
        {
            for (int x = 0; x < w; x++) printf("%02x", bitmap[y * w + x]);
            printf("\n");
        }
        free(bitmap);
    }
    free(data);
    return 0;
}
