// item_status_probe: the per item status queries of the reference, frame by frame, so the Rust port can
// be compared byte for byte.
//
// What it pins: `IsItemEdited`, `IsItemActivated`, `IsItemDeactivated`, `IsItemDeactivatedAfterEdit`,
// `IsItemActive` and `IsItemHovered` for a button, a checkbox, a slider and a text field driven by the
// same mouse and keyboard schedule the port replays. The item rectangles are dumped too, so a layout
// difference shows up as itself instead of as a mysterious predicate mismatch.
//
// The schedule is driven by the rectangles measured on frame 0, which is what keeps the two
// implementations comparable: the same *scenario* runs on both, each one finding its own widgets.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static ImVec2 g_rect_min[8];
static ImVec2 g_rect_max[8];

enum Item
{
    Item_Button = 0,
    Item_Checkbox = 1,
    Item_Slider = 2,
    Item_Input = 3,
    Item_Selectable = 4,
    Item_Tree = 5,
    Item_Separator = 6,
    Item_Bullet = 7
};

static ImVec2 centre(Item item)
{
    return ImVec2((g_rect_min[item].x + g_rect_max[item].x) * 0.5f, (g_rect_min[item].y + g_rect_max[item].y) * 0.5f);
}

static ImVec2 g_origin;

static void dump(const char* name, Item item)
{
    const ImGuiID id = ImGui::GetItemID();
    // Rectangles are dumped relative to the first item's corner: the two implementations may put the
    // window's title bar in different places, and what this probe is about is the items, not the frame.
    const ImVec2 mn = ImVec2(ImGui::GetItemRectMin().x - g_origin.x, ImGui::GetItemRectMin().y - g_origin.y);
    const ImVec2 mx = ImVec2(ImGui::GetItemRectMax().x - g_origin.x, ImGui::GetItemRectMax().y - g_origin.y);
    printf(
        "%s id %08X rect %.0f,%.0f,%.0f,%.0f ed %d act %d deact %d afteredit %d active %d hov %d\n",
        name,
        (unsigned)id,
        mn.x, mn.y, mx.x, mx.y,
        ImGui::IsItemEdited() ? 1 : 0,
        ImGui::IsItemActivated() ? 1 : 0,
        ImGui::IsItemDeactivated() ? 1 : 0,
        ImGui::IsItemDeactivatedAfterEdit() ? 1 : 0,
        ImGui::IsItemActive() ? 1 : 0,
        ImGui::IsItemHovered() ? 1 : 0);
    printf("  toggled %d\n", ImGui::IsItemToggledOpen() ? 1 : 0);
    // The delayed single click, in its own line because it is about the mouse and not the item.
    printf("  delay %d\n", ImGui::IsMouseReleasedWithDelay(0, 0.02f) ? 1 : 0);
}

