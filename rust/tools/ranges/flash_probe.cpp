// flash_probe: DebugFlashStyleColor's animation, frame by frame. The colour cycles through the hue wheel
// for half a second and the borrowed slot goes back when the timer runs out.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned bits(float value)
{
    unsigned out = 0;
    memcpy(&out, &value, sizeof(out));
    return out;
}

static void frame(int index)
{
    ImGuiIO& io = ImGui::GetIO();
    io.DeltaTime = 0.1f;
    io.MousePos = ImVec2(0.0f, 0.0f);
    io.MouseDown[0] = false;
    if (index == 0)
        ImGui::DebugFlashStyleColor(ImGuiCol_TitleBg);
    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
    ImGui::SetNextWindowSize(ImVec2(200.0f, 100.0f));
    ImGui::Begin("W");
    ImGui::Text("A");
    ImGui::End();
    ImGuiContext& g = *ImGui::GetCurrentContext();
    const ImVec4& c = ImGui::GetStyle().Colors[ImGuiCol_TitleBg];
    // The packed value is what the renderer draws and what a port with packed style colours can
    // reproduce; the raw floats are not compared because the crate stores colours packed.
    printf("frame %d time %08x packed %08X\n", index,
        bits(g.DebugFlashStyleColorTime), ImGui::ColorConvertFloat4ToU32(c));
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
    for (int f = 0; f < 8; f++)
        frame(f);
    ImGui::DestroyContext();
    return 0;
}
