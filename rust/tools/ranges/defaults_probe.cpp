// defaults_probe: the values a fresh ImFontAtlas and a fresh ImFontConfig carry, printed so the Rust
// defaults can be compared with the reference byte for byte.
#include "imgui.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();
    ImFontAtlas* atlas = ImGui::GetIO().Fonts;
    ImFontConfig config;
    printf("atlas format %d padding %d min %d %d max %d %d texinvalid %d textures %d texid %d fontid %d\n",
        (int)atlas->TexDesiredFormat, atlas->TexGlyphPadding, atlas->TexMinWidth, atlas->TexMinHeight,
        atlas->TexMaxWidth, atlas->TexMaxHeight, atlas->TexRef._TexID == ImTextureID_Invalid ? 1 : 0,
        atlas->RendererHasTextures ? 1 : 0, atlas->TexNextUniqueID, atlas->FontNextUniqueID);
    printf("config owned %d os %d %d extra %g advance %u multiply %g density %g ellipsis %d\n",
        config.FontDataOwnedByAtlas ? 1 : 0, config.OversampleH, config.OversampleV,
        config.ExtraSizeScale, *(unsigned*)&config.GlyphMaxAdvanceX, config.RasterizerMultiply,
        config.RasterizerDensity, (int)config.EllipsisChar);
    ImGui::DestroyContext();
    return 0;
}