// What the frame does to the input, driven by the rectangles measured on frame 0.
struct Step
{
    int target;    // -1: the mouse stays out of the window
    int down;      // 0 or 1
    float dx;      // offset from the centre of the target
    const char* text;
    int repeat_text;
};

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(400.0f, 300.0f);
    io.DeltaTime = 1.0f / 60.0f;
    // A real backend builds the atlas on the first frame; the probe has no backend, so it does it here.
    unsigned char* pixels = NULL;
    int width = 0, height = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &width, &height);

    bool checked = false;
    float value = 5.0f;
    static char text[64] = "ab";

    const Step steps[] = {
        { -1, 0, 0.0f, NULL, 0 },                    // 0: measure the rectangles
        { Item_Button, 0, 0.0f, NULL, 0 },           // 1: over the button
        { Item_Button, 1, 0.0f, NULL, 0 },           // 2: press it
        { Item_Button, 0, 0.0f, NULL, 0 },           // 3: release: pressed
        { Item_Checkbox, 0, 0.0f, NULL, 0 },         // 4: over the checkbox
        { Item_Checkbox, 1, 0.0f, NULL, 0 },         // 5: toggles on the press
        { Item_Checkbox, 0, 0.0f, NULL, 0 },         // 6
        { Item_Checkbox, 1, 0.0f, NULL, 0 },         // 7: toggles back
        { Item_Checkbox, 0, 0.0f, NULL, 0 },         // 8
        { Item_Slider, 0, 0.0f, NULL, 0 },           // 9: over the slider
        { Item_Slider, 1, 0.0f, NULL, 0 },           // 10: grab it
        { Item_Slider, 1, 40.0f, NULL, 0 },          // 11: drag: edited
        { Item_Slider, 1, 80.0f, NULL, 0 },          // 12: drag again
        { Item_Slider, 0, 80.0f, NULL, 0 },          // 13: release: deactivated after edit
        { Item_Input, 0, 0.0f, NULL, 0 },            // 14: over the text field
        { Item_Input, 1, 0.0f, NULL, 0 },            // 15: activate it
        { Item_Input, 0, 0.0f, NULL, 0 },            // 16
        { -1, 0, 0.0f, "x", 0 },                     // 17: type with the mouse away
        { -1, 0, 0.0f, "yz", 0 },                    // 18
        { Item_Button, 1, 0.0f, NULL, 0 },           // 19: clicking elsewhere deactivates the field
        { Item_Button, 0, 0.0f, NULL, 0 },           // 20
        { Item_Selectable, 0, 0.0f, NULL, 0 },       // 21: over the selectable
        { Item_Selectable, 1, 0.0f, NULL, 0 },       // 22: press it
        { Item_Selectable, 0, 0.0f, NULL, 0 },       // 23: release: selected and edited
        { -1, 0, 0.0f, NULL, 0 },                    // 24: away, the delayed click ticks here
        { -1, 0, 0.0f, NULL, 0 },                    // 25
        { -1, 0, 0.0f, NULL, 0 },                    // 26
        { Item_Tree, 0, 0.0f, NULL, 0 },             // 27: over the tree node
        { Item_Tree, 1, 0.0f, NULL, 0 },             // 28: press it
        { Item_Tree, 0, 0.0f, NULL, 0 },             // 29: release: it opens, toggled
        { Item_Tree, 0, 0.0f, NULL, 0 },             // 30
        { Item_Tree, 1, 0.0f, NULL, 0 },             // 31: press again
        { Item_Tree, 0, 0.0f, NULL, 0 },             // 32: release: it closes, toggled
        { -1, 0, 0.0f, NULL, 0 },                    // 33: the separator and the bullet are
        { -1, 0, 0.0f, NULL, 0 },                    // 34  identifier-less items
        { -1, 0, 0.0f, NULL, 0 }                     // 35
    };
    const int step_count = (int)(sizeof(steps) / sizeof(steps[0]));

    for (int frame = 0; frame < step_count; frame++)
    {
        const Step& step = steps[frame];
        if (step.target < 0)
        {
            io.AddMousePosEvent(-FLT_MAX, -FLT_MAX);
        }
        else
        {
            const ImVec2 at = centre((Item)step.target);
            io.AddMousePosEvent(at.x + step.dx, at.y);
        }
        io.AddMouseButtonEvent(0, step.down != 0);
        if (step.text != NULL)
            io.AddInputCharactersUTF8(step.text);

        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
        ImGui::SetNextWindowSize(ImVec2(300.0f, 200.0f));
        ImGui::Begin("S");
        printf("frame %d\n", frame);
        ImGui::Button("A");
        if (frame == 0)
            g_origin = ImGui::GetItemRectMin();
        dump("A", Item_Button);
        if (frame == 0)
        {
            g_rect_min[Item_Button] = ImGui::GetItemRectMin();
            g_rect_max[Item_Button] = ImGui::GetItemRectMax();
        }
        ImGui::Checkbox("C", &checked);
        dump("C", Item_Checkbox);
        if (frame == 0)
        {
            g_rect_min[Item_Checkbox] = ImGui::GetItemRectMin();
            g_rect_max[Item_Checkbox] = ImGui::GetItemRectMax();
        }
        ImGui::SliderFloat("S", &value, 0.0f, 10.0f);
        dump("S", Item_Slider);
        if (frame == 0)
        {
            g_rect_min[Item_Slider] = ImGui::GetItemRectMin();
            g_rect_max[Item_Slider] = ImGui::GetItemRectMax();
        }
        ImGui::InputText("T", text, sizeof(text));
        dump("T", Item_Input);
        if (frame == 0)
        {
            g_rect_min[Item_Input] = ImGui::GetItemRectMin();
            g_rect_max[Item_Input] = ImGui::GetItemRectMax();
        }
        ImGui::Selectable("Sel", false);
        dump("Sel", Item_Selectable);
        if (frame == 0)
        {
            g_rect_min[Item_Selectable] = ImGui::GetItemRectMin();
            g_rect_max[Item_Selectable] = ImGui::GetItemRectMax();
        }
        if (ImGui::TreeNode("N"))
        {
            ImGui::Text("child");
            ImGui::TreePop();
        }
        dump("N", Item_Tree);
        if (frame == 0)
        {
            g_rect_min[Item_Tree] = ImGui::GetItemRectMin();
            g_rect_max[Item_Tree] = ImGui::GetItemRectMax();
        }
        ImGui::Separator();
        dump("Sep", Item_Separator);
        if (frame == 0)
        {
            g_rect_min[Item_Separator] = ImGui::GetItemRectMin();
            g_rect_max[Item_Separator] = ImGui::GetItemRectMax();
        }
        ImGui::BulletText("b");
        dump("Bul", Item_Bullet);
        if (frame == 0)
        {
            g_rect_min[Item_Bullet] = ImGui::GetItemRectMin();
            g_rect_max[Item_Bullet] = ImGui::GetItemRectMax();
        }
        printf("state checked %d value %.2f text %s\n", checked ? 1 : 0, value, text);
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
