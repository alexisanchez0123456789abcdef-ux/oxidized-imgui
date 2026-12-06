// stb_glyph_probe: the reference's own intermediates for one glyph, so the port's rasterizer can be
// compared step by step instead of by the finished bitmap alone.
#define STB_TRUETYPE_IMPLEMENTATION
#include "imstb_truetype.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char** argv)
{
    const char* path = (argc > 1) ? argv[1] : "ProggyClean.ttf";
    FILE* f = fopen(path, "rb");
    if (!f) { printf("no font\n"); return 1; }
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    unsigned char* data = (unsigned char*)malloc(size);
    if (fread(data, 1, size, f) != (size_t)size) { printf("read\n"); return 1; }
    fclose(f);

    stbtt_fontinfo info;
    if (!stbtt_InitFont(&info, data, 0)) { printf("init\n"); return 1; }
    float scale = stbtt_ScaleForPixelHeight(&info, 13.0f);
    printf("scale %.9f\n", scale);

    const int codepoints[3] = { '0', '1', '8' };
    for (int c = 0; c < 3; c++)
    {
        int glyph = stbtt_FindGlyphIndex(&info, codepoints[c]);
        int ix0 = 0, iy0 = 0, ix1 = 0, iy1 = 0;
        stbtt_GetGlyphBitmapBoxSubpixel(&info, glyph, scale, scale, 0.0f, 0.0f, &ix0, &iy0, &ix1, &iy1);
        printf("glyph %c %d box %d %d %d %d\n", codepoints[c], glyph, ix0, iy0, ix1, iy1);
        stbtt_vertex* vertices = NULL;
        int num = stbtt_GetGlyphShape(&info, glyph, &vertices);
        int winding_count = 0;
        int* winding_lengths = NULL;
        stbtt__point* windings = stbtt_FlattenCurves(vertices, num, 0.35f / (scale > scale ? scale : scale), &winding_lengths, &winding_count, info.userdata);
        printf("vertices %d windings %d\n", num, winding_count);
        // The edge list, built the way stbtt__rasterize builds it.
        int total = 0;
        for (int i = 0; i < winding_count; i++) total += winding_lengths[i];
        printf("points %d\n", total);
        int m = 0;
        const float y_scale_inv = -scale;   // invert = 1 for glyphs
        for (int i = 0; i < winding_count; i++)
        {
            stbtt__point* p = windings + m;
            m += winding_lengths[i];
            int j = winding_lengths[i] - 1;
            for (int k = 0; k < winding_lengths[i]; j = k++)
            {
                if (p[j].y == p[k].y) continue;
                int a = k, b = j;
                int inv = 0;
                if (p[j].y > p[k].y) { inv = 1; a = j; b = k; }
                // The rasterizer subtracts off_x/off_y from the coordinates; print them already
                // relative, which is what the port's shifted edges are.
                float x0 = p[a].x * scale - ix0, y0 = p[a].y * y_scale_inv - iy0;
                float x1 = p[b].x * scale - ix0, y1 = p[b].y * y_scale_inv - iy0;
                printf("edge %.4f %.4f %.4f %.4f inv %d\n", x0, y0, x1, y1, inv);
            }
        }
        // The bitmap stb_truetype itself makes for the same box.
        {
            const int w = ix1 - ix0, h = iy1 - iy0;
            unsigned char* bmp = (unsigned char*)calloc((size_t)w * h, 1);
            stbtt_MakeGlyphBitmapSubpixel(&info, bmp, w, h, w, scale, scale, 0.0f, 0.0f, glyph);
            printf("bitmap %d x %d\n", w, h);
            for (int y = 0; y < h; y++)
            {
                for (int x = 0; x < w; x++)
                {
                    unsigned char c = bmp[y * w + x];
                    putchar(c > 128 ? '#' : c > 32 ? '+' : '.');
                }
                putchar('\n');
            }
            free(bmp);
        }
        free(winding_lengths);
        free(windings);
        stbtt_FreeShape(&info, vertices);
    }
    free(data);
    return 0;
}
