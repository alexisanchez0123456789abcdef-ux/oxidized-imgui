// checkboxwidth_probe: one checkbox's item rectangle, to compare the crate's formula
// (square + item_inner_spacing + text) with the reference's.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned bits(float v) { unsigned o = 0; memcpy(&o, &v, 4); return o; }

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(800.0f, 600.0f);
    unsigned char* pixels = NULL;
    int w = 0, h = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &w, &h);
    for (int f = 0; f < 2; f++)
    {
        io.DeltaTime = 0.1f;
        io.MousePos = ImVec2(0.0f, 0.0f);
        io.MouseDown[0] = false;
        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
        ImGui::SetNextWindowSize(ImVec2(266.0f, 156.0f));
        ImGui::Begin("W", NULL, ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoResize |
            ImGuiWindowFlags_NoMove | ImGuiWindowFlags_NoCollapse);
        ImGuiWindow* win = ImGui::GetCurrentWindow();
        bool v = false;
        ImGui::Checkbox("Errors", &v);
        const ImVec2 mn = ImGui::GetItemRectMin();
        const ImVec2 mx = ImGui::GetItemRectMax();
        printf("f%d rect %08x %08x %08x %08x size %08x %08x text %08x frame %08x inner %08x workmax %08x\n", f,
            bits(mn.x - win->Pos.x), bits(mn.y - win->Pos.y), bits(mx.x - win->Pos.x), bits(mx.y - win->Pos.y),
            bits(mx.x - mn.x), bits(mx.y - mn.y), bits(ImGui::CalcTextSize("Errors").x),
            bits(ImGui::GetFrameHeight()), bits(ImGui::GetStyle().ItemInnerSpacing.x),
            bits(win->WorkRect.Max.x - win->Pos.x));
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
