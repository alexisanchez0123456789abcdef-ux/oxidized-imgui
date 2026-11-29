// format_probe: the printf format parser of the reference on a fixed list of formats, so the Rust port can
// be compared byte for byte. Buffers are zero initialized so an unwritten one prints as empty.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void run(const char* fmt)
{
    const char* start = ImParseFormatFindStart(fmt);
    char deco[64] = {0}, printing[64] = {0}, scanning[64] = {0};
    const char* deco_out = ImParseFormatTrimDecorations(fmt, deco, 64);
    ImParseFormatSanitizeForPrinting(fmt, printing, 64);
    const char* scanning_out = ImParseFormatSanitizeForScanning(fmt, scanning, 64);
    const char* end = ImParseFormatFindEnd(start);
    printf("%s start %d end %d deco %s printing %s scanning %s precision %d\n", fmt,
        (int)(start - fmt), (int)(end - fmt), deco_out, printing, scanning_out,
        ImParseFormatPrecision(fmt, 3));
}

int main()
{
    ImGui::CreateContext();
    run("%.3f");
    run("hello %.2f world");
    run("%d");
    run("%%");
    run("100%% of %.0f");
    run("%+3.7f");
    run("%07I64d");
    run("%g");
    run("%.4e");
    run("no format");
    run("%.3f tail");
    ImGui::DestroyContext();
    return 0;
}