// glyph_bitmap_probe: the pixels the reference's atlas holds for a few glyphs, so the port's
// rasterizer can be compared with the reference's on the same font file.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.BackendFlags |= ImGuiBackendFlags_RendererHasTextures;
    io.Fonts->GetTexDataAsRGBA32(NULL, NULL, NULL);
    ImFont* font = io.Fonts->Fonts[0];
    ImFontBaked* baked = font->GetFontBaked(13.0f);
    const char chars[5] = { '0', '1', '8', 'O', 'S' };
    for (int i = 0; i < 5; i++)
    {
        const ImFontGlyph* g = baked->FindGlyph((ImWchar)chars[i]);
        if (g == NULL) { printf("%c missing\n", chars[i]); continue; }
        ImTextureData* tex = io.Fonts->TexData;
        const int w = tex->Width, h = tex->Height;
        const int x0 = (int)(g->U0 * w + 0.5f), x1 = (int)(g->U1 * w + 0.5f);
        const int y0 = (int)(g->V0 * h + 0.5f), y1 = (int)(g->V1 * h + 0.5f);
        printf("%c u0 %.5f u1 %.5f v0 %.5f v1 %.5f x0 %d x1 %d y0 %d y1 %d\n", chars[i], g->U0, g->U1, g->V0, g->V1, x0, x1, y0, y1);
        const unsigned char* pixels = (const unsigned char*)tex->GetPixels();
        for (int y = y0; y < y1; y++)
        {
            for (int x = x0; x < x1; x++)
            {
                const unsigned char a = pixels[(y * w + x) * tex->BytesPerPixel + 3];
                putchar(a > 128 ? '#' : a > 32 ? '+' : '.');
            }
            putchar('\n');
        }
    }
    ImGui::DestroyContext();
    return 0;
}
