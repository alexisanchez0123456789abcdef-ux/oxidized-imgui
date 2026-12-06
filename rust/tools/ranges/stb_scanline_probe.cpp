// stb_scanline_probe: the reference's scanline rasterizer on a handful of synthetic shapes, so the
// Rust port's rasterizer can be compared byte for byte instead of by eye through a font.
//
// `stbtt__rasterize` takes flattened contours in "font units" and scales them; the shapes below are
// given in pixels and the scale is one, so the numbers in the dump are the pixels themselves.
#define STB_TRUETYPE_IMPLEMENTATION
#include "imstb_truetype.h"
#include <stdio.h>

// A shape: a list of contours, each a list of points.
typedef struct { float x, y; } P;
typedef struct { int count; P* pts; } Contour;

static void run(const char* name, int w, int h, Contour* contours, int contour_count)
{
    static stbtt__point points[4096];
    static int lengths[256];
    int n = 0;
    for (int c = 0; c < contour_count; c++)
    {
        lengths[c] = contours[c].count;
        for (int i = 0; i < contours[c].count; i++)
        {
            points[n].x = contours[c].pts[i].x;
            points[n].y = contours[c].pts[i].y;
            n++;
        }
    }
    unsigned char bitmap[64 * 64];
    for (int i = 0; i < w * h; i++) bitmap[i] = 0;
    stbtt__bitmap gbm = { w, h, w, bitmap };
    stbtt__rasterize(&gbm, points, lengths, contour_count, 1.0f, 1.0f, 0.0f, 0.0f, 0, 0, 0, NULL);
    printf("shape %s %d %d\n", name, w, h);
    for (int y = 0; y < h; y++)
    {
        for (int x = 0; x < w; x++) printf("%02x", bitmap[y * w + x]);
        printf("\n");
    }
}

int main()
{
    // A one pixel wide vertical bar: the fill of a vertical edge on both sides.
    P bar[] = { {1,0}, {1,8}, {2,8}, {2,0} };
    Contour bar_c[] = { { 4, bar } };
    run("bar", 4, 8, bar_c, 1);

    // A two pixel wide bar and a bar that starts away from the edge, to see where the fill lands.
    P bar2[] = { {1,0}, {1,8}, {3,8}, {3,0} };
    Contour bar2_c[] = { { 4, bar2 } };
    run("bar2", 6, 8, bar2_c, 1);
    P bar3[] = { {2,0}, {2,8}, {3,8}, {3,0} };
    Contour bar3_c[] = { { 4, bar3 } };
    run("bar3", 6, 8, bar3_c, 1);

    // A one pixel tall horizontal bar.
    P hbar[] = { {0,1}, {8,1}, {8,2}, {0,2} };
    Contour hbar_c[] = { { 4, hbar } };
    run("hbar", 8, 4, hbar_c, 1);

    // A diagonal edge crossing several pixels.
    P diag[] = { {0,0}, {4,0}, {4,4} };
    Contour diag_c[] = { { 3, diag } };
    run("diag", 6, 6, diag_c, 1);

    // A square with a hole: two contours, which is the winding the zero's dots rely on.
    P outer[] = { {0,0}, {8,0}, {8,8}, {0,8} };
    P inner[] = { {2,2}, {2,6}, {6,6}, {6,2} };
    Contour hole_c[] = { { 4, outer }, { 4, inner } };
    run("hole", 8, 8, hole_c, 2);

    // The same two contours in the other orientation, which must give the same picture.
    P outer2[] = { {0,0}, {0,8}, {8,8}, {8,0} };
    P inner2[] = { {2,2}, {6,2}, {6,6}, {2,6} };
    Contour hole2_c[] = { { 4, outer2 }, { 4, inner2 } };
    run("hole_flipped", 8, 8, hole2_c, 2);

    // A small triangle with a fractional edge.
    P tri[] = { {1,1}, {4,1}, {1,4} };
    Contour tri_c[] = { { 3, tri } };
    run("tri", 6, 6, tri_c, 1);
    return 0;
}
