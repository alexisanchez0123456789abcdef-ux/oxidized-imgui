// utf8_probe: how ImFontGlyphRangesBuilder::AddText decodes malformed UTF-8, printed as the ranges it
// ends up with, so the Rust decoder can be compared with the reference.
#include "imgui.h"
#include <stdio.h>

static void run(const char* label, const char* text, int size)
{
    ImFontGlyphRangesBuilder builder;
    builder.AddText(text, text + size);
    ImVector<ImWchar> out;
    builder.BuildRanges(&out);
    printf("%s", label);
    for (int i = 0; i < out.Size; i++)
        printf(" %d", (int)out[i]);
    printf("\n");
}

int main()
{
    ImGui::CreateContext();

    // A lone continuation byte.
    run("continuation", "\x80", 1);
    // A lead byte with no continuation.
    run("truncated2", "\xC3", 1);
    // A truncated three byte sequence.
    run("truncated3", "\xE2\x82", 2);
    // A four byte sequence, which the builder truncates to 16 bits.
    run("fourbyte", "\xF0\x9F\x98\x80", 4);
    // A valid two byte sequence followed by an invalid byte.
    run("mixed", "\xC3\xB1\xFF", 3);
    // Overlong encoding of 'A'.
    run("overlong", "\xC1\x81", 2);
    // Invalid continuation inside a sequence.
    run("badcont", "\xE2\x28\xA1", 3);

    ImGui::DestroyContext();
    return 0;
}