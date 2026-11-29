// big_probe: the large codepoint range builders, printed as the pair lists they produce, so the Rust
// tables can be generated from the reference instead of copied by hand.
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
    dump("japanese", atlas->GetGlyphRangesJapanese());
    dump("chinese_full", atlas->GetGlyphRangesChineseFull());
    dump("chinese_simplified_common", atlas->GetGlyphRangesChineseSimplifiedCommon());
    ImGui::DestroyContext();
    return 0;
}
