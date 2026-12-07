// flagsrow_probe: the debug log window's flag row, reproduced on its own, to see how tall it comes out
// and where each box wraps.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned bits(float v) { unsigned o = 0; memcpy(&o, &v, 4); return o; }

// SameLineOrWrap, copied from imgui.cpp.
static void SameLineOrWrap(const ImVec2& size)
{
    ImGuiContext& g = *GImGui;
    ImGuiWindow* window = g.CurrentWindow;
    ImVec2 pos(window->DC.CursorPosPrevLine.x + g.Style.ItemSpacing.x, window->DC.CursorPosPrevLine.y);
    if (window->WorkRect.Contains(ImRect(pos, ImVec2(pos.x + size.x, pos.y + size.y))))
        ImGui::SameLine();
}

static void FrameFlagsRow(const char* tag)
{
    ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
    ImGui::SetNextWindowSize(ImVec2(266.0f, 156.0f));
    ImGui::Begin("W", NULL, ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoResize |
        ImGuiWindowFlags_NoMove | ImGuiWindowFlags_NoCollapse);
    ImGuiWindow* w = ImGui::GetCurrentWindow();
    const float start = w->DC.CursorPos.y;
    int all = 1 | (1 << 7);
    ImGui::CheckboxFlags("All", &all, 0x1FFF & ~(1 << 9));
    const char* names[] = { "Errors", "ActiveId", "Clipper", "Docking", "Focus", "IO", "Font",
        "Nav", "Popup", "Selection", "Table", "Viewport", "InputRouting" };
    for (int i = 0; i < 13; i++)
    {
        ImVec2 size(ImGui::GetFrameHeight() + ImGui::GetStyle().ItemInnerSpacing.x + ImGui::CalcTextSize(names[i]).x,
            ImGui::GetFrameHeight());
        SameLineOrWrap(size);
        // Where the cursor is before the call, and the rectangle of the item the call adds: the two
        // together say why it wrapped.
        const ImVec2 before = w->DC.CursorPos;
        const ImVec2 prev_line = w->DC.CursorPosPrevLine;
        int bit = 1 << (i == 11 ? 11 : i);
        ImGui::CheckboxFlags(names[i], &all, bit);
        const ImVec2 mn = ImGui::GetItemRectMin();
        const ImVec2 mx = ImGui::GetItemRectMax();
        printf("  box %d %s cursor %08x prevline %08x rect x %08x %08x y %08x\n", i, names[i],
            bits(before.x - w->Pos.x), bits(prev_line.x - w->Pos.x), bits(mn.x - w->Pos.x),
            bits(mx.x - w->Pos.x), bits(mn.y - w->Pos.y));
    }
    printf("%s row start %08x end %08x avail %08x\n", tag, bits(start - w->Pos.y),
        bits(w->DC.CursorPos.y - w->Pos.y), bits(ImGui::GetContentRegionAvail().y));
    ImGui::End();
}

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
        char tag[16];
        snprintf(tag, sizeof(tag), "f%d", f);
        FrameFlagsRow(tag);
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
