// encoding_probe: the UTF-8 text helpers of the reference on fixed inputs, so the Rust port can be
// compared byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void dump_bytes(const char* label, const char* bytes, int size)
{
    ImWchar buf[64];
    int count = ImTextStrFromUtf8(buf, 64, bytes, bytes + size);
    printf("%s chars %d count %d", label, count, ImTextCountCharsFromUtf8(bytes, bytes + size));
    int bytes_count = ImTextCountUtf8BytesFromStr(buf, buf + count);
    printf(" encbytes %d back", bytes_count);
    for (int i = 0; i < count; i++)
        printf(" %d", (int)buf[i]);
    printf(" prev %d", (int)(ImTextFindPreviousUtf8Codepoint(bytes, bytes + size) - bytes));
    printf("\n");
}

int main()
{
    ImGui::CreateContext();
    dump_bytes("ascii", "Hello", 5);
    dump_bytes("accented", "\xC3\xB1" "a", 3);
    dump_bytes("invalid", "\xC3", 1);
    dump_bytes("mixed", "a\xE2\x82\xACz", 5);

    char out[16];
    static const ImWchar text[] = { 0x41, 0xF1, 0x20AC, 0 };
    int n = ImTextStrToUtf8(out, 16, text, text + 3);
    printf("to_utf8 %d", n);
    for (int i = 0; i < n; i++)
        printf(" %d", (unsigned char)out[i]);
    printf("\n");
    ImGui::DestroyContext();
    return 0;
}