// scrollbar_probe: the inputs the reference uses to decide a window's scrollbars, for the two cases the
// port gets wrong or right: an auto-resized box that grows, and an auto-resized box asked to be tiny.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned bits(float v) { unsigned o = 0; memcpy(&o, &v, 4); return o; }

static void dump(const char* tag)
{
    ImGuiWindow* w = ImGui::GetCurrentWindow();
    printf("%s size %08x %08x sizefull %08x %08x content %08x %08x inner %08x %08x autofit %d %d scroll %d %d\n",
        tag, bits(w->Size.x), bits(w->Size.y), bits(w->SizeFull.x), bits(w->SizeFull.y),
        bits(w->ContentSize.x), bits(w->ContentSize.y),
        bits(w->InnerRect.GetWidth()), bits(w->InnerRect.GetHeight()),
        (int)w->AutoFitFramesX, (int)w->AutoFitFramesY, (int)w->ScrollbarX, (int)w->ScrollbarY);
}

static void frame(const char* tag, bool tiny, bool dummy)
{
    ImGuiIO& io = ImGui::GetIO();
    io.DeltaTime = 0.1f;
    io.MousePos = ImVec2(0.0f, 0.0f);
    io.MouseDown[0] = false;
    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
    ImGuiWindowFlags flags = ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoMove |
        ImGuiWindowFlags_NoCollapse | ImGuiWindowFlags_NoResize | ImGuiWindowFlags_AlwaysAutoResize;
    if (tiny)
        ImGui::SetNextWindowSize(ImVec2(10.0f, 10.0f));
    ImGui::Begin("M", NULL, flags);
    if (dummy)
        ImGui::Dummy(ImVec2(1.0f, 1.0f));
    dump(tag);
    ImGui::End();
    ImGui::Render();
}

static void about_frame(const char* tag)
{
    ImGuiIO& io = ImGui::GetIO();
    io.DeltaTime = 0.1f;
    io.MousePos = ImVec2(0.0f, 0.0f);
    io.MouseDown[0] = false;
    ImGui::NewFrame();
    ImGui::SetNextWindowPos(ImVec2(60.0f, 60.0f));
    ImGui::ShowAboutWindow(NULL);
    ImGuiContext& g = *ImGui::GetCurrentContext();
    ImGuiWindow* w = g.Windows[g.Windows.Size - 1];
    printf("%s size %08x %08x sizefull %08x %08x content %08x %08x inner %08x %08x autofit %d %d scroll %d %d\n",
        tag, bits(w->Size.x), bits(w->Size.y), bits(w->SizeFull.x), bits(w->SizeFull.y),
        bits(w->ContentSize.x), bits(w->ContentSize.y),
        bits(w->InnerRect.GetWidth()), bits(w->InnerRect.GetHeight()),
        (int)w->AutoFitFramesX, (int)w->AutoFitFramesY, (int)w->ScrollbarX, (int)w->ScrollbarY);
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
    printf("== about\n");
    about_frame("about f0");
    about_frame("about f1");
    about_frame("about f2");
    printf("== tiny dummy\n");
    frame("tiny f0", true, true);
    frame("tiny f1", true, true);
    frame("tiny f2", true, true);
    ImGui::DestroyContext();
    return 0;
}
