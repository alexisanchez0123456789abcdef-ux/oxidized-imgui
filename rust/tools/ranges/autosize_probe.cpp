// autosize_probe: an AlwaysAutoResize window and how the reference turns its content into a size, so the
// crate can be checked against the same numbers.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned bits(float v) { unsigned o = 0; memcpy(&o, &v, 4); return o; }

static void frame(float mx, float my)
{
    ImGuiIO& io = ImGui::GetIO();
    io.DeltaTime = 0.1f;
    io.MousePos = ImVec2(mx, my);
    io.MouseDown[0] = false;
    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
    ImGui::Begin("Auto", NULL, ImGuiWindowFlags_AlwaysAutoResize);
    ImGui::Text("A long line of text that is wide.");
    ImGui::Text("short");
    ImGuiWindow* window = ImGui::GetCurrentWindow();
    const ImVec2 content(window->DC.CursorMaxPos.x - window->Pos.x, window->DC.CursorMaxPos.y - window->Pos.y);
    printf("size %08x %08x content %08x %08x padding %.1f %.1f borders %d\n", bits(window->Size.x),
        bits(window->Size.y), bits(content.x), bits(content.y), window->WindowPadding.x,
        window->WindowPadding.y, (int)window->WindowBorderSize);
    ImGui::End();
    ImGui::Render();
}

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(800.0f, 600.0f);
    unsigned char* pixels = NULL;
    int w = 0, h = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &w, &h);
    printf("style window_padding %.1f %.1f\n", ImGui::GetStyle().WindowPadding.x, ImGui::GetStyle().WindowPadding.y);
    for (int i = 0; i < 3; i++) { printf("frame %d ", i); frame(0.0f, 0.0f); printf("\n"); }
    ImGui::DestroyContext();
    return 0;
}
