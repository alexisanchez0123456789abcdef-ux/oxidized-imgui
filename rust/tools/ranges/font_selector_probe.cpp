// font_selector_probe: ShowFontSelector opened, read and picked, frame by frame. The crate has one font,
// so what matters is the name the combo shows, where the combo lands, and whether the pick set
// io.FontDefault to the font that was current.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned bits(float value)
{
    unsigned out = 0;
    memcpy(&out, &value, sizeof(out));
    return out;
}

static void frame(float mx, float my, bool down)
{
    ImGuiIO& io = ImGui::GetIO();
    io.DeltaTime = 0.1f;
    io.MousePos = ImVec2(mx, my);
    io.MouseDown[0] = down;
    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
    ImGui::SetNextWindowSize(ImVec2(260.0f, 160.0f));
    ImGui::Begin("W", NULL, ImGuiWindowFlags_NoTitleBar);
    ImGui::ShowFontSelector("Font");
    // What the combo shows, whether the pick landed, and where the layout cursor sits afterwards.
    // The item rectangle is not compared: after a combo the reference's last item is the arrow button
    // while the crate's is the whole frame, and the combo's own geometry is pinned by the `combo` golden.
    ImFont* font = ImGui::GetFont();
    const ImVec2 cursor = ImGui::GetCursorPos();
    printf("  preview \"%s\" default %d cursor %08x %08x\n", font->GetDebugName(),
        io.FontDefault == font ? 1 : 0, bits(cursor.x), bits(cursor.y));
    ImGui::End();
    ImGui::Render();
}

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(400.0f, 300.0f);
    unsigned char* pixels = NULL;
    int width = 0, height = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &width, &height);
    // The combo sits at (24,24) to (239,43) in a title-less window at (16,16).
    const float steps[11][3] = {
        { 0.0f, 0.0f, 0.0f },
        { 60.0f, 33.0f, 0.0f },
        { 60.0f, 33.0f, 1.0f },
        { 60.0f, 33.0f, 0.0f },
        { 60.0f, 51.0f, 0.0f },
        { 60.0f, 51.0f, 1.0f },
        { 60.0f, 51.0f, 0.0f },
        { 5.0f, 5.0f, 0.0f },
        { 60.0f, 33.0f, 0.0f },
        { 60.0f, 33.0f, 1.0f },
        { 60.0f, 33.0f, 0.0f },
    };
    for (int f = 0; f < 11; f++)
    {
        printf("frame %d\n", f);
        frame(steps[f][0], steps[f][1], steps[f][2] != 0.0f);
    }
    ImGui::DestroyContext();
    return 0;
}
