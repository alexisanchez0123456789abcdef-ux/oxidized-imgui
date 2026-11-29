// splitter_probe: ImDrawListSplitter on a fixed channel sequence, printing the command and index layout after
// the merge so the Rust port can be compared byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void dump(const char* label, ImDrawList* list)
{
    printf("%s cmds %d idx %d vtx %d", label, list->CmdBuffer.Size, list->IdxBuffer.Size, list->VtxBuffer.Size);
    for (int i = 0; i < list->CmdBuffer.Size; i++)
    {
        const ImDrawCmd& cmd = list->CmdBuffer[i];
        printf(" [%.0f,%.0f,%.0f,%.0f e%d o%d]", cmd.ClipRect.x, cmd.ClipRect.y, cmd.ClipRect.z,
            cmd.ClipRect.w, (int)cmd.ElemCount, (int)cmd.IdxOffset);
    }
    printf("\n");
}

int main()
{
    ImGui::CreateContext();
    ImGuiContext& g = *GImGui;
    ImDrawList list(&g.DrawListSharedData);

    ImDrawListSplitter splitter;
    splitter.Split(&list, 3);
    dump("split", &list);

    list.AddRectFilled(ImVec2(0, 0), ImVec2(10, 10), IM_COL32_WHITE);
    splitter.SetCurrentChannel(&list, 2);
    dump("channel2", &list);
    list.AddRectFilled(ImVec2(20, 0), ImVec2(30, 10), IM_COL32_WHITE);
    splitter.SetCurrentChannel(&list, 1);
    dump("channel1", &list);
    list.AddRectFilled(ImVec2(40, 0), ImVec2(50, 10), IM_COL32_WHITE);
    splitter.SetCurrentChannel(&list, 0);
    list.AddRectFilled(ImVec2(60, 0), ImVec2(70, 10), IM_COL32_WHITE);
    dump("channel0", &list);

    splitter.Merge(&list);
    dump("merged", &list);
    ImGui::DestroyContext();
    return 0;
}