// viewport_probe: the one viewport the reference has when platform viewports are off, field by field,
// so the Rust port can answer the same numbers.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void dump(const char* tag, ImGuiViewport* vp)
{
    printf(
        "%s id %08X pos %.2f %.2f size %.2f %.2f work_pos %.2f %.2f work_size %.2f %.2f flags %08X dpi %.2f\n",
        tag,
        (unsigned)vp->ID,
        vp->Pos.x, vp->Pos.y,
        vp->Size.x, vp->Size.y,
        vp->WorkPos.x, vp->WorkPos.y,
        vp->WorkSize.x, vp->WorkSize.y,
        (unsigned)vp->Flags,
        vp->DpiScale);
}

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(400.0f, 300.0f);
    io.DeltaTime = 1.0f / 60.0f;
    unsigned char* pixels = NULL;
    int width = 0, height = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &width, &height);

    for (int frame = 0; frame < 2; frame++)
    {
        if (frame == 1)
        {
            // A resize between frames: the viewport follows io.DisplaySize.
            io.DisplaySize = ImVec2(640.0f, 480.0f);
        }
        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
        ImGui::SetNextWindowSize(ImVec2(200.0f, 120.0f));
        ImGui::Begin("W");
        ImGui::Text("hello");
        printf("frame %d\n", frame);
        dump("main", ImGui::GetMainViewport());
        dump("window", ImGui::GetWindowViewport());
        dump("by_id", ImGui::FindViewportByID(ImGui::GetMainViewport()->ID));
        printf("  frame_begin %.2f %.2f frame_end %.2f %.2f\n",
               ImGui::GetMainViewport()->Pos.x, ImGui::GetMainViewport()->Pos.y,
               ImGui::GetMainViewport()->Pos.x + ImGui::GetMainViewport()->Size.x,
               ImGui::GetMainViewport()->Pos.y + ImGui::GetMainViewport()->Size.y);
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
