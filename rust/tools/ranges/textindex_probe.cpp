// textindex_probe: ImGuiTextIndex line offsets on a fixed append sequence, so the Rust port can be compared
// byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void dump(const char* label, const ImGuiTextIndex& index)
{
    printf("%s end %d offsets", label, index.EndOffset);
    for (int i = 0; i < index.Offsets.Size; i++)
        printf(" %d", index.Offsets[i]);
    printf("\n");
}

int main()
{
    ImGui::CreateContext();

    ImGuiTextIndex index;
    ImGuiTextBuffer buf;
    dump("empty", index);

    buf.append("one\ntwo\n");
    index.append(buf.c_str(), 0, buf.size());
    dump("first", index);

    int old_size = buf.size();
    buf.append("three");
    index.append(buf.c_str(), old_size, buf.size());
    dump("second", index);

    old_size = buf.size();
    buf.append("\nfour\n");
    index.append(buf.c_str(), old_size, buf.size());
    dump("third", index);

    old_size = buf.size();
    buf.append("five\n\nsix");
    index.append(buf.c_str(), old_size, buf.size());
    dump("fourth", index);

    old_size = buf.size();
    buf.append("\nseven\n");
    index.append(buf.c_str(), old_size, buf.size());
    dump("fifth", index);

    ImGui::DestroyContext();
    return 0;
}