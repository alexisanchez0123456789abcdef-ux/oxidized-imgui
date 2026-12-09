// angledpoint_probe: the table's numbers AT THE MOMENT the angled row draws, by doing exactly what
// TableAngledHeadersRowEx does up to its first draw call, then reading the state back.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(800.0f, 600.0f);
    unsigned char* px = NULL; int w = 0, h = 0;
    io.Fonts->GetTexDataAsRGBA32(&px, &w, &h);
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

        ImGuiTable* t = ImGui::GetCurrentTable();
        ImGuiStyle& st = ImGui::GetStyle();
        const float header_height = ImGui::GetFontSize() + st.CellPadding.x * 2.0f;
        const float angle = st.TableAngledHeadersAngle - IM_PI * 0.5f;
        const float cos_a = ImCos(angle), sin_a = ImSin(angle);
        const float mw = ImGui::TableGetHeaderAngledMaxLabelWidth() + 0.0f;
        const float row_height = ImTrunc(ImFabs(ImRotate(ImVec2(mw, -header_height), cos_a, sin_a).y));

        ImGui::TableNextRow(ImGuiTableRowFlags_Headers, row_height);
        ImGui::TableNextColumn();
        printf("f%d mw %.4f hh %.4f row_height %.4f | RowY1 %.4f RowY2 %.4f | col0 MinX %.4f MaxX %.4f | BgClip %.4f..%.4f\n",
            f, mw, header_height, row_height,
            t->RowPosY1, t->RowPosY2, t->Columns[0].MinX, t->Columns[0].MaxX,
            (float)t->BgClipRect.Min.x, (float)t->BgClipRect.Max.x);
        ImGui::EndTable();
        ImGui::End();
        // The real call, and then the vertices AS THEY ARE IN MEMORY, before Render() touches anything.
        if (f == 2)
        {
            ImGui::Begin("W2", NULL, ImGuiWindowFlags_NoTitleBar);
            ImGui::BeginTable("T2", 3, ImGuiTableFlags_BordersInnerV | ImGuiTableFlags_BordersOuter, ImVec2(0,0), 0.0f);
            ImGui::TableSetupColumn("Alpha", ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
            ImGui::TableSetupColumn("Beta",  ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
            ImGui::TableSetupColumn("C",     ImGuiTableColumnFlags_AngledHeader | ImGuiTableColumnFlags_WidthFixed, 90.0f);
            ImDrawList* dl = ImGui::GetWindowDrawList();
            const int before = dl->VtxBuffer.Size;
            ImGui::TableAngledHeadersRow();
            printf("  in memory, vertices added %d\n", dl->VtxBuffer.Size - before);
            for (int i = before; i < dl->VtxBuffer.Size && i < before + 8; i++)
            {
                const ImDrawVert& v = dl->VtxBuffer.Data[i];
                printf("  mem %d pos %.4f %.4f col %08x\n", i - before, v.pos.x, v.pos.y, v.col);
            }
            ImGui::EndTable();
            ImGui::End();
        }
        ImGui::Render();
        ImGui::NewFrame();
        ImGui::EndFrame();
        continue;
        ImGui::EndTable();
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
