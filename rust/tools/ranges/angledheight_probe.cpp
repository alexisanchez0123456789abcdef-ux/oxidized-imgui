// angledheight_probe: the angled header row's own numbers, straight out of the reference.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>
#include <string.h>

static unsigned bits(float v) { unsigned o = 0; memcpy(&o, &v, 4); return o; }

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(800.0f, 600.0f);
    unsigned char* pixels = NULL; int w = 0, h = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &w, &h);
    for (int f = 0; f < 3; f++)
    {
        io.DeltaTime = 0.1f; io.MousePos = ImVec2(0,0); io.MouseDown[0] = false;
        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
        ImGui::SetNextWindowSize(ImVec2(320.0f, 160.0f));
        ImGui::Begin("W", NULL, ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoResize |
            ImGuiWindowFlags_NoMove | ImGuiWindowFlags_NoScrollbar | ImGuiWindowFlags_NoCollapse);
        ImGui::BeginTable("T", 3, ImGuiTableFlags_BordersInnerV | ImGuiTableFlags_BordersOuter, ImVec2(0,0), 0.0f);
        ImGui::TableSetupColumn("Alpha", ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
        ImGui::TableSetupColumn("Beta",  ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
        ImGui::TableSetupColumn("C",     ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
        floorf(0.0f);
        ImGui::TableAngledHeadersRow();
        ImGuiTable* t = ImGui::GetCurrentTable();
        printf("f%d angle %08x maxlabel %08x height %08x rowY1 %08x rowY2 %08x workMin %08x bgclip %08x cellpadY %08x\n",
            f, bits(ImGui::GetStyle().TableAngledHeadersAngle), bits(ImGui::TableGetHeaderAngledMaxLabelWidth()),
            bits(t->AngledHeadersHeight), bits(t->RowPosY1), bits(t->RowPosY2),
            bits(t->WorkRect.Min.y), bits(t->BgClipRect.Min.y), bits(ImGui::GetStyle().CellPadding.y));
        {
            ImFontBaked* baked = ImGui::GetFontBaked();
            printf("  ascent baked %.4f scale %.4f ascent_scaled %.4f | fontSize %.4f\n",
                baked->Ascent, ImGui::GetFontSize() / baked->Size, baked->Ascent * (ImGui::GetFontSize() / baked->Size),
                ImGui::GetFontSize());
        }
        {
            const ImVec2 a = ImGui::CalcTextSize("Alpha");
            const ImVec2 b = ImGui::CalcTextSize("Beta");
            const ImVec2 c = ImGui::CalcTextSize("C");
            printf("  textsize Alpha %.4f %.4f | Beta %.4f %.4f | C %.4f %.4f | FontSize %.4f\n",
                a.x, a.y, b.x, b.y, c.x, c.y, ImGui::GetFontSize());
        }
        printf("  align %.4f %.4f | col0 MinX %.4f MaxX %.4f WorkMinX %.4f WorkMaxX %.4f | col1 MinX %.4f MaxX %.4f\n",
            ImGui::GetStyle().TableAngledHeadersTextAlign.x, ImGui::GetStyle().TableAngledHeadersTextAlign.y,
            t->Columns[0].MinX, t->Columns[0].MaxX, t->Columns[0].WorkMinX, t->Columns[0].WorkMaxX,
            t->Columns[1].MinX, t->Columns[1].MaxX);
        printf("  row_r MinY %.4f MaxY %.4f | WorkRect %.4f..%.4f | BgClip %.4f..%.4f\n",
            (float)t->BgClipRect.Min.y, (float)t->RowPosY2, (float)t->WorkRect.Min.x, (float)t->WorkRect.Max.x,
            (float)t->BgClipRect.Min.x, (float)t->BgClipRect.Max.x);
        ImGui::EndTable();
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
