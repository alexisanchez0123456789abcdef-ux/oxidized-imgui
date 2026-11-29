// pack_probe: the rectangle packer the font atlas uses, on fixed lists of rectangles. Header only, so
// the output depends on the packer and nothing else.
#define STB_RECT_PACK_IMPLEMENTATION
#define STBRP_STATIC
#include "imstb_rectpack.h"
#include <stdio.h>

static void run(int width, int height, int count, const int* sizes)
{
    stbrp_context ctx;
    static stbrp_node nodes[4096];
    static stbrp_rect rects[64];
    stbrp_init_target(&ctx, width, height, nodes, 4096);
    for (int i = 0; i < count; i++)
    {
        rects[i].id = i;
        rects[i].w = sizes[i * 2];
        rects[i].h = sizes[i * 2 + 1];
        rects[i].was_packed = 0;
        rects[i].x = rects[i].y = 0;
    }
    stbrp_pack_rects(&ctx, rects, count);
    printf("target %d %d count %d\n", width, height, count);
    for (int i = 0; i < count; i++)
        printf("rect %d %d %d %d %d %d\n", i, rects[i].w, rects[i].h, rects[i].was_packed,
            rects[i].was_packed ? rects[i].x : -1, rects[i].was_packed ? rects[i].y : -1);
}

int main()
{
    const int sizes[] = {
        8, 9, 7, 9, 7, 8, 16, 15, 12, 13, 6, 7, 9, 9, 11, 10, 14, 3, 5, 5, 18, 20, 3, 3, 25, 24, 4, 22, 40, 12
    };
    run(64, 32, 15, sizes);
    run(64, 32, 12, sizes);
    run(256, 64, 12, sizes);
    run(128, 128, 12, sizes);
    run(32, 16, 6, sizes);
    return 0;
}