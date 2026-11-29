// tables_probe: the codepoint ranges `ImFontAtlas::GetGlyphRanges*` returns, printed as the pair lists
// they are, so the Rust tables can be compared with the reference byte for byte.
#include "imgui.h"
#include <stdio.h>

static void dump(const char* name, const ImWchar* ranges)
{
    printf("%s", name);
    for (int i = 0; ranges[i] != 0 || ranges[i + 1] != 0; i += 2)
        printf(" %d %d", (int)ranges[i], (int)ranges[i + 1]);
    printf("\n");
}

int main()
{
    ImGui::CreateContext();
    ImFontAtlas* atlas = ImGui::GetIO().Fonts;
    dump("default", atlas->GetGlyphRangesDefault());
    dump("cyrillic", atlas->GetGlyphRangesCyrillic());
    dump("thai", atlas->GetGlyphRangesThai());
    dump("vietnamese", atlas->GetGlyphRangesVietnamese());
    dump("korean", atlas->GetGlyphRangesKorean());
    dump("greek", atlas->GetGlyphRangesGreek());
    ImGui::DestroyContext();
    return 0;
}
