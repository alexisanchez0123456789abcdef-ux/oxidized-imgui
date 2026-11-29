// splitter_probe: ImDrawListSplitter exercised inside a frame on the window draw list, printing the command
// and index layout after the merge so the Rust port can be compared byte for byte.
//
// An ImDrawList cannot be built standalone against the shared data before a frame (the process aborts), so
// the splitter has to run on the list the window already owns.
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
    if (!ImGui::GetIO().Fonts->Build()) return 1;
    ImGui::GetIO().DeltaTime = 0.1f;
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(400.0f, 300.0f);

    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(0.0f, 0.0f));
    ImGui::SetNextWindowSize(ImVec2(200.0f, 150.0f));
    ImGui::Begin("w", NULL, ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoResize | ImGuiWindowFlags_NoMove);
    ImDrawList* list = ImGui::GetWindowDrawList();
    // Start from an empty list so both sides begin at the same point.
    list->CmdBuffer.resize(0);
    list->IdxBuffer.resize(0);
    list->VtxBuffer.resize(0);
    list->_CmdHeader.ClipRect = ImVec4(0.0f, 0.0f, 400.0f, 300.0f);
    list->AddDrawCmd();

    ImDrawListSplitter splitter;
    splitter.Split(list, 3);
    dump("split", list);

    list->AddRectFilled(ImVec2(10, 10), ImVec2(30, 30), IM_COL32_WHITE);
    splitter.SetCurrentChannel(list, 2);
    dump("channel2", list);
    list->AddRectFilled(ImVec2(40, 10), ImVec2(60, 30), IM_COL32_WHITE);
    splitter.SetCurrentChannel(list, 1);
    dump("channel1", list);
    list->AddRectFilled(ImVec2(70, 10), ImVec2(90, 30), IM_COL32_WHITE);
    splitter.SetCurrentChannel(list, 0);
    list->AddRectFilled(ImVec2(100, 10), ImVec2(120, 30), IM_COL32_WHITE);
    dump("channel0", list);

    splitter.Merge(list);
    dump("merged", list);

    ImGui::End();
    ImGui::EndFrame();
    ImGui::DestroyContext();
    return 0;
}
