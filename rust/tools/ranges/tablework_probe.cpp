// tablework_probe: the table's own rectangles, so the crate's can be compared with them.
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
    for (int f = 0; f < 3; f++)
    {
        io.DeltaTime = 0.1f;
        io.MousePos = ImVec2(0.0f, 0.0f);
        io.MouseDown[0] = false;
        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
        ImGui::SetNextWindowSize(ImVec2(320.0f, 160.0f));
        ImGui::Begin("W", NULL, ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoResize |
            ImGuiWindowFlags_NoMove | ImGuiWindowFlags_NoCollapse);
        ImGui::BeginTable("T", 3, ImGuiTableFlags_BordersInnerV | ImGuiTableFlags_BordersOuter,
            ImVec2(0.0f, 0.0f), 0.0f);
        ImGui::TableSetupColumn("Alpha", ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
        ImGui::TableSetupColumn("Beta", ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
        ImGui::TableSetupColumn("C", ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
        ImGuiTable* t = ImGui::GetCurrentTable();
        printf("f%d outer %08x %08x %08x %08x inner %08x %08x work %08x %08x clip %08x %08x rowY1 %08x border %08x\n", f,
            bits(t->OuterRect.Min.x), bits(t->OuterRect.Min.y), bits(t->OuterRect.Max.x), bits(t->OuterRect.Max.y),
            bits(t->InnerRect.Min.y), bits(t->InnerRect.Max.y),
            bits(t->WorkRect.Min.y), bits(t->WorkRect.Max.y),
            bits(t->BgClipRect.Min.y), bits(t->BgClipRect.Max.y),
            bits(t->RowPosY1), bits(t->BorderSize));
        printf("  angledMax %08x alpha %08x fontsize %08x cellpad %08x %08x\n",
            bits(ImGui::TableGetHeaderAngledMaxLabelWidth()),
            bits(ImGui::CalcTextSize("Alpha").x), bits(ImGui::GetFontSize()),
            bits(ImGui::GetStyle().CellPadding.x), bits(ImGui::GetStyle().CellPadding.y));
        ImGui::EndTable();
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
