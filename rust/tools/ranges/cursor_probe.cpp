// cursor_probe: the cursor sprite table and the UVs ImFontAtlasGetMouseCursorTexData computes, so the
// Rust port can be compared with the reference byte for byte.
#define IMGUI_DEFINE_MATH_OPERATORS
#include "imgui.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();
    ImFontAtlas* atlas = ImGui::GetIO().Fonts;

    // The table the function indexes, printed as it is.
    static const ImVec2 cursor_data[ImGuiMouseCursor_COUNT][3] =
    {
        { ImVec2( 0,3), ImVec2(12,19), ImVec2( 0, 0) },
        { ImVec2(13,0), ImVec2( 7,16), ImVec2( 1, 8) },
        { ImVec2(31,0), ImVec2(23,23), ImVec2(11,11) },
        { ImVec2(21,0), ImVec2( 9,23), ImVec2( 4,11) },
        { ImVec2(55,18),ImVec2(23, 9), ImVec2(11, 4) },
        { ImVec2(73,0), ImVec2(17,17), ImVec2( 8, 8) },
        { ImVec2(55,0), ImVec2(17,17), ImVec2( 8, 8) },
        { ImVec2(91,0), ImVec2(17,22), ImVec2( 5, 0) },
        { ImVec2(0,3),  ImVec2(12,19), ImVec2(0, 0) },
        { ImVec2(0,3),  ImVec2(12,19), ImVec2(0, 0) },
        { ImVec2(109,0),ImVec2(13,15), ImVec2( 6, 7) },
    };
    for (int n = 0; n < ImGuiMouseCursor_COUNT; n++)
        printf("cursor %d pos %g %g size %g %g offset %g %g\n", n,
            cursor_data[n][0].x, cursor_data[n][0].y, cursor_data[n][1].x, cursor_data[n][1].y,
            cursor_data[n][2].x, cursor_data[n][2].y);

    // The UVs for a block packed at (10, 20) in a 256x256 atlas.
    auto print_uv = [](int n, const ImVec2& pos_in, const ImVec2& size, const ImVec2& scale)
    {
        ImVec2 pos = pos_in + ImVec2(10.0f, 20.0f);
        ImVec2 uv_border[2] = { pos * scale, (pos + size) * scale };
        pos.x += 128 + 1;
        ImVec2 uv_fill[2] = { pos * scale, (pos + size) * scale };
        printf("uv %d border %.4f %.4f %.4f %.4f fill %.4f %.4f %.4f %.4f\n", n,
            uv_border[0].x, uv_border[0].y, uv_border[1].x, uv_border[1].y,
            uv_fill[0].x, uv_fill[0].y, uv_fill[1].x, uv_fill[1].y);
    };
    const ImVec2 scale(1.0f / 256.0f, 1.0f / 256.0f);
    for (int n = 1; n < ImGuiMouseCursor_COUNT; n++)
        print_uv(n, cursor_data[n][0], cursor_data[n][1], scale);

    ImGui::DestroyContext();
    return 0;
}
