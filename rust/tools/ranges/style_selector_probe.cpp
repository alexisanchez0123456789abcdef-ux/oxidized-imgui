// style_selector_probe: ShowStyleSelector opened, read and picked, frame by frame, so the Rust port can
// be compared with the reference: the combo's first frame, the open popup, the hovered row, the pick,
// and the colours the pick left behind.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void dump_style(const char* tag)
{
    const ImGuiStyle& style = ImGui::GetStyle();
    printf("%s", tag);
    // The colours the three sets differ on most: the window, the frame, the text, the grab and the button.
    const ImGuiCol picked[] = { ImGuiCol_WindowBg, ImGuiCol_FrameBg, ImGuiCol_Text, ImGuiCol_SliderGrab, ImGuiCol_Button };
    // The packed value is what the renderer draws and what a port stores, so it is what is compared.
    for (int i = 0; i < IM_COUNTOF(picked); i++)
        printf(" %08X", ImGui::ColorConvertFloat4ToU32(style.Colors[picked[i]]));
    printf("\n");
}

static void frame(float mx, float my, bool down, float* picked_out)
{
    ImGuiIO& io = ImGui::GetIO();
    io.DeltaTime = 0.1f;
    io.MousePos = ImVec2(mx, my);
    io.MouseDown[0] = down;
    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
    ImGui::SetNextWindowSize(ImVec2(260.0f, 160.0f));
    // No title bar, so the content starts where the crate's window with a background starts.
    ImGui::Begin("W", NULL, ImGuiWindowFlags_NoTitleBar);
    const bool picked = ImGui::ShowStyleSelector("Colors");
    if (picked_out) *picked_out = picked ? 1.0f : 0.0f;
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
    dump_style("start");

    // The combo sits at (24,24) to (24+item_width, 43); its rows open under it.
    // The combo lands at (24,43) to (239,62) and its rows open just under it.
    const float steps[11][3] = {
        { 0.0f, 0.0f, 0.0f },
        { 60.0f, 33.0f, 0.0f },  // over the combo
        { 60.0f, 33.0f, 1.0f },  // press it
        { 60.0f, 33.0f, 0.0f },  // release: the popup opens
        { 60.0f, 51.0f, 0.0f },  // over the first row
        { 60.0f, 70.0f, 0.0f },  // over the second row, "Light"
        { 60.0f, 70.0f, 1.0f },  // press it
        { 60.0f, 70.0f, 0.0f },  // release: the style changes
        { 5.0f, 5.0f, 0.0f },    // outside
        { 60.0f, 33.0f, 0.0f },  // back over the combo
        { 5.0f, 5.0f, 0.0f },
    };
    for (int f = 0; f < 11; f++)
    {
        float picked = -1.0f;
        frame(steps[f][0], steps[f][1], steps[f][2] != 0.0f, &picked);
        printf("frame %d picked %.0f\n", f, picked);
        dump_style("  style");
    }
    ImGui::DestroyContext();
    return 0;
}
