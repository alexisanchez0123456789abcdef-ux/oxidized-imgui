// rect_probe: the ImRect helpers on fixed rectangles, so the Rust port can be compared byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void pr(const char* label, const ImRect& r)
{
    printf("%s %.0f %.0f %.0f %.0f\n", label, r.Min.x, r.Min.y, r.Max.x, r.Max.y);
}

int main()
{
    ImGui::CreateContext();
    const ImRect a(ImVec2(10, 10), ImVec2(100, 50));
    const ImRect b(ImVec2(50, 30), ImVec2(150, 90));
    const ImRect c(ImVec2(-20, 0), ImVec2(5, 5));

    printf("clip %d %d\n", a.Overlaps(b) ? 1 : 0, a.Overlaps(c) ? 1 : 0);
    printf("contains %d %d %d\n", a.Contains(ImVec2(10, 10)) ? 1 : 0, a.Contains(ImVec2(100, 50)) ? 1 : 0,
        a.Contains(ImVec2(101, 50)) ? 1 : 0);
    printf("overlaps2 %d %d\n", a.Overlaps(ImRect(ImVec2(99, 0), ImVec2(200, 10))) ? 1 : 0, a.Overlaps(ImRect(ImVec2(101, 0), ImVec2(200, 10))) ? 1 : 0);

    ImRect clipped = a; clipped.ClipWith(b); pr("clipped", clipped);
    ImRect full = a; full.ClipWithFull(c); pr("full", full);
    ImRect expanded = a; expanded.Expand(ImVec2(5, 7)); pr("expanded", expanded);
    ImRect translated = a; translated.Translate(ImVec2(-3, 4)); pr("translated", translated);
    ImRect added = a; added.Add(b); pr("added", added);

    ImRect inverted(ImVec2(100, 50), ImVec2(10, 10));
    printf("inverted %d %d\n", inverted.IsInverted() ? 1 : 0, inverted.Contains(ImVec2(40, 20)) ? 1 : 0);
    ImGui::DestroyContext();
    return 0;
}