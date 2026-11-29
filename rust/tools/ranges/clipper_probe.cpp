// clipper_probe: ImGuiListClipperRange and the sort and fuse the clipper runs on them, so the Rust port can
// be compared byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

// Copied verbatim from imgui.cpp (it is a static function there, so it cannot be linked): the probe uses it
// to pin the algorithm the Rust port mirrors.
static void SortAndFuseRanges(ImVector<ImGuiListClipperRange>& ranges, int offset = 0)
{
    if (ranges.Size - offset <= 1)
        return;
    for (int sort_end = ranges.Size - offset - 1; sort_end > 0; --sort_end)
        for (int i = offset; i < sort_end + offset; ++i)
            if (ranges[i].Min > ranges[i + 1].Min)
                ImSwap(ranges[i], ranges[i + 1]);
    for (int i = 1 + offset; i < ranges.Size; i++)
    {
        if (ranges[i - 1].Max < ranges[i].Min)
            continue;
        ranges[i - 1].Min = ImMin(ranges[i - 1].Min, ranges[i].Min);
        ranges[i - 1].Max = ImMax(ranges[i - 1].Max, ranges[i].Max);
        ranges.erase(ranges.Data + i);
        i--;
    }
}
static void dump(const char* label, const ImVector<ImGuiListClipperRange>& ranges)
{
    printf("%s", label);
    for (int i = 0; i < ranges.Size; i++)
        printf(" %d..%d", ranges[i].Min, ranges[i].Max);
    printf("\n");
}

int main()
{
    ImGui::CreateContext();

    ImVector<ImGuiListClipperRange> ranges;
    ranges.push_back(ImGuiListClipperRange::FromIndices(10, 20));
    ranges.push_back(ImGuiListClipperRange::FromIndices(15, 25));
    ranges.push_back(ImGuiListClipperRange::FromIndices(30, 40));
    ranges.push_back(ImGuiListClipperRange::FromIndices(40, 50));
    dump("input", ranges);
    SortAndFuseRanges(ranges, 0);
    dump("fused", ranges);

    ImVector<ImGuiListClipperRange> unsorted;
    unsorted.push_back(ImGuiListClipperRange::FromIndices(50, 60));
    unsorted.push_back(ImGuiListClipperRange::FromIndices(5, 8));
    unsorted.push_back(ImGuiListClipperRange::FromIndices(9, 12));
    SortAndFuseRanges(unsorted, 0);
    dump("sorted", unsorted);

    ImVector<ImGuiListClipperRange> with_prefix;
    with_prefix.push_back(ImGuiListClipperRange::FromIndices(100, 200));
    with_prefix.push_back(ImGuiListClipperRange::FromIndices(30, 40));
    with_prefix.push_back(ImGuiListClipperRange::FromIndices(10, 20));
    with_prefix.push_back(ImGuiListClipperRange::FromIndices(5, 25));
    SortAndFuseRanges(with_prefix, 1);
    dump("prefix", with_prefix);

    ImVector<ImGuiListClipperRange> single;
    single.push_back(ImGuiListClipperRange::FromIndices(7, 9));
    SortAndFuseRanges(single, 0);
    dump("single", single);

    ImVector<ImGuiListClipperRange> positions;
    positions.push_back(ImGuiListClipperRange::FromPositions(10.7f, 20.2f, -1, 2));
    positions.push_back(ImGuiListClipperRange::FromPositions(5.5f, 15.0f, 0, 0));
    SortAndFuseRanges(positions, 0);
    dump("positions", positions);
    printf("flags %d %d %d\n", positions[0].PosToIndexConvert ? 1 : 0,
        (int)positions[0].PosToIndexOffsetMin, (int)positions[0].PosToIndexOffsetMax);

    ImGui::DestroyContext();
    return 0;
}