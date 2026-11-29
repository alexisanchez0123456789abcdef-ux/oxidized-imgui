// ranges_probe: ImFontGlyphRangesBuilder on fixed inputs. Prints the built ranges as codepoints so the
// Rust port can be compared with the reference byte for byte.
#include "imgui.h"
#include <stdio.h>

static void dump(const char* label, ImFontGlyphRangesBuilder& builder)
{
    ImVector<ImWchar> out;
    builder.BuildRanges(&out);
    printf("%s count %d\n", label, out.Size);
    for (int i = 0; i < out.Size; i++)
        printf("%d ", (int)out[i]);
    printf("\n");
}

int main()
{
    ImGui::CreateContext();

    ImFontGlyphRangesBuilder ascii;
    ascii.AddText("Hello, world!");
    dump("ascii", ascii);

    ImFontGlyphRangesBuilder accents;
    accents.AddText("nabcdeiou");
    dump("plain", accents);

    ImFontGlyphRangesBuilder latin;
    latin.AddText("\xC3\xB1\xC3\xA1\xC3\xA9\xC3\xAD\xC3\xB3\xC3\xBA");
    dump("latin", latin);

    ImFontGlyphRangesBuilder mixed;
    mixed.AddChar('A');
    mixed.AddChar(0x4E2D);
    mixed.AddChar(0x6587);
    mixed.AddChar(0x1F600);
    dump("mixed", mixed);

    static ImWchar custom[] = { 0x30, 0x39, 0x41, 0x5A, 0 };
    ImFontGlyphRangesBuilder ranges;
    ranges.AddRanges(custom);
    ranges.AddRanges(ImGui::GetIO().Fonts->GetGlyphRangesDefault());
    dump("ranges", ranges);

    ImGui::DestroyContext();
    return 0;
}
