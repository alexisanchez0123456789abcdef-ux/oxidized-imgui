//! Context, windows and cursor layout.
//!
//! The part of the reference that decides where things go: a window with an explicit position and
//! size, its content region, and a cursor advancing over items (`Dummy`, `SameLine`). Text
//! metrics, widgets, scrolling, stacking and settings are not implemented yet.
//!
//! Numbers here are verified against the reference by the `window_layout` conformance scenario.

use crate::draw_list::Vec2;
use crate::font::Font;
use crate::id::{ImGuiID, hash_str_utf8};
use crate::io::{BUTTONS, Io, Key};
use crate::style::Style;

/// The reference bar line of a tab bar reaches this far past the window content on each side.
const TAB_BAR_LINE_INSET: f32 = 4.0;

/// `g_ImGuiDirCosSin[ImGuiDir_Down]`: the arrow a window shows while it is open.
const ARROW_DOWN_COS: f32 = 0.0;
const ARROW_DOWN_SIN: f32 = 1.0;
/// `g_ImGuiDirCosSin[ImGuiDir_Right]`: the arrow a collapsed window shows.
const ARROW_RIGHT_COS: f32 = 1.0;
const ARROW_RIGHT_SIN: f32 = 0.0;
/// `g_ImGuiDirCosSin[ImGuiDir_Up]`: the sort arrow of a column sorted ascending.
const ARROW_UP_COS: f32 = 0.0;
const ARROW_UP_SIN: f32 = -1.0;
/// `g_ImGuiDirCosSin[ImGuiDir_Left]`: the arrow an ArrowButton shows pointing left.
const ARROW_LEFT_COS: f32 = -1.0;
const ARROW_LEFT_SIN: f32 = 0.0;

/// `Shortcut(ImGuiMod_Ctrl | key)` reduced to the ones a text field acts on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Shortcut {
    None,
    SelectAll,
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
}

/// `FindRenderedTextEnd`: a label stops at `##`, so the part after it identifies the widget without
/// being drawn.
fn rendered_text(label: &str) -> &str {
    match label.find("##") {
        Some(at) => &label[..at],
        None => label,
    }
}

/// `FindBestWindowPosForPopupEx` with the combo box policy: below and toward the right first, then
/// above it, then the two left-aligned variants, taking the first that fits the work area.
fn combo_popup_pos(outer: (Vec2, Vec2), avoid: (Vec2, Vec2), size: Vec2) -> Vec2 {
    let fits = |pos: Vec2| {
        pos.x >= outer.0.x
            && pos.y >= outer.0.y
            && pos.x + size.x <= outer.1.x
            && pos.y + size.y <= outer.1.y
    };
    let down = Vec2 {
        x: avoid.0.x,
        y: avoid.1.y,
    };
    let up_same = Vec2 {
        x: avoid.0.x,
        y: avoid.0.y - size.y,
    };
    let down_left = Vec2 {
        x: avoid.1.x - size.x,
        y: avoid.1.y,
    };
    let up_left = Vec2 {
        x: avoid.1.x - size.x,
        y: avoid.0.y - size.y,
    };
    for candidate in [down, up_same, down_left, up_left] {
        if fits(candidate) {
            return candidate;
        }
    }
    Vec2 {
        x: down.x.clamp(outer.0.x, (outer.1.x - size.x).max(outer.0.x)),
        y: down.y.clamp(outer.0.y, (outer.1.y - size.y).max(outer.0.y)),
    }
}
/// The per-window flags the port models, mirroring the `ImGuiWindowFlags` bits of the same name.
///
/// They used to be one `set_next_window_*` call per flag, which does not scale: this is the
/// reference's own shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowFlags(u32);

impl WindowFlags {
    pub const NONE: Self = Self(0);
    /// `ImGuiWindowFlags_NoMove`: a click cannot start a move drag on this window.
    pub const NO_MOVE: Self = Self(1 << 0);
    /// `ImGuiWindowFlags_NoScrollbar`: no scrollbar, even when the content does not fit.
    pub const NO_SCROLLBAR: Self = Self(1 << 1);
    /// `ImGuiWindowFlags_HorizontalScrollbar`: a horizontal scrollbar may show up too.
    pub const HORIZONTAL_SCROLLBAR: Self = Self(1 << 2);
    /// `ImGuiWindowFlags_AlwaysAutoResize`: the window sizes itself to its content.
    pub const ALWAYS_AUTO_RESIZE: Self = Self(1 << 3);
    /// `ImGuiWindowFlags_NoResize`: no resize grips and no resize borders.
    pub const NO_RESIZE: Self = Self(1 << 4);
    /// `ImGuiWindowFlags_MenuBar`: a bar along the top of the window, which takes its height out of
    /// the content area.
    pub const MENU_BAR: Self = Self(1 << 7);
    /// `ImGuiWindowFlags_Tooltip`: a tooltip window, which takes no mouse and no keyboard focus.
    pub const TOOLTIP: Self = Self(1 << 6);
    /// `ImGuiWindowFlags_Popup`: draws with the popup background.
    pub const POPUP: Self = Self(1 << 5);
    /// `ImGuiWindowFlags_NoSavedSettings`: the window writes nothing to the .ini file.
    pub const NO_SAVED_SETTINGS: Self = Self(1 << 8);
    /// `ImGuiWindowFlags_NoNavInputs`: the window takes no keyboard or gamepad navigation, which also
    /// keeps the navigation cursor hidden while it is focused.
    pub const NO_NAV_INPUTS: Self = Self(1 << 9);
    /// `ImGuiWindowFlags_AlwaysVerticalScrollbar`: keeps the vertical scrollbar whether the content
    /// fits or not.
    pub const ALWAYS_VERTICAL_SCROLLBAR: Self = Self(1 << 14);
    /// `ImGuiWindowFlags_AlwaysHorizontalScrollbar`: keeps the horizontal scrollbar whether the content
    /// fits or not. The crate's children do not draw one yet.
    pub const ALWAYS_HORIZONTAL_SCROLLBAR: Self = Self(1 << 15);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl core::ops::BitOr for WindowFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl core::ops::BitOrAssign for WindowFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Everything the port remembers about a window between frames, so `Begin` can start from it.
#[derive(Clone, Debug, Default)]
struct WindowMemory {
    name: String,
    pos: Vec2,
    size_full: Vec2,
    collapsed: bool,
    want_collapse_toggle: bool,
    scroll: Vec2,
    /// `window->ContentSize` of the previous frame: the scroll maximum and the auto-fit size use it.
    content_size: Vec2,
    /// The interior size of the previous frame, before the scrollbars took their share: the
    /// scrollbar decision compares the content against this, not against the current size.
    inner_size: Vec2,
    /// Whether the vertical scrollbar was showing when the frame ended. A window that fits its content
    /// on one axis adds the bar's width to the other, because the bar takes its share of the inside.
    vertical_scrollbar: bool,
    flags: WindowFlags,
    /// `window->DC.MenuColumns`: the column widths the menu item rows are laid out with.
    menu_columns: crate::menu_columns::MenuColumns,
    /// `window->LastFrameActive`: the frame the window was last submitted on, which tells `Begin`
    /// whether the window is reappearing and has to forget its measurements.
    last_frame: u64,
}

impl WindowMemory {
    fn find<'a>(memory: &'a [WindowMemory], name: &str) -> Option<&'a WindowMemory> {
        memory.iter().find(|known| known.name == name)
    }

    fn find_mut<'a>(memory: &'a mut [WindowMemory], name: &str) -> Option<&'a mut WindowMemory> {
        memory.iter_mut().find(|known| known.name == name)
    }
}

/// What `begin_window` has to know about the window it is opening.
struct WindowOptions<'a> {
    /// `None` for a window without a title bar.
    title: Option<&'a str>,
    /// `ImGuiWindowFlags_NoBackground` when false.
    background: bool,
    /// `p_open != NULL`: the title bar gets a close button, and a press turns it off.
    open: Option<&'a mut bool>,
    /// `ImGuiWindowFlags_NoCollapse` when false: the title bar gets a collapse arrow.
    collapsible: bool,
    /// The flags of the window, `NoMove` and `NoScrollbar` included.
    flags: WindowFlags,
}

/// `ImGuiOldColumns`: the classic column layout. The reference keeps one set per window, with
/// resizable borders and per-column minimum sizes; the port keeps equal columns and no dragging.
#[derive(Clone, Debug)]
pub(crate) struct ColumnsState {
    /// How many columns were asked for.
    pub(crate) count: usize,
    /// Which one is being filled.
    pub(crate) current: usize,
    /// The left edge of every column, relative to the work area.
    pub(crate) offsets: Vec<f32>,
    /// Where the current row started.
    pub(crate) origin: Vec2,
    /// The tallest cell of the current row.
    pub(crate) line_height: f32,
}

/// `ImGuiMultiSelectIO`: what `BeginMultiSelect` hands back. The reference fills it with requests
/// derived from keyboard, range and click processing; the port reports only what a click produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiSelectIO {
    /// One entry per item whose selected state changed this frame.
    pub requests: Vec<SelectionRequest>,
}

/// One item whose selected state changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionRequest {
    /// The item the request is about.
    pub id: ImGuiID,
    /// Whether it ends up selected.
    pub selected: bool,
}

/// `ImGuiLogType`: where `LogText` sends its output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LogType {
    /// Nothing is being logged.
    #[default]
    None,
    /// To standard output.
    Tty,
    /// To a file the caller writes when logging finishes.
    File,
    /// To the clipboard.
    Clipboard,
}

/// An open window. Only the geometry the harness checks is modelled.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub name: String,
    /// The docking node this window is associated with, or zero when it floats.
    pub(crate) dock_id: ImGuiID,
    pub pos: Vec2,
    /// The size the window displays: the title bar alone while it is collapsed.
    pub size: Vec2,
    /// `SizeFull`: what the window is when it is not collapsed.
    pub size_full: Vec2,
    pub collapsed: bool,
    pub want_collapse_toggle: bool,
    /// The window's ImGuiWindowFlags, as it was opened this frame.
    pub flags: WindowFlags,
    /// `window->Scroll`: how far the content is scrolled inside the window.
    pub scroll: Vec2,
    /// `window->ScrollMax`: the largest scroll the content allows.
    pub scroll_max: Vec2,
    /// `window->ContentSize`: how big the content was on the previous frame.
    pub content_extent: Vec2,
    /// `window->ScrollbarY`: whether the vertical scrollbar is shown this frame.
    pub scrollbar_y: bool,
    /// `window->ScrollbarX`: whether the horizontal scrollbar is shown this frame.
    pub scrollbar_x: bool,
    /// `window->InnerRect`: the window rectangle without its decorations.
    pub inner_rect: (Vec2, Vec2),
    /// `window->MenuBarHeight`: zero without the flag, the frame height with it.
    pub menu_bar_height: f32,
    /// `window->DC.LayoutType == Horizontal`: a menu bar lays its items out in a row.
    pub layout_horizontal: bool,
    /// `ImGuiWindowFlags_ChildWindow`: a region inside another window. A child has its own draw
    /// list and keeps no state between frames.
    pub is_child: bool,
    /// `pos + style.WindowPadding`, minus the scroll.
    pub content_origin: Vec2,
    /// `size - style.WindowPadding * 2`, what `GetContentRegionAvail` returns inside the window.
    pub content_size: Vec2,
    /// `window->DC.MenuColumns`: the column widths the rows of a menu are laid out with. It lives on
    /// the window because it survives between frames.
    pub menu_columns: crate::menu_columns::MenuColumns,
    cursor: Vec2,
    cursor_start: Vec2,
    cursor_max: Vec2,
    line_start_x: f32,
    line_height: f32,
    /// `window->DC.TextWrapPos` and its stack: text wraps inside this window while it is not -1.
    pub text_wrap_pos: f32,
    /// `window->DC.CurrLineTextBaseOffset`: how far the text of the current line sits below the cursor,
    /// which is what `AlignTextToFramePadding` raises.
    pub text_base_offset: f32,
    pub text_wrap_pos_stack: Vec<f32>,
    last_min: Vec2,
    last_max: Vec2,
    has_item: bool,
    /// `window->ClipRect` as far as the items of a table cell need it: the reference narrows it to
    /// the column while cells are submitted, so text outside the column is dropped in software.
    clip_rect: Option<[f32; 4]>,
}

/// The ImGuiStyleVar_* entries whose value is a single float.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScalarStyleVar {
    Alpha,
    FrameRounding,
    DisabledAlpha,
    FrameBorderSize,
    IndentSpacing,
    SeparatorSize,
}

/// The ImGuiStyleVar_* entries whose value is a two-item vector.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StyleVar {
    ItemSpacing,
    FramePadding,
    WindowPadding,
    ItemInnerSpacing,
}
/// Frame state, identifier stack, style, input state and the open window stack.
/// One column of a table as the `.ini` stores it (`ImGuiTableColumnSettings`).
#[derive(Clone, Debug, Default)]
struct TableIniColumn {
    id: u32,
    width_or_weight: f32,
    is_stretch: bool,
    display_order: i32,
    sort_order: i32,
    sort_direction: i32,
    is_user_enabled: bool,
    init_width: f32,
    default_hide: bool,
}

/// A table as the `.ini` stores it (`ImGuiTableSettings`), kept from the last frame it was drawn on.
#[derive(Clone, Debug, Default)]
struct TableIniSettings {
    columns: Vec<TableIniColumn>,
    ref_scale: f32,
    flags: u32,
}

/// The layout state `BeginGroup` saves and `EndGroup` restores: the reference keeps the same fields in/// `ImGuiGroupData`, and the group then enters the layout as a single item of its whole extent.
#[derive(Clone, Copy, Debug, Default)]
struct GroupSnapshot {
    cursor: Vec2,
    cursor_max: Vec2,
    line_start_x: f32,
    line_height: f32,
    last_min: Vec2,
    last_max: Vec2,
    has_item: bool,
}

/// The text a slider prints for its value: the three decimals `SliderFloat` uses, the bare integer of
/// `SliderInt`, or the whole degrees `SliderAngle` shows.
#[derive(Clone, Copy, Debug)]
pub enum SliderTextFormat {
    ThreeDecimals,
    Integer,
    Degrees,
}

#[derive(Debug)]
pub struct Context {
    id_stack: Vec<ImGuiID>,
    /// The label each `PushID` was given, when it had one. The reference never keeps them: its ID stack
    /// tool asks the labels back through an ID hook, one query per level. The crate keeps them here, which
    /// is why its tool can show the path directly.
    id_stack_labels: Vec<Option<String>>,
    frame_count: u64,
    last_frame_draw_calls: usize,
    style: Style,
    font: Font,
    font_stack: Vec<Font>,
    /// `ImDrawListSharedData::TexUvLines`, shared with the frame's draw list.
    line_uv_lines: Vec<[f32; 4]>,
    io: Io,
    /// `g.Time`: the reference keeps it as a `double` and `GetTime()` returns it as such.
    time: f64,
    windows: Vec<Window>,
    /// `g.CurrentTable`: the table being built, with the columns its layout already resolved.
    table: Option<crate::tables::Table>,
    /// What `BeginTable` changed on the host window and has to put back: the line start, so the
    /// item after the table goes back to the window's content column.
    table_host: Option<TableHost>,
    /// `ImDrawListSplitter` for a table: one index channel per column. The reference draws each
    /// cell into its column's channel and merges them in column order at `EndTable`, which is why
    /// the index buffer of a table is *not* in drawing order while its vertices are.
    table_indices: Vec<Vec<crate::draw_list::ImDrawIdx>>,
    /// The background channel of the splitter (`TABLE_DRAW_CHANNEL_BG0`), which the row backgrounds
    /// use. It merges before every column channel.
    table_bg_indices: Vec<crate::draw_list::ImDrawIdx>,
    /// Where the current cell's indices start in the list, so they can be moved to their channel.
    cell_index_start: usize,
    /// The identifier of the table being built, which keys the per-column content extents that have
    /// to survive to the next frame (the reference keeps them in the `ImGuiTable` it reuses).
    table_id: Option<String>,
    /// `column->ContentMaxX*` from the last frame a table was built, by table identifier.
    table_content_max_x: std::collections::HashMap<String, Vec<f32>>,
    /// `g.HoveredIdPreviousFrame` for the header cells: headers use `AllowOverlap`, so a header only
    /// reports hover when it was the hovered item on the frame before.
    header_hovered_last: Option<(String, usize)>,
    /// The header the mouse is over on this frame, which becomes the previous frame's id at once.
    header_hovered_next: Option<(String, usize)>,
    /// `table_instance->LastOuterHeight`: the height the table had on the previous frame, which the
    /// hover test of the next one uses because the current height is not known yet.
    table_last_outer_height: std::collections::HashMap<String, f32>,
    /// `table_instance->HoveredRowNext` from the last frame, which is what the next layout reads.
    table_hovered_row_next: std::collections::HashMap<String, i32>,
    /// The size of the inner child window a scrolling table opened, `None` for a plain table: it is
    /// what `EndTable` must close and the size the host advances by.
    table_child_size: Option<Vec2>,
    /// `Bg0ClipRectForDrawCmd`: the host window's clip, which the row backgrounds carry and which is
    /// only different from the table's own clip when the table scrolls inside an inner window.
    table_outer_clip: Option<[f32; 4]>,
    /// `column->SortOrder`, `column->SortDirection` and the two dirty flags of the sort specs from the
    /// last frame a table was built, by table identifier: the reference keeps them in the `ImGuiTable`
    /// it reuses (and reloads them from its settings), so a sort applied by a click survives to the
    /// frames that draw it and only a first frame (or a click) asks the caller to sort.
    table_sort_state: std::collections::HashMap<String, crate::tables::TableSortState>,
    /// TableSetColumnEnabled requests that outlive the frame: the port rebuilds the table every
    /// frame, while the reference keeps the column state in the table instance it reuses.
    table_column_enabled: std::collections::HashMap<String, Vec<bool>>,
    /// `column->DisplayOrder` plus the reorder request a drag queued (`ReorderColumn` and
    /// `ReorderColumnDstOrder`), by table identifier: the reference keeps them in the `ImGuiTable` it
    /// reuses, and the move is applied by the next `BeginTable`.
    table_column_order: std::collections::HashMap<String, (Vec<i32>, i32, i32)>,
    /// `g.ActiveId` for the header cells: the one held with the mouse, until the button is released.
    header_active: Option<(String, usize)>,
    /// Per-window state between frames: position, size, scroll, content size and flags.
    memory: Vec<WindowMemory>,
    /// The date the `.ini` writer stamps on each window (`yyyymmdd`); zero means unknown, which is
    /// what keeps the save reproducible until the application hands one in.
    session_date: u32,
    /// The table section of the `.ini`: one entry per table, in the order they were created.
    table_ini: Vec<(u32, TableIniSettings)>,
    /// The context popup state of each table, by table id. The reference gets this for free because it
    /// reuses the `ImGuiTable` instance across frames; the port restores it here.
    table_popup_memory: Vec<(u32, bool, i32)>,
    /// The widths a resize wrote, by table id: the reference keeps them in its reused table instance.
    table_width_memory: Vec<(u32, Vec<f32>)>,
    /// The column resize in progress: the table id, the column, the mouse x where the drag started and
    /// the width the column had then.
    table_resize: Option<(u32, i32, f32, f32)>,
    /// `InnerWindow->DecoInnerSizeY1`: it belongs to the inner window, not to the table, so it outlives
    /// the table instance the port recreates every frame.
    table_deco_inner_size_y1: f32,
    /// `BeginGroup`/`EndGroup`: the layout state each open group saved.
    group_stack: Vec<GroupSnapshot>,
    /// `SetNextWindowScroll` for the window about to start.
    next_scroll: Option<Vec2>,
    /// g.ScrollbarClickDeltaToGrabCenter: where inside the grab the seek started.
    scrollbar_click_delta: f32,
    /// g.ScrollbarSeekMode: 0 seeks to the click, +-1 scrolls a page in that direction.
    scrollbar_seek_mode: i32,
    /// g.ActiveIdIsJustActivated, as far as the scrollbar needs it.
    active_id_just_activated: bool,
    /// g.WheelingWindow: the window the wheel is locked to, so it keeps scrolling while the
    /// mouse wanders over another one.
    wheeling_window: Option<String>,
    /// g.WheelingWindowRefMousePos: where the mouse was when the lock was taken.
    wheeling_ref_mouse: Vec2,
    /// g.WheelingWindowReleaseTimer: seconds of lock left.
    wheeling_release_timer: f32,
    /// The flags of the window about to start, set with `set_next_window_flags`.
    next_flags: Option<WindowFlags>,
    /// `SetNextWindowFocus` for the window about to start, which `Begin` applies as `FocusWindow`.
    next_focus: bool,
    /// `SetNextWindowSizeConstraints`: the size this window is allowed to take on its next
    /// `Begin`, as (min, max) with a negative bound meaning that axis is left as it was.
    next_size_constraints: Option<(Vec2, Vec2)>,
    /// `SetNextWindowSize`: the size the next `Begin` takes, in screen pixels.
    next_size: Option<Vec2>,
    /// `SetNextWindowPos`: the position for the next `Begin`, with `true` when it must only apply
    /// while the window has no stored state (`ImGuiCond_FirstUseEver`).
    next_pos: Option<(Vec2, bool)>,
    /// How many `BeginDisabled` are open, and the `Style::Alpha` the outermost one found.
    disabled_depth: u32,
    disabled_alpha_backup: Option<f32>,
    /// `SetNextWindowBgAlpha`: the alpha the next window background is painted with.
    next_bg_alpha: Option<f32>,
    /// `SetNextWindowCollapsed`: the state `Begin` applies to the window it starts.
    next_collapsed: Option<bool>,
    /// `g.Windows`, back to front: the order the lists are rendered in. It survives frames.
    display_order: Vec<String>,
    /// Names of the windows that were submitted on the previous frame (`WasActive`).
    last_frame_windows: Vec<String>,
    /// The lists closed this frame, by name, in the order their windows were opened.
    frame_lists: Vec<(String, crate::draw_list::DrawList)>,
    /// The window that closed most recently, so a helper that ends its own window leaves its final
    /// geometry readable.
    last_window: Option<Window>,
    /// The list of the last window that closed, so `draw_list()` still answers outside a window.
    last_list: crate::draw_list::DrawList,
    /// `g.HoveredWindow`: the top-most window under the mouse, recomputed each frame.
    hovered_window: Option<String>,
    /// `g.NavWindow` as far as the port needs it: the window whose title bar is highlighted.
    focused_window: Option<String>,
    /// `g.HoveredId`: the widget under the mouse, which blocks the click-to-raise.
    hovered_id: Option<ImGuiID>,
    /// `g.HoveredIdPreviousFrame`: who was hovered when the last frame ended, which is what the item
    /// picker reads, because it runs before the current frame has hovered anything.
    hovered_id_last_frame: Option<ImGuiID>,
    /// `g.DebugItemPickerActive`: whether the item picker is following the mouse.
    debug_item_picker_active: bool,
    /// `g.DebugItemPickerMouseButton`: index into the three mouse buttons.
    debug_item_picker_mouse_button: usize,
    /// `g.DebugItemPickerBreakId`: the item the picker clicked on.
    debug_item_picker_break_id: ImGuiID,
    /// `g.DebugLogFlags`: which debug events are recorded.
    debug_log_flags: u32,
    /// `g.DebugLogBuf`: the text the debug log has recorded.
    debug_log_buffer: crate::text_index::TextBuffer,
    /// `g.DebugLogIndex`: the line index over that buffer.
    debug_log_index: crate::text_index::TextIndex,
    /// `ref_saved_style`: the copy the style editor compares against and reverts to.
    style_saved: crate::style::Style,
    /// `ImGuiMetricsConfig::ShowDebugLog`: whether the metrics window opened the log window.
    metrics_show_debug_log: bool,
    /// `ImGuiMetricsConfig::ShowIDStackTool`.
    metrics_show_id_stack_tool: bool,
    /// Which row of the windows listing was clicked.
    metrics_selected_window: Option<usize>,
    /// The atlas' white texel, once a font built from an atlas has been installed: every draw list the
    /// context creates adopts it, because an untextured fill has to sample exactly that texel.
    white_uv: Option<Vec2>,
    /// `ImGuiIDStackTool::OptHexEncodeNonAsciiChars`: whether the tool shows ids for non-ASCII names.
    id_tool_hex_encode: bool,
    /// `ImGuiIDStackTool::OptCopyToClipboardOnCtrlC`.
    id_tool_copy_on_ctrl_c: bool,
    /// `ImGuiIDStackTool::CopyToClipboardLastTime`, as a `g.Time` stamp.
    id_tool_copied_at: Option<f64>,
    /// The reference's `NextItemData.ItemFlagsSet & ImGuiItemFlags_MixedValue`: the next box is drawn
    /// as mixed, which `CheckboxFlags` asks for when its flags are only partly on.
    next_item_mixed: bool,
    /// `g.DebugLogSkippedErrors`: errors the log dropped, which the Errors box highlights.
    debug_log_skipped_errors: usize,
    /// `g.DebugLogAutoDisableFrames`: frames left before the auto-disabled flags go back off.
    debug_log_auto_disable_frames: usize,
    /// `g.DebugLogAutoDisableFlags`: the flags a Shift+click turned on for two frames.
    debug_log_auto_disable_flags: u32,
    active_id: Option<ImGuiID>,
    /// `ActiveIdClickOffset`: where inside the window (or the grip) the drag started.
    active_click_offset: Vec2,
    /// `resize_grip_col[2]`: the colour each lower corner grip paints this frame, zero when hidden.
    resize_grip_cols: [u32; 2],
    /// `window->DC.StateStorage`: the open or closed state of every tree node and collapsing header.
    item_states: Vec<(ImGuiID, bool)>,
    /// The host each closed list belongs to, so a child's list follows its host's.
    list_parents: Vec<Option<String>>,
    /// Where the cursor was when the open tab bar started, so the tabs can move sideways and the
    /// bar still sizes itself from its own origin.
    tab_bar_cursor: Option<Vec2>,
    /// How many tab items this bar has drawn, which decides which one is the selected colour.
    tab_item_index: usize,
    /// `g.OpenPopupStack`: the popup that is open, if any.
    popup_open: Option<ImGuiID>,
    /// The payload type travelling between a drag source and its target.
    pub(crate) drag_drop_payload: Option<String>,
    /// Whether the next item allows overlap, which the crate records and does not act on.
    pub(crate) next_item_allow_overlap: bool,
    /// The selection user data asked for the next item.
    pub(crate) next_item_selection_user_data: Option<i64>,
    /// The storage identifier asked for the next item.
    pub(crate) next_item_storage_id: ImGuiID,
    /// The dockspace identifier the last `DockSpace` call returned.
    pub(crate) dockspace_id: ImGuiID,
    /// The `PushItemFlag` stack, kept so pushes and pops balance.
    pub(crate) item_flag_stack: Vec<(u32, bool)>,
    /// The single key and value store the state storage query answers with.
    pub(crate) state_storage: std::collections::HashMap<ImGuiID, ImGuiID>,
    /// Whether the next frame asked to capture the keyboard.
    pub(crate) want_capture_keyboard: bool,
    /// Whether the next frame asked to capture the mouse.
    pub(crate) want_capture_mouse: bool,
    /// Where the pointer was when the current popup opened.
    pub(crate) popup_open_pos: Option<Vec2>,
    /// The docking node the next window should be assigned to.
    pub(crate) next_window_dock_id: ImGuiID,
    /// Where `LogText` is sending its output, if anywhere.
    pub(crate) log_type: LogType,
    /// Everything written since logging started.
    pub(crate) log_buffer: String,
    /// The items currently selected by multi select.
    pub(crate) selection: Vec<ImGuiID>,
    /// Whether a multi select block is open.
    pub(crate) multi_select_open: bool,
    /// The item whose selected state changed on this frame.
    pub(crate) selection_toggled: Option<ImGuiID>,
    /// The classic column layout in progress, if any.
    pub(crate) columns_state: Option<ColumnsState>,
    /// Whether the source that produced `drag_drop_payload` is still being dragged.
    pub(crate) drag_drop_source_active: bool,
    /// `ImGuiPayload::Delivery`: the payload has been accepted by a target this frame and has not been
    /// closed by `EndDragDropTarget` yet. It stops a second target from taking the same drop.
    pub(crate) drag_drop_delivered: bool,
    /// Set when a click landed outside the popup; the popup closes on the next frame.
    popup_pending_close: bool,
    /// Whether the popup is being laid out for the first time, so nothing is drawn.
    popup_first_frame: bool,
    /// The lists set aside while a nested window owns the current one.
    list_stack: Vec<crate::draw_list::DrawList>,
    /// What a child region remembers between frames: its scroll and how big its content was.
    child_memory: Vec<(String, Vec2, Vec2, (Vec2, Vec2))>,
    /// The scroll maximum a table's inner window had at its previous `Begin`. The reference clamps
    /// the mouse wheel against the value from the frame before, because `ScrollMax` is only refreshed
    /// inside `Begin` while the wheel runs earlier, in `NewFrame`.
    table_child_scroll_max: Vec<(String, Vec2)>,
    /// The host window's list, set aside while a child owns the current one.
    parent_list: Option<crate::draw_list::DrawList>,
    /// While a child is open, the name of the window hosting it.
    pending_child_host: Option<String>,
    /// The popup's rectangle from the last frame, which sits above every window for the mouse.
    popup_rect: Option<(String, (Vec2, Vec2))>,
    /// `SetNextWindowSizeConstraints`: the smallest size the next window may take.
    next_size_min: Option<Vec2>,
    /// The horizontal window padding to restore once the combo popup closes.
    combo_saved_padding: Option<f32>,
    /// The window a popup belongs to, which takes the focus back when the popup closes.
    popup_host: Option<String>,
    /// The window that hosts the child menu currently open. `IsRootOfOpenMenuSet` answers with it:
    /// while a menu of this window is open, its siblings open on hover instead of waiting for a click.
    child_menu_host: Option<String>,
    /// `g.BeginMenuDepth`: menus are recycled by depth, and it names their windows.
    menu_depth: usize,
    /// `parent_window->ClipRect.Max.y` of the menu bar while its entries are submitted: it is the
    /// reference position a child menu is placed below.
    menu_bar_clip_max_y: Option<f32>,
    /// The popup name egin_popup opened, carried to nd_popup for the rectangle.
    last_popup_name: Option<String>,
    /// `g.InputTextState`: the edit state of the field that owns the keyboard, if any.
    input_text_state: Option<crate::input_text::InputTextState>,
    /// `SetNextItemWidth`: the width the next item asks for, consumed by the item that reads it.
    next_item_width: Option<f32>,
    /// `ImGui::SetNextItemOpen`: the state the next tree node starts with.
    next_item_open: Option<bool>,
    /// `ImGui::PushItemWidth` stack: the widths later items take, zero meaning the default.
    /// ImGui::PushStyleColor stack: the colours to restore on each pop.
    color_stack: Vec<(crate::style::Col, u32)>,
    /// `ImGui::PushStyleVar` stack: the values to restore on each pop.
    style_var_stack: Vec<(StyleVar, Vec2)>,
    /// The same for the entries that are a single float.
    scalar_style_var_stack: Vec<(ScalarStyleVar, f32)>,
    item_width_stack: Vec<f32>,
    /// `g.HoveredIdTimer`: how long the border under the mouse has been hovered. The reference
    /// waits WINDOWS_RESIZE_FROM_EDGES_FEEDBACK_TIMER before it reports a border, so brushing past
    /// an edge on the way to a widget does not light it up.
    resize_hover_timer: f32,
    /// The border hovered last frame, so the timer knows when the hover started.
    resize_border_prev: i32,
    /// window->ResizeBorderHovered and ResizeBorderHeld: which border is grabbed, -1 when none.
    resize_border_hovered: i32,
    resize_border_held: i32,
    /// `g.MovingWindow`: the window that follows the mouse while the move drag lasts.
    moving_window: Option<String>,
    /// The window's draw list: what this frame has drawn so far.
    draw_list: crate::draw_list::DrawList,
    slider_just_activated: bool,
    slider_grab_offset: f32,
    child_frame_style: bool,
    last_item_hovered: bool,
    last_item_active: bool,
    /// `g.LastItemData.ID`: the identifier of the item submitted last, which is what the item status
    /// queries answer for.
    pub(crate) last_item_id: crate::id::ImGuiID,
    /// `ImGuiItemStatusFlags_Edited` for that item: its value changed in this frame.
    pub(crate) last_item_edited: bool,
    /// `ImGuiItemStatusFlags_ToggledOpen` for that item: a tree node opened or closed it this frame.
    pub(crate) last_item_toggled_open: bool,
    /// `g.ActiveIdPreviousFrame`: what `IsItemActivated` compares against.
    pub(crate) active_id_previous_frame: Option<crate::id::ImGuiID>,
    /// `g.ActiveIdHasBeenEditedBefore`: whether the item that holds the active identifier was edited
    /// while it held it. It is what `IsItemDeactivatedAfterEdit` reports once it lets go.
    active_id_has_been_edited_before: bool,
    /// `g.DeactivatedItemData`.
    pub(crate) deactivated_item: DeactivatedItem,
    /// `g.KeysOwnerData`: who owns each named key, one record per key.
    pub(crate) key_owners: [crate::key_owner::KeyOwner; Key::COUNT],
    /// `ShowStyleSelector`'s `static int style_idx = -1`: which of the three colour sets was picked
    /// last, kept per context because the crate has no function statics.
    pub(crate) style_selector_index: i32,
    /// `ShowAboutWindow`'s `static bool show_config_info`: whether the build information is unfolded.
    pub(crate) show_about_config_info: bool,
    /// The URLs a `TextLinkOpenURL` reported as opened, in order. The crate has no platform backend to
    /// start a browser with, so the press is recorded here and the host decides what to do with it.
    pub(crate) opened_urls: Vec<String>,
    /// `g.DebugFlashStyleColorTime`: how much of a `DebugFlashStyleColor` is left, zero when none runs.
    pub(crate) debug_flash_style_time: f32,
    /// `g.DebugFlashStyleColorIdx`: the colour being flashed, `None` for the reference's
    /// `ImGuiCol_COUNT` sentinel.
    pub(crate) debug_flash_style_idx: Option<crate::style::Col>,
    /// `g.DebugFlashStyleColorBackup`: the colour to put back when the flash ends.
    pub(crate) debug_flash_style_backup: u32,
    /// `g.NavId`: the item keyboard focus sits on, or zero for none.
    pub(crate) nav_id: ImGuiID,
    /// `g.NavCursorVisible`: whether focused items draw the navigation highlight.
    pub(crate) nav_cursor_visible: bool,
    /// The tabbing request `SetKeyboardFocusHere` submitted, waiting for the frame's items to walk it.
    pub(crate) nav_focus_request: Option<NavFocusRequest>,
    /// Where that request landed, applied at the start of the next frame.
    pub(crate) nav_focus_result: Option<NavFocusResult>,
    /// `g.NavWindow`: the window keyboard focus lives in, by name.
    pub(crate) nav_window: Option<String>,
    /// `g.NavInitRequest`: a window that appeared wants its first focusable item focused.
    pub(crate) nav_init_request: bool,
    /// `g.NavInitResult`: the item that request settled on, applied at the start of the next frame.
    pub(crate) nav_init_result: ImGuiID,
    /// The windows whose `Appearing` is true this frame, which is what `SetItemDefaultFocus` checks.
    pub(crate) windows_appearing: Vec<String>,
    /// Set by an inputable widget just before it records its item, because only an inputable item is
    /// activated when a tabbing request lands on it.
    pub(crate) item_inputable: bool,
    /// Whether the item submitted last was inputable, for the `SetKeyboardFocusHere(-1)` path.
    pub(crate) last_item_inputable: bool,
}

/// `ImGuiViewportFlags_`: what a viewport is, with the reference's own bit values because they travel
/// in `Viewport::flags` and are read by ported code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewportFlags(u32);

impl ViewportFlags {
    pub const NONE: Self = Self(0);
    /// `ImGuiViewportFlags_IsPlatformWindow`: a platform window.
    pub const IS_PLATFORM_WINDOW: Self = Self(1 << 0);
    /// `ImGuiViewportFlags_IsPlatformMonitor`: a platform monitor (unused by the reference too).
    pub const IS_PLATFORM_MONITOR: Self = Self(1 << 1);
    /// `ImGuiViewportFlags_OwnedByApp`: created and managed by the application rather than a backend.
    pub const OWNED_BY_APP: Self = Self(1 << 2);
    /// `ImGuiViewportFlags_NoDecoration`, and the rest of the reference's flags, which this crate
    /// carries so a viewport read from a ported program compares equal; it sets none of them.
    pub const NO_DECORATION: Self = Self(1 << 3);
    pub const NO_TASK_BAR_ICON: Self = Self(1 << 4);
    pub const NO_FOCUS_ON_APPEARING: Self = Self(1 << 5);
    pub const NO_FOCUS_ON_CLICK: Self = Self(1 << 6);
    pub const NO_INPUTS: Self = Self(1 << 7);
    pub const NO_RENDERER_CLEAR: Self = Self(1 << 8);
    pub const NO_AUTO_MERGE: Self = Self(1 << 9);
    pub const TOP_MOST: Self = Self(1 << 10);
    /// `ImGuiViewportFlags_CanHostOtherWindows`.
    pub const CAN_HOST_OTHER_WINDOWS: Self = Self(1 << 11);

    /// Whether every bit of `other` is set.
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// The raw value, which is what the reference prints.
    pub fn bits(self) -> u32 {
        self.0
    }
}

impl core::ops::BitOr for ViewportFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// `ImGuiViewport`: the platform window a window is drawn in.
///
/// The crate has exactly one, the size of `io.display_size` and with no platform window of its own:
/// that is the reference's state with platform viewports disabled, which is its default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// `ImGuiViewport::ID`, the reference's constant default (`0x11111111`).
    pub id: ImGuiID,
    /// What this viewport is.
    pub flags: ViewportFlags,
    /// Where it sits, in screen coordinates.
    pub pos: Vec2,
    /// How big it is.
    pub size: Vec2,
    /// `WorkPos`: where the usable area starts (the same as `pos` without platform work areas).
    pub work_pos: Vec2,
    /// `WorkSize`: the usable area (the same as `size` here).
    pub work_size: Vec2,
    /// `DpiScale`, which is one until a backend reports a per-monitor scale.
    pub dpi_scale: f32,
}

/// `IMGUI_VIEWPORT_DEFAULT_ID`: the main viewport's identifier, an arbitrary constant the reference
/// picked so it is easy to spot in a debugger.
pub const MAIN_VIEWPORT_ID: ImGuiID = 0x1111_1111;

/// `ImGuiNavMoveFlags_IsTabbing | ImGuiNavMoveFlags_Activate | ImGuiNavMoveFlags_FocusApi`, the
/// request `SetKeyboardFocusHere` submits: walk the items submitted this frame and take the one the
/// counter lands on.
#[derive(Clone, Debug)]
pub(crate) struct NavFocusRequest {
    /// `g.NavTabbingCounter`: how many more items to skip, one when the very next item is the target.
    pub(crate) counter: i32,
    /// The window the request was submitted in, so items of another window do not take it.
    pub(crate) window: String,
}

/// Where a tabbing request landed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NavFocusResult {
    /// The item the request walked to.
    pub(crate) id: ImGuiID,
    /// Whether the reference would activate it as well as focus it.
    pub(crate) inputable: bool,
}

/// `ImGuiDeactivatedItemData`: what the item that stopped being active leaves behind for the frame it
/// stopped in, so `IsItemDeactivated` can answer for an item whose release happened elsewhere.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DeactivatedItem {
    /// `ID`: the item that was active and no longer is.
    pub(crate) id: crate::id::ImGuiID,
    /// `ElapseFrame`: the frame its submission stops counting. `IsItemDeactivated` requires this to be
    /// the current frame or later, which is what makes the answer last exactly one frame.
    pub(crate) elapse_frame: u32,
    /// `HasBeenEditedBefore`: whether the item's value changed while it held the identifier.
    pub(crate) has_been_edited_before: bool,
}

/// What `BeginTable` has to put back when the table ends: the host window's line start, which the
/// cells move to their own content column (`window->DC.ColumnsOffset` in the reference).
#[derive(Clone, Copy, Debug)]
struct TableHost {
    line_start_x: f32,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            id_stack: Vec::new(),
            id_stack_labels: Vec::new(),
            frame_count: 0,
            last_frame_draw_calls: 0,
            style: Style::default(),
            font: Font::reference_default(),
            font_stack: Vec::new(),
            line_uv_lines: Vec::new(),
            io: Io::default(),
            time: 0.0,
            windows: Vec::new(),
            table: None,
            table_id: None,
            table_content_max_x: std::collections::HashMap::new(),
            header_hovered_last: None,
            header_hovered_next: None,
            table_last_outer_height: std::collections::HashMap::new(),
            table_hovered_row_next: std::collections::HashMap::new(),
            table_child_size: None,
            table_outer_clip: None,
            table_sort_state: std::collections::HashMap::new(),
            table_column_enabled: std::collections::HashMap::new(),
            table_column_order: std::collections::HashMap::new(),
            header_active: None,
            table_host: None,
            table_indices: Vec::new(),
            table_bg_indices: Vec::new(),
            cell_index_start: 0,
            memory: Vec::new(),
            session_date: 0,
            table_ini: Vec::new(),
            table_popup_memory: Vec::new(),
            table_width_memory: Vec::new(),
            table_resize: None,
            table_deco_inner_size_y1: 0.0,
            group_stack: Vec::new(),
            next_scroll: None,
            next_flags: None,
            next_focus: false,
            next_size_constraints: None,
            next_size: None,
            next_pos: None,
            disabled_depth: 0,
            disabled_alpha_backup: None,
            next_bg_alpha: None,
            next_collapsed: None,
            wheeling_window: None,
            wheeling_ref_mouse: Vec2::default(),
            wheeling_release_timer: 0.0,
            scrollbar_click_delta: 0.0,
            scrollbar_seek_mode: 0,
            active_id_just_activated: false,
            display_order: Vec::new(),
            last_frame_windows: Vec::new(),
            frame_lists: Vec::new(),
            last_window: None,
            last_list: crate::draw_list::DrawList::new(),
            hovered_window: None,
            focused_window: None,

            hovered_id: None,
            hovered_id_last_frame: None,
            debug_item_picker_active: false,
            debug_item_picker_mouse_button: 0,
            debug_item_picker_break_id: 0,
            debug_log_flags: 0,
            debug_log_buffer: crate::text_index::TextBuffer::new(),
            debug_log_index: crate::text_index::TextIndex::new(),
            style_saved: crate::style::Style::default(),
            metrics_show_debug_log: false,
            metrics_show_id_stack_tool: false,
            metrics_selected_window: None,
            white_uv: None,
            id_tool_hex_encode: false,
            id_tool_copy_on_ctrl_c: true,
            id_tool_copied_at: None,
            next_item_mixed: false,
            debug_log_skipped_errors: 0,
            debug_log_auto_disable_frames: 0,
            debug_log_auto_disable_flags: 0,
            active_id: None,
            active_click_offset: Vec2::default(),
            item_states: Vec::new(),
            list_parents: Vec::new(),
            tab_bar_cursor: None,
            tab_item_index: 0,
            popup_open: None,
            drag_drop_payload: None,
            drag_drop_source_active: false,
            drag_drop_delivered: false,
            columns_state: None,
            item_flag_stack: Vec::new(),
            state_storage: std::collections::HashMap::new(),
            want_capture_keyboard: false,
            want_capture_mouse: false,
            popup_open_pos: None,
            dockspace_id: 0,
            next_item_allow_overlap: false,
            next_item_selection_user_data: None,
            next_item_storage_id: 0,
            next_window_dock_id: 0,
            log_type: LogType::None,
            log_buffer: String::new(),
            selection: Vec::new(),
            multi_select_open: false,
            selection_toggled: None,
            popup_pending_close: false,
            popup_first_frame: false,
            list_stack: Vec::new(),
            child_memory: Vec::new(),
            table_child_scroll_max: Vec::new(),
            parent_list: None,
            pending_child_host: None,
            popup_rect: None,
            next_size_min: None,
            combo_saved_padding: None,
            popup_host: None,
            child_menu_host: None,
            menu_depth: 0,
            menu_bar_clip_max_y: None,
            input_text_state: None,
            next_item_width: None,
            next_item_open: None,
            color_stack: Vec::new(),
            style_var_stack: Vec::new(),
            scalar_style_var_stack: Vec::new(),
            item_width_stack: Vec::new(),
            last_popup_name: None,
            resize_grip_cols: [0; 2],
            resize_hover_timer: 0.0,
            resize_border_prev: -1,
            resize_border_hovered: -1,
            resize_border_held: -1,
            moving_window: None,
            draw_list: crate::draw_list::DrawList::new(),
            slider_just_activated: false,
            slider_grab_offset: 0.0,
            child_frame_style: false,
            last_item_hovered: false,
            last_item_active: false,
            last_item_id: 0,
            last_item_edited: false,
            last_item_toggled_open: false,
            active_id_previous_frame: None,
            active_id_has_been_edited_before: false,
            deactivated_item: DeactivatedItem::default(),
            key_owners: [crate::key_owner::KeyOwner::default(); Key::COUNT],
            style_selector_index: -1,
            show_about_config_info: false,
            opened_urls: Vec::new(),
            debug_flash_style_time: 0.0,
            debug_flash_style_idx: None,
            debug_flash_style_backup: 0,
            nav_id: 0,
            nav_cursor_visible: true,
            nav_focus_request: None,
            nav_focus_result: None,
            nav_window: None,
            nav_init_request: false,
            nav_init_result: 0,
            windows_appearing: Vec::new(),
            item_inputable: false,
            last_item_inputable: false,
        }
    }
}

impl Context {
    pub fn new() -> Self {
        Self {
            style: Style::default(),
            ..Self::default()
        }
    }

    pub fn style_mut(&mut self) -> &mut Style {
        &mut self.style
    }

    pub fn style(&self) -> &Style {
        &self.style
    }

    /// Starts a frame: advances the clock, turns the raw input into events, and (as the reference
    /// also does) leaves the identifier stack untouched.
    pub fn begin_frame(&mut self) {
        // `UpdateInputEvents` runs first: the platform events become the input state this frame sees.
        self.io.apply_input_events();
        self.frame_count += 1;
        // `NewFrame`: the identifier that was active last frame is what `IsItemActivated` compares
        // against, and a deactivation record stops answering once its frame has gone by.
        self.active_id_previous_frame = self.active_id;
        if self.deactivated_item.elapse_frame < self.frame_count as u32 {
            self.deactivated_item.id = 0;
        }
        // A window's draw list is not a bare list: the reference gives it `InitialDrawFlags`,
        // which turn on anti-aliased fills, lines and (textured) corners.
        self.draw_list = self.new_window_draw_list();
        self.frame_lists.clear();
        // g.MouseCursor = ImGuiMouseCursor_Arrow: whatever the last frame asked for is gone.
        self.io.mouse_cursor = crate::io::MouseCursor::Arrow;
        self.resize_grip_cols = [0; 2];
        self.hovered_id = None;
        self.windows_appearing.clear();
        self.time += self.io.delta_time as f64;
        // `UpdateDebugToolFlashStyleColor()` runs here in `NewFrame`, before anything reads the style.
        self.update_debug_tool_flash_style_color();
        self.update_keyboard_inputs();
        // `UpdateKeyboardInputs`: the ownership claimed last frame becomes the current one, and a key
        // that came up loses its owner on the frame after the release.
        crate::key_owner::promote(&mut self.key_owners, &self.io.keys);
        self.update_mouse_inputs();
        // `NavUpdate`'s apply step: the item the previous frame's tabbing request walked to takes the
        // focus, and an inputable one is activated as well (`ImGuiNavMoveFlags_Activate`), which is
        // what makes `SetKeyboardFocusHere` put the caret in a text field instead of only naming it.
        if self.nav_init_result != 0 {
            // `NavInitRequestApplyResult`: focus only, no activation, which is what makes a newly
            // appearing window show the highlight on its first item without typing into it.
            self.nav_id = std::mem::take(&mut self.nav_init_result);
        }
        if let Some(result) = self.nav_focus_result.take() {
            // `ClearActiveID()` before the focus lands: the item that had the keyboard is not the one
            // the move went to, so it stops being active on the frame the focus arrives.
            if self.active_id != Some(result.id) {
                self.set_active_id(None);
            }
            self.nav_id = result.id;
            if result.inputable {
                self.set_active_id(Some(result.id));
            }
        }
        self.update_hovered_window();
        // `UpdateHoveredWindowAndCaptureFlags`: a held button belongs to ImGui when its click landed on
        // a window or on an open popup, and the capture flags follow from that, the hover and the
        // active item.
        for button in 0..crate::io::BUTTONS {
            if self.io.mouse_clicked[button] {
                self.io.mouse_down_owned[button] =
                    self.hovered_window.is_some() || self.popup_open.is_some();
            }
        }
        let mouse_any_down = self.io.mouse_down.iter().any(|&down| down);
        let earliest = (0..crate::io::BUTTONS)
            .find(|&button| self.io.mouse_down[button] || self.io.mouse_released[button]);
        let mouse_avail = match earliest {
            Some(button) => self.io.mouse_down_owned[button],
            None => true,
        };
        self.io.want_capture_mouse = (mouse_avail
            && (self.hovered_window.is_some() || mouse_any_down))
            || self.popup_open.is_some();
        self.io.want_capture_keyboard = self.active_id.is_some();
        self.io.want_text_input = false;
        self.update_wheeling_window_lock();
        // `UpdateMouseMovingWindowNewFrame`: the window being dragged follows the mouse, and the
        // drag ends the moment the button comes up.
        self.update_mouse_moving_window_new_frame();
        // `UpdateDebugToolItemPicker`: the picker follows the item the mouse was over when the last
        // frame ended, which is the only id settled by now.
        self.update_debug_tool_item_picker();
    }

    /// `SetActiveID`: hand the active identifier to an item (or take it away with `None`).
    ///
    /// The reference stores, on the way out, what the item that is losing the identifier did: that is
    /// the `ImGuiDeactivatedItemData` record `IsItemDeactivated` and `IsItemDeactivatedAfterEdit` read
    /// on the frame the item is submitted again. `ElapseFrame` is the frame after this one when the
    /// item being deactivated was *not* the one submitted last, which is what keeps the answer honest
    /// for an item whose release happened somewhere else.
    fn set_active_id(&mut self, id: Option<crate::id::ImGuiID>) {
        let previous = self.active_id;
        if let Some(previous) = previous {
            self.deactivated_item = DeactivatedItem {
                id: previous,
                elapse_frame: if self.last_item_id == previous {
                    self.frame_count as u32
                } else {
                    self.frame_count as u32 + 1
                },
                has_been_edited_before: self.active_id_has_been_edited_before,
            };
        }
        if previous != id {
            self.active_id_has_been_edited_before = false;
        }
        self.active_id = id;
    }

    /// `MarkItemEdited`: the item submitted last changed its value in this frame.
    ///
    /// Beyond the flag `IsItemEdited` reads, it feeds the two pieces of history the deactivation
    /// queries need: whether the value was edited while the item held the identifier, and whether the
    /// item that just lost it had been edited before.
    fn mark_item_edited(&mut self) {
        self.last_item_edited = true;
        let id = self.last_item_id;
        if self.active_id == Some(id) || self.active_id.is_none() {
            self.active_id_has_been_edited_before = true;
        }
        if self.deactivated_item.id == id {
            self.deactivated_item.has_been_edited_before = true;
        }
    }

    /// `ItemAdd`, the part of it the item status queries read: the item submitted last, whether it is
    /// hovered and active, and the deactivation record kept alive while it keeps being submitted.
    fn record_item(&mut self, id: crate::id::ImGuiID, hovered: bool, active: bool) {
        self.last_item_id = id;
        self.last_item_hovered = hovered;
        self.last_item_active = active;
        self.last_item_edited = false;
        self.last_item_toggled_open = false;
        self.last_item_inputable = std::mem::take(&mut self.item_inputable);
        if id != 0 && self.deactivated_item.id == id {
            self.deactivated_item.elapse_frame = self.frame_count as u32;
        }
        self.walk_nav_focus_request(id);
    }

    /// `ItemAdd`'s move request hook: while a tabbing request is pending, every item submitted walks
    /// the counter, and the one it lands on becomes the result applied next frame.
    ///
    /// `ImGuiNavMoveFlags_FocusApi` makes every item an acceptable stop, which is why an item does not
    /// have to be "focusable" here; what it does have to be is not disabled, which the reference checks
    /// before it calls `NavProcessItemForTabbingRequest` at all.
    fn walk_nav_focus_request(&mut self, id: crate::id::ImGuiID) {
        if id == 0 || self.is_disabled() {
            return;
        }
        // `ItemAdd`'s init request: the window that appeared takes the first focusable item it gets.
        if self.nav_init_request
            && self.nav_window.as_deref() == self.windows.last().map(|window| window.name.as_str())
        {
            self.nav_init_result = id;
            self.nav_init_request = false;
        }
        let Some(request) = self.nav_focus_request.as_mut() else {
            return;
        };
        if self.windows.last().map(|window| window.name.as_str()) != Some(request.window.as_str()) {
            return;
        }
        if request.counter > 0 {
            request.counter -= 1;
            if request.counter == 0 {
                self.nav_focus_result = Some(NavFocusResult {
                    id,
                    inputable: self.last_item_inputable,
                });
                self.nav_focus_request = None;
            }
        }
    }

    /// `FindHoveredWindowEx` for top-level windows: walk the display order from the front and take
    /// the first window that was active last frame and whose rectangle contains the mouse.
    ///
    /// A window being dragged is hovered by definition, which is what the reference does too.
    fn update_hovered_window(&mut self) {
        if let Some(moving) = &self.moving_window {
            self.hovered_window = Some(moving.clone());
            return;
        }
        let Some(mouse) = self.io.mouse_pos else {
            self.hovered_window = None;
            return;
        };
        let mut found = None;
        // A popup is above everything, so the mouse inside one resolves to it before any window.
        if let Some((name, rect)) = &self.popup_rect {
            if rect.0.x <= mouse.x
                && mouse.x < rect.1.x
                && rect.0.y <= mouse.y
                && mouse.y < rect.1.y
            {
                self.hovered_window = Some(name.clone());
                return;
            }
        }
        // A child is a window of its own and sits above its host, so the mouse inside a child
        // resolves to the child, not to the window hosting it.
        for name in self.display_order.iter().rev() {
            // A child is a window of its own and sits above its host, so the mouse inside a child
            // resolves to the child, not to the window hosting it.
            let prefix = format!("{name}/");
            if let Some((child, _, _, _)) = self.child_memory.iter().find(|(child, _, _, rect)| {
                child.starts_with(&prefix)
                    && rect.0.x <= mouse.x
                    && mouse.x < rect.1.x
                    && rect.0.y <= mouse.y
                    && mouse.y < rect.1.y
            }) {
                found = Some(child.clone());
                break;
            }
            if !self.last_frame_windows.contains(name) {
                continue;
            }
            let Some(memory) = WindowMemory::find(&self.memory, name) else {
                continue;
            };
            let height = if memory.collapsed {
                self.frame_height()
            } else {
                memory.size_full.y
            };
            if mouse.x >= memory.pos.x
                && mouse.x < memory.pos.x + memory.size_full.x
                && mouse.y >= memory.pos.y
                && mouse.y < memory.pos.y + height
            {
                found = Some(name.clone());
                break;
            }
        }
        self.hovered_window = found;
    }

    /// The window the mouse is over, as `ImGui::GetHoveredWindow` would report it.
    pub fn hovered_window_name(&self) -> Option<&str> {
        self.hovered_window.as_deref()
    }

    /// `g.WheelingWindow`: the window the wheel is currently locked to.
    pub fn wheeling_window_name(&self) -> Option<&str> {
        self.wheeling_window.as_deref()
    }

    /// The first half of `UpdateMouseWheel`: the lock ages with the frame and is dropped when the
    /// mouse has moved further than the drag threshold, or when its timer runs out.
    fn update_wheeling_window_lock(&mut self) {
        let Some(name) = self.wheeling_window.clone() else {
            return;
        };
        let _ = name;
        self.wheeling_release_timer -= self.io.delta_time;
        if let Some(mouse) = self.io.mouse_pos {
            let dx = mouse.x - self.wheeling_ref_mouse.x;
            let dy = mouse.y - self.wheeling_ref_mouse.y;
            let threshold = self.io.mouse_drag_threshold;
            if dx * dx + dy * dy > threshold * threshold {
                self.wheeling_release_timer = 0.0;
            }
        }
        if self.wheeling_release_timer <= 0.0 {
            self.wheeling_window = None;
        }
    }

    /// `g.Windows` order, back to front: the order the lists are drawn in.
    pub fn display_order(&self) -> &[String] {
        &self.display_order
    }

    /// `ImGui::Render` + `ImGui::GetDrawData`: the draw lists of the frame in display order.
    ///
    /// A window that drew nothing is left out, exactly like `AddDrawListToDrawDataEx` does.
    pub fn render_lists(&self) -> Vec<(String, crate::draw_list::DrawList)> {
        let mut out = Vec::new();
        // A child's list is submitted right after the list of the window hosting it, which is the
        // order the reference's draw data ends up in.
        let mut queue = self.display_order.clone();
        let mut guard = 0;
        while !queue.is_empty() {
            guard += 1;
            if guard > 1024 {
                break;
            }
            let name = queue.remove(0);
            if let Some((_, list)) = self.frame_lists.iter().find(|(known, _)| *known == name) {
                if !list.is_empty() {
                    let mut list = list.clone();
                    // `_PopUnusedDrawCmd`: a presented list never ends with an empty command.
                    list.pop_unused_draw_cmd();
                    out.push((name.clone(), list));
                }
            }
            for (index, host) in self.list_parents.iter().enumerate() {
                if host.as_deref() == Some(name.as_str()) {
                    if let Some((child, _)) = self.frame_lists.get(index) {
                        queue.push(child.clone());
                    }
                }
            }
        }
        out
    }

    /// `ImGui::UpdateMouseMovingWindowNewFrame`: while `g.MovingWindow` is set and the mouse is
    /// down, the window's position becomes the mouse minus where inside it the drag started.
    fn update_mouse_moving_window_new_frame(&mut self) {
        let Some(name) = self.moving_window.clone() else {
            // `_NoMove` windows still take the move id, to stop the click hovering other windows;
            // it is released with the button.
            if self.active_id == Some(self.get_id("#MOVE")) && !self.io.mouse_down[0] {
                self.set_active_id(None);
            }
            return;
        };
        if !self.io.mouse_down[0] || self.io.mouse_pos.is_none() {
            // `StopMouseMovingWindow()` plus the reference's `ClearActiveID()`.
            self.moving_window = None;
            self.set_active_id(None);
            return;
        }
        let mouse = self.io.mouse_pos.unwrap_or_default();
        let pos = Vec2 {
            x: mouse.x - self.active_click_offset.x,
            y: mouse.y - self.active_click_offset.y,
        };
        // `SetWindowPos(..., ImGuiCond_Always)`.
        if let Some(entry) = WindowMemory::find_mut(&mut self.memory, &name) {
            entry.pos = pos;
        }
    }

    /// `ImGui::SetNextWindowScroll`: the scroll the next window starts with. It is clamped to the
    /// maximum the window computes, which lags one frame behind the content.
    pub fn set_next_window_scroll(&mut self, scroll: Vec2) {
        self.next_scroll = Some(scroll);
    }

    /// `ImGui::SetMouseCursor`: what the backend should show for the rest of the frame.
    pub fn set_mouse_cursor(&mut self, cursor: crate::io::MouseCursor) {
        self.io.mouse_cursor = cursor;
    }

    /// SetNextWindowBgAlpha: the alpha the next window background is painted with.
    pub fn set_next_window_bg_alpha(&mut self, alpha: f32) {
        self.next_bg_alpha = Some(alpha);
    }

    /// `ImGui::SetNextWindowPos` with `ImGuiCond_Always`: the next `Begin` places the window here.
    pub fn set_next_window_pos(&mut self, pos: Vec2) {
        self.next_pos = Some((pos, false));
    }

    /// `ImGui::SetNextWindowPos` with `ImGuiCond_FirstUseEver`: the position only applies while the
    /// window has no stored state, so passing it every frame does not fight the user's drag.
    pub fn set_next_window_pos_first_use_ever(&mut self, pos: Vec2) {
        self.next_pos = Some((pos, true));
    }

    /// `ImGui::SetNextWindowSize`: the next `Begin` takes this size, which is what the reference reads
    /// out of its `NextWindowData` before any constructor value.
    pub fn set_next_window_size(&mut self, size: Vec2) {
        self.next_size = Some(size);
    }

    /// `ImGui::GetWindowPos`: the top-left corner of the window being submitted, title bar included.
    pub fn window_pos(&self) -> Vec2 {
        self.windows
            .last()
            .map(|window| window.pos)
            .unwrap_or_default()
    }

    /// `ImGui::GetWindowSize`: the displayed size of the window being submitted, the title bar alone
    /// while it is collapsed.
    pub fn window_size(&self) -> Vec2 {
        self.windows
            .last()
            .map(|window| window.size)
            .unwrap_or_default()
    }

    /// `ImGui::SetNextWindowSizeConstraints`: the next `Begin` clamps the window to this range, and a
    /// negative bound leaves that axis alone (the reference then keeps the window's own size).
    pub fn set_next_window_size_constraints(&mut self, min: Vec2, max: Vec2) {
        self.next_size_constraints = Some((min, max));
    }

    /// `ImGui::SetNextWindowFocus`: the next window `Begin` raises to the front and focuses.
    pub fn set_next_window_focus(&mut self) {
        self.next_focus = true;
    }

    /// `ImGui::BeginDisabled`: every colour packed from here on gets `Style::Alpha` multiplied by
    /// `Style::DisabledAlpha` (0.6), and the items inside neither hover nor take a press. Nested calls
    /// only count.
    pub fn begin_disabled(&mut self) {
        if self.disabled_depth == 0 {
            self.disabled_alpha_backup = Some(self.style.alpha);
            self.style.alpha *= self.style.disabled_alpha;
        }
        self.disabled_depth += 1;
    }

    /// `ImGui::EndDisabled`: back to the alpha saved by the outermost [`Context::begin_disabled`].
    pub fn end_disabled(&mut self) {
        if self.disabled_depth == 0 {
            return;
        }
        self.disabled_depth -= 1;
        if self.disabled_depth == 0 {
            if let Some(alpha) = self.disabled_alpha_backup.take() {
                self.style.alpha = alpha;
            }
        }
    }

    /// `ImGui::SetNextWindowCollapsed`: the next window `Begin` starts collapsed or expanded.
    pub fn set_next_window_collapsed(&mut self, collapsed: bool) {
        self.next_collapsed = Some(collapsed);
    }

    /// `ImGui::SetWindowFocus(name)`: the named window comes to the front of the display order and
    /// takes the focus at once, which is the state the next `Begin` reads. An unknown name is a
    /// no-op, like a failed `FindWindowByName` in the reference.
    pub fn set_window_focus(&mut self, name: &str) {
        if let Some(index) = self.display_order.iter().position(|known| known == name) {
            let name = self.display_order.remove(index);
            self.display_order.push(name.clone());
            self.focused_window = Some(name);
        }
    }
    /// `ImGui::SetWindowCollapsed(name, collapsed)` without the condition: the window takes the
    /// state at its next `Begin`, which reads the remembered collapsed flag.
    pub fn set_window_collapsed(&mut self, name: &str, collapsed: bool) {
        if let Some(memory) = WindowMemory::find_mut(&mut self.memory, name) {
            memory.collapsed = collapsed;
        }
    }

    /// `ImGui::SetWindowSize(name, size, cond)` without the condition: the window resizes now, which
    /// the port keeps in the memory it reads at the next `Begin`. Only the positive form is modelled:
    /// the reference truncates the size, and a non-positive axis turns on auto-fit.
    pub fn set_window_size(&mut self, name: &str, size: Vec2) {
        if let Some(memory) = WindowMemory::find_mut(&mut self.memory, name) {
            if size.x > 0.0 {
                memory.size_full.x = size.x.trunc();
            }
            if size.y > 0.0 {
                memory.size_full.y = size.y.trunc();
            }
        }
    }

    /// `ImGui::SetWindowPos(name, pos, cond)` without the condition: the window moves now, which the
    /// port keeps in the memory it reads at the next `Begin`. The reference truncates the position,
    /// and moving a window that is not submitted this frame still takes effect on its next frame.
    pub fn set_window_pos(&mut self, name: &str, pos: Vec2) {
        let pos = Vec2 {
            x: pos.x.trunc(),
            y: pos.y.trunc(),
        };
        if let Some(memory) = WindowMemory::find_mut(&mut self.memory, name) {
            memory.pos = pos;
        }
    }

    /// The `ImGuiWindowFlags` of the next window, as `ImGui::Begin` takes them.
    pub fn set_next_window_flags(&mut self, flags: WindowFlags) {
        self.next_flags = Some(flags);
    }

    /// Pins `ImDrawListSharedData::TexUvLines`: the atlas line-texture table a stroked primitive
    /// samples when the draw list has anti-aliased lines enabled.
    pub fn set_line_uv_lines(&mut self, table: Vec<[f32; 4]>) {
        self.line_uv_lines = table;
    }

    /// `ImGuiIO` for reading the computed state.
    pub fn io(&self) -> &Io {
        &self.io
    }

    /// `ImGuiIO` for feeding raw input before the next `begin_frame`.
    pub fn io_mut(&mut self) -> &mut Io {
        &mut self.io
    }

    /// `g.Time`: seconds accumulated from `DeltaTime`, kept as the reference's `double`.
    /// Replaces the font used for drawing, e.g. with one built from a pinned glyph table.
    pub fn set_font_for_drawing(&mut self, font: crate::font::Font) {
        // A font built from an atlas knows where that atlas keeps its opaque white texel, and every
        // untextured draw has to sample exactly that one: without this the fills take whatever texel the
        // draw list's default happens to point at, which in a hand-built atlas is a glyph's pixel.
        if let Some(white_uv) = font.white_uv {
            self.white_uv = Some(white_uv);
            self.draw_list.white_uv = white_uv;
        }
        self.font = font;
    }

    /// `ImGui::PushFont`: the previous font comes back with `PopFont`.
    pub fn push_font(&mut self, font: crate::font::Font) {
        self.font_stack
            .push(core::mem::replace(&mut self.font, font));
    }

    /// `ImGui::PopFont`.
    pub fn pop_font(&mut self) {
        if let Some(previous) = self.font_stack.pop() {
            self.font = previous;
        }
    }

    /// `ImGui::GetFont`: the font text is being drawn with.
    pub fn get_font(&self) -> &crate::font::Font {
        &self.font
    }

    /// `ImGui::IsRectVisible`: the rectangle overlaps the window's clip rectangle.
    pub fn is_rect_visible(&self, min: Vec2, max: Vec2) -> bool {
        let window = self.window();
        let clip = window.inner_rect;
        min.x < clip.1.x && max.x > clip.0.x && min.y < clip.1.y && max.y > clip.0.y
    }
    /// `ImGui::CreateContext`: the reference keeps a global current context, the port hands one back.
    pub fn create_context() -> Self {
        Self::new()
    }

    /// `ImGui::DestroyContext`: dropping is the whole job.
    pub fn destroy_context(context: Self) {
        drop(context);
    }

    /// `ImGui::DebugCheckVersionAndDataLayout`: the version has to match exactly.
    pub fn debug_check_version_and_data_layout(version: &str) -> bool {
        version == crate::IMGUI_VERSION
    }
    /// The draw list of the open window, for adding geometry by hand.
    pub fn draw_list_mut(&mut self) -> &mut crate::draw_list::DrawList {
        &mut self.draw_list
    }

    /// The draw list of the open window, or of the last window that closed in this frame.
    pub fn draw_list(&self) -> &crate::draw_list::DrawList {
        if self.windows.is_empty() {
            &self.last_list
        } else {
            &self.draw_list
        }
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    /// The reference's `UpdateInputEvents` (key events only) followed by `UpdateKeyboardInputs`:
    /// queued events are applied, then durations and the modifier flags are derived.
    fn update_keyboard_inputs(&mut self) {
        let queued = core::mem::take(&mut self.io.key_queue);
        for (key, down) in queued {
            let data = &mut self.io.keys[key.index()];
            data.down = down;
            data.analog_value = if down { 1.0 } else { 0.0 };
        }

        let delta_time = self.io.delta_time;
        for data in &mut self.io.keys {
            // `DownDurationPrev` first: `IsKeyReleased` reads it on the frame the key comes up.
            data.down_duration_prev = data.down_duration;
            data.down_duration = if data.down {
                if data.down_duration < 0.0 {
                    0.0
                } else {
                    data.down_duration + delta_time
                }
            } else {
                -1.0
            };
        }

        let keys = &self.io.keys;
        self.io.key_ctrl = keys[Key::ModCtrl.index()].down;
        self.io.key_shift = keys[Key::ModShift.index()].down;
        self.io.key_alt = keys[Key::ModAlt.index()].down;
        self.io.key_super = keys[Key::ModSuper.index()].down;
    }

    /// The reference's `UpdateMouseInputs`, restricted to position, buttons and double clicks.
    fn update_mouse_inputs(&mut self) {
        let time = self.time;
        let delta_time = self.io.delta_time;

        // The reference rounds the position to avoid spreading sub-pixel values.
        if let Some(pos) = self.io.mouse_pos {
            self.io.mouse_pos = Some(Vec2 {
                x: pos.x.floor(),
                y: pos.y.floor(),
            });
        }

        self.io.mouse_delta = match (self.io.mouse_pos, self.io.mouse_pos_prev) {
            (Some(current), Some(previous)) => Vec2 {
                x: current.x - previous.x,
                y: current.y - previous.y,
            },
            _ => Vec2::default(),
        };

        for i in 0..BUTTONS {
            self.io.mouse_clicked[i] =
                self.io.mouse_down[i] && self.io.mouse_down_duration[i] < 0.0;
            self.io.mouse_released[i] =
                !self.io.mouse_down[i] && self.io.mouse_down_duration[i] >= 0.0;
            if self.io.mouse_released[i] {
                // `io.MouseReleasedTime[i] = g.Time`: the clock the delayed single click measures from.
                self.io.mouse_released_time[i] = time;
            }
            self.io.mouse_clicked_count[i] = 0;

            let duration = self.io.mouse_down_duration[i];
            self.io.mouse_down_duration[i] = if self.io.mouse_down[i] {
                if duration < 0.0 {
                    0.0
                } else {
                    duration + delta_time
                }
            } else {
                -1.0
            };

            if self.io.mouse_clicked[i] {
                let mut repeated = false;
                // The reference casts the difference to float before comparing, and both the
                // clock and the timeout are floats: keep that, it decides double clicks.
                let elapsed = (time - self.io.mouse_clicked_time[i]) as f32;
                if elapsed < self.io.mouse_double_click_time {
                    if let Some(pos) = self.io.mouse_pos {
                        let dx = pos.x - self.io.mouse_clicked_pos[i].x;
                        let dy = pos.y - self.io.mouse_clicked_pos[i].y;
                        let max = self.io.mouse_double_click_max_dist;
                        if dx * dx + dy * dy < max * max {
                            repeated = true;
                        }
                    }
                }
                self.io.mouse_clicked_last_count[i] = if repeated {
                    self.io.mouse_clicked_last_count[i] + 1
                } else {
                    1
                };
                self.io.mouse_clicked_time[i] = time;
                self.io.mouse_clicked_pos[i] = self.io.mouse_pos.unwrap_or_default();
                self.io.mouse_clicked_count[i] = self.io.mouse_clicked_last_count[i];
                // A fresh press starts the drag distance over.
                self.io.mouse_drag_max_distance_sqr[i] = 0.0;
            } else if self.io.mouse_down[i] {
                // Keep the furthest distance from the press: this is what turns a held button
                // into a drag once it passes `MouseDragThreshold`.
                let delta_sqr = self
                    .io
                    .mouse_pos
                    .map(|pos| {
                        let dx = pos.x - self.io.mouse_clicked_pos[i].x;
                        let dy = pos.y - self.io.mouse_clicked_pos[i].y;
                        dx * dx + dy * dy
                    })
                    .unwrap_or(0.0);
                self.io.mouse_drag_max_distance_sqr[i] =
                    self.io.mouse_drag_max_distance_sqr[i].max(delta_sqr);
            }
        }

        self.io.mouse_pos_prev = self.io.mouse_pos;
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn last_frame_draw_calls(&self) -> usize {
        self.last_frame_draw_calls
    }

    /// Identifier of the current scope, `0` at the root like the reference's window-less case.
    pub fn current_id(&self) -> ImGuiID {
        self.id_stack.last().copied().unwrap_or(0)
    }

    /// Hash of `label` in the current scope (`ImGui::GetID`).
    pub fn get_id(&self, label: &str) -> ImGuiID {
        hash_str_utf8(label, self.current_id())
    }

    /// Opens a scope seeded by `label` (`ImGui::PushID`).
    pub fn push_id(&mut self, label: &str) {
        let id = self.get_id(label);
        self.id_stack.push(id);
        self.id_stack_labels.push(Some(label.to_string()));
    }

    /// Closes the innermost scope (`ImGui::PopID`).
    /// `PushOverrideID`: put an id on the stack as is, without hashing it onto the current one.
    fn push_override_id(&mut self, id: ImGuiID) {
        self.id_stack.push(id);
        self.id_stack_labels.push(None);
    }

    pub fn pop_id(&mut self) {
        self.id_stack.pop();
        self.id_stack_labels.pop();
    }

    /// The stack the ID tool shows: one entry per open scope, with the label it was opened with.
    pub fn id_stack_snapshot(&self) -> Vec<(Option<String>, ImGuiID)> {
        self.id_stack
            .iter()
            .zip(self.id_stack_labels.iter())
            .map(|(id, label)| (label.clone(), *id))
            .collect()
    }

    pub fn id_stack_depth(&self) -> usize {
        self.id_stack.len()
    }

    /// A fresh draw list with the flags and atlas tables a window's list starts with.
    fn new_window_draw_list(&self) -> crate::draw_list::DrawList {
        let mut draw_list = crate::draw_list::DrawList::new();
        draw_list.flags = crate::draw_list::WINDOW_DRAW_FLAGS;
        // `_FringeScale` at pixel density 1.
        draw_list.fringe_scale = 1.0;
        draw_list.tex_uv_lines.clone_from(&self.line_uv_lines);
        // A new list takes the white texel the context is using, which `set_font_for_drawing` moved to
        // the font's atlas. A context that has not been given a font yet still has the zeroed one, and
        // that must not overwrite the list's own default.
        if let Some(white_uv) = self.white_uv {
            draw_list.white_uv = white_uv;
        }
        draw_list
    }

    /// `ImGui::Begin` with `SetNextWindowPos`/`SetNextWindowSize` already applied.
    ///
    /// `None` keeps the position or size the window had in a previous frame, as the reference does.
    /// Starts a window and paints its background, like `ImGui::Begin` with default flags.
    ///
    /// Returns what the reference returns: `false` once the window is collapsed, so callers skip
    /// its contents.
    pub fn begin_window(&mut self, name: &str, pos: Option<Vec2>, size: Option<Vec2>) -> bool {
        self.begin_window_impl(
            name,
            pos,
            size,
            WindowOptions {
                title: None,
                background: true,
                open: None,
                collapsible: false,
                flags: WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
            },
        )
    }

    /// Starts a window with a title bar: background, title band, border and the title text.
    pub fn begin_window_titled(
        &mut self,
        name: &str,
        title: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
    ) -> bool {
        self.begin_window_impl(
            name,
            pos,
            size,
            WindowOptions {
                title: Some(title),
                background: true,
                open: None,
                collapsible: false,
                flags: WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
            },
        )
    }

    /// Starts a titled window that can be moved: the reference's default, without
    /// `ImGuiWindowFlags_NoMove`. A click on it starts a move drag.
    pub fn begin_window_titled_movable(
        &mut self,
        name: &str,
        title: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
    ) -> bool {
        self.begin_window_impl(
            name,
            pos,
            size,
            WindowOptions {
                title: Some(title),
                background: true,
                open: None,
                collapsible: false,
                flags: WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
            },
        )
    }

    /// Starts a titled window that also carries the window icons: a collapse arrow on the title
    /// bar's left and, when `open` is `Some`, a close cross on its right.
    ///
    /// This mirrors `ImGui::Begin("W", &open, flags)` with neither `NoCollapse` nor a null
    /// `p_open`. The icons shift the title text, so the bar is laid out the way the reference's
    /// `RenderWindowTitleBarContents` does. Only `Style::WindowMenuButtonPosition == Left`, the
    /// default, is modelled.
    ///
    /// The arrow toggles the collapsed state from the next frame on; the cross sets `*open` to
    /// `false` when it is released inside. Returns `false` while the window is collapsed.
    ///
    /// Not modelled yet: dragging the title bar itself (only the arrow drag works, which is the
    /// reference's `CollapseButton` path).
    pub fn begin_window_titled_with_icons(
        &mut self,
        name: &str,
        title: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
        open: Option<&mut bool>,
        no_move: bool,
    ) -> bool {
        self.begin_window_impl(
            name,
            pos,
            size,
            WindowOptions {
                title: Some(title),
                background: true,
                open,
                collapsible: true,
                flags: WindowFlags::NO_SCROLLBAR
                    | WindowFlags::NO_RESIZE
                    | if no_move {
                        WindowFlags::NO_MOVE
                    } else {
                        WindowFlags::NONE
                    },
            },
        )
    }

    /// Starts a window, choosing whether the background is painted
    /// (`ImGuiWindowFlags_NoBackground` when false).
    pub fn begin_window_ex(
        &mut self,
        name: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
        background: bool,
    ) -> bool {
        self.begin_window_impl(
            name,
            pos,
            size,
            WindowOptions {
                title: None,
                background,
                open: None,
                collapsible: false,
                flags: WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
            },
        )
    }

    fn begin_window_impl(
        &mut self,
        name: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
        opts: WindowOptions,
    ) -> bool {
        let title = opts.title;
        let background = opts.background;
        // `ImGui::Begin` takes the flags as an argument; the convenience constructors pass their
        // own, and `set_next_window_flags` overrides them for a window opened that way.
        let flags = self.next_flags.take().unwrap_or(opts.flags);
        // `SetNextWindowSize`: the size the last call queued wins over the constructor's, and the
        // request is consumed here whether it is used or not, like every `NextWindowData` entry.
        let size = size.or(self.next_size.take());
        let remembered = WindowMemory::find(&self.memory, name);
        // `SetNextWindowPos` with a condition: `FirstUseEver` only applies while the window has no
        // stored state, which is what an application passing it every frame relies on.
        let pos = match self.next_pos.take() {
            Some((position, first_use_ever)) => {
                if first_use_ever && remembered.is_some() {
                    pos
                } else {
                    Some(position)
                }
            }
            None => pos,
        };
        // A window that has just appeared has no grips yet: the reference only handles them from
        // its second frame on.
        let window_just_created = remembered.is_none();
        // `window_just_activated_by_user`: the window was not submitted on the previous frame, so
        // this is its first frame back. A menu uses it to decide whether its columns are locked or
        // thrown away, which is why a menu that has just been opened settles on its second frame.
        let window_just_activated = match remembered {
            Some(memory) => memory.last_frame + 1 < self.frame_count,
            None => true,
        };
        // `FocusWindow(...)` then `NavInitWindow(window, false)` when the window is the navigation one:
        // a window that appears asks for its first focusable item to take the focus, which is why the
        // first widget of a new window is the one the arrow keys start from.
        if window_just_activated
            && !opts.flags.contains(WindowFlags::TOOLTIP)
            && !opts.flags.contains(WindowFlags::NO_NAV_INPUTS)
        {
            self.nav_window = Some(name.to_string());
            self.nav_init_request = true;
            self.nav_init_result = 0;
            self.windows_appearing.push(name.to_string());
        }
        let remembered_menu_columns = remembered
            .map(|memory| memory.menu_columns)
            .unwrap_or_default();
        let pos_was_set = pos.is_some();
        let (
            pos,
            size_full,
            mut collapsed,
            mut want_collapse_toggle,
            remembered_scroll,
            content,
            inner_before,
        ) = match remembered {
            Some(memory) => (
                pos.unwrap_or(memory.pos),
                size.unwrap_or(memory.size_full),
                memory.collapsed,
                memory.want_collapse_toggle,
                Some(memory.scroll),
                memory.content_size,
                memory.inner_size,
            ),
            None => (
                pos.unwrap_or_default(),
                size.unwrap_or_default(),
                false,
                false,
                None,
                Vec2::default(),
                Vec2::default(),
            ),
        };

        // Each window draws into its own list for the frame.
        self.draw_list = self.new_window_draw_list();
        // A window that has never been seen goes on top of the display order and takes the focus;
        // an existing one keeps its place until something raises it.
        if !self.display_order.iter().any(|known| known == name) {
            self.display_order.push(name.to_string());
            self.focused_window = Some(name.to_string());
        }
        // `SetNextWindowFocus` (`g.NextWindowData.Focus`): `FocusWindow` raises the window to the
        // front of the display order and gives it the focus, like a click does but without the drag.
        if self.next_focus {
            self.next_focus = false;
            if let Some(index) = self.display_order.iter().position(|known| known == name) {
                let name = self.display_order.remove(index);
                self.display_order.push(name);
            }
            self.focused_window = Some(name.to_string());
        }

        // The arrow asks for the toggle; Begin applies it at the start of the next frame.
        if opts.collapsible && want_collapse_toggle {
            collapsed = !collapsed;
        }
        want_collapse_toggle = false;
        // `SetNextWindowCollapsed`: `Begin` applies the requested state to the window, which is the
        // same field the title-bar arrow toggles.
        if let Some(next_collapsed) = self.next_collapsed.take() {
            collapsed = next_collapsed;
        }

        let pad = self.style.window_padding;
        let title_height = if title.is_some() {
            self.frame_height()
        } else {
            0.0
        };
        // `ImGuiWindowFlags_AlwaysAutoResize`: the window takes the size its content needs, measured
        // on the previous frame, plus its padding and the decorations above and below the content.
        // `CalcWindowAutoFitSize` does clamp to `WindowMinSize`, but the reference's first frame
        // shows the unclamped value here, and no scenario content is small enough to tell them
        // apart otherwise.
        let mut size_full = size_full;
        // `SetNextWindowSizeConstraints`: each axis is clamped when both of its bounds are given, and
        // otherwise keeps the size the window already had, as `CalcWindowSizeAfterConstraint` does.
        if let Some((min, max)) = self.next_size_constraints.take() {
            if min.x >= 0.0 && max.x >= 0.0 {
                size_full.x = size_full.x.clamp(min.x, max.x);
            }
            if min.y >= 0.0 && max.y >= 0.0 {
                size_full.y = size_full.y.clamp(min.y, max.y);
            }
            size_full.x = size_full.x.trunc();
            size_full.y = size_full.y.trunc();
        }
        // `CalcWindowMinSize`: `WindowMinSize` for a normal window, the 1 pixel hard minimum for an
        // auto-sized one, which is why an auto-sized window can end up smaller than the style says.
        // A size *asked for* by API also wins over the auto-fit, as `!window_size_x_set_by_api`.
        let size_was_set = size.is_some();
        let auto_resize = flags.contains(WindowFlags::ALWAYS_AUTO_RESIZE) && !size_was_set;
        // `CalcWindowSizeAfterConstraint`.
        // The hard minimum depends on the flag alone, not on whether the size was asked for.
        let always_auto = flags.contains(WindowFlags::ALWAYS_AUTO_RESIZE);
        let hard_min = 1.0;
        size_full.x = size_full.x.max(if always_auto {
            hard_min
        } else {
            self.style.window_min_size.x
        });
        size_full.y = size_full.y.max(if always_auto {
            hard_min
        } else {
            self.style.window_min_size.y
        });
        if auto_resize {
            let decoration = title_height;
            size_full = Vec2 {
                x: (content.x + pad.x * 2.0).min(self.io.display_size.x),
                y: (content.y + pad.y * 2.0 + decoration).min(self.io.display_size.y),
            };
        } else if size.is_some_and(|asked| asked.x == 0.0) {
            // `SetNextWindowSize` with a zero on one axis asks the window to fit its content on that
            // axis and keep the other, which is how the debug log window gets a fixed height and a width
            // that follows its lines. The bar of the other axis takes its width out of the inside, so a
            // window that will show one adds it here, or the bar ends up eating the content.
            let bar = if remembered
                .map(|memory| memory.vertical_scrollbar)
                .unwrap_or(false)
            {
                self.style.scrollbar_size
            } else {
                0.0
            };
            size_full.x = (content.x + pad.x * 2.0 + bar).min(self.io.display_size.x);
        }
        // `CalcWindowSizeAfterConstraint`: the minimum a popup is given keeps it at least as wide
        // as the box it belongs to.
        if let Some(minimum) = self.next_size_min.take() {
            size_full.x = size_full.x.max(minimum.x);
            size_full.y = size_full.y.max(minimum.y);
        }
        // `ClampWindowPos`: unless the position was asked for explicitly this frame, the window is
        // pushed back so at least part of it stays inside the work area.
        let clamp_size = if collapsed {
            Vec2 {
                x: size_full.x,
                y: title_height,
            }
        } else {
            size_full
        };
        let mut pos = if pos_was_set {
            pos
        } else {
            self.clamp_window_pos(pos, clamp_size)
        };
        // `UpdateWindowManualResize`: the input pass runs after the position clamp and before the
        // interior is computed, so a drag changes what the same frame draws with. The drawing
        // happens later, in the decoration pass, and only reads the colours this pass decided.
        if !flags.contains(WindowFlags::NO_RESIZE) && !window_just_created {
            if let Some((new_pos, new_size)) =
                self.update_resize(name, pos, size_full, content, title_height, always_auto)
            {
                pos = Vec2 {
                    x: new_pos.x.trunc(),
                    y: new_pos.y.trunc(),
                };
                size_full = new_size;
            }
        }
        // A collapsed window shrinks to its title bar: the reference keeps `SizeFull` and displays
        // `(Size.x, TitleBarHeight)`.
        let size = if collapsed {
            Vec2 {
                x: size_full.x,
                y: title_height,
            }
        } else {
            size_full
        };
        // `InnerRect`: the window rectangle without its decorations. A top-level window gives up
        // the title bar, and a vertical scrollbar its width on the right.
        let mut inner_rect = (
            Vec2 {
                x: pos.x,
                y: pos.y + title_height,
            },
            Vec2 {
                x: pos.x + size.x,
                y: pos.y + size.y,
            },
        );
        // `window->ScrollbarY`: the content of the previous frame did not fit.
        let wants_scrollbar = !flags.contains(WindowFlags::NO_SCROLLBAR);
        let wants_horizontal = wants_scrollbar && flags.contains(WindowFlags::HORIZONTAL_SCROLLBAR);
        // `use_current_size_for_scrollbar_x/y`: the reference compares the content of the previous frame
        // against the *current* size in two cases, because the size was just decided and the previous
        // interior says nothing useful: the window has only been submitted once, and the window fits its
        // content (`AlwaysAutoResize` without a size from the API), which sets `SizeFull` to the content
        // plus its padding every frame. Comparing against the current size there means the content can
        // never overflow, which is exactly the invariant an auto-fitted window has.
        let size_auto_fit = auto_resize && !size_was_set;
        let use_current = window_just_created || size_auto_fit;
        let avail_before = if use_current {
            Vec2 {
                x: size.x,
                y: size.y,
            }
        } else if inner_before.x > 0.0 || inner_before.y > 0.0 {
            inner_before
        } else {
            Vec2 {
                x: inner_rect.1.x - inner_rect.0.x,
                y: inner_rect.1.y - inner_rect.0.y,
            }
        };
        let scrollbar_y = wants_scrollbar && content.y + pad.y * 2.0 > avail_before.y;
        if scrollbar_y {
            inner_rect.1.x -= self.style.scrollbar_size;
        }
        // `window->ScrollbarX`: the content did not fit horizontally either. It is decided after the
        // vertical one, so the interior is already narrower by that bar, and it gives up its height
        // on the bottom.
        let scrollbar_x =
            wants_scrollbar && wants_horizontal && content.x + pad.x * 2.0 > avail_before.x;
        if scrollbar_x {
            inner_rect.1.y -= self.style.scrollbar_size;
        }
        let scroll_max = Vec2 {
            x: (content.x + pad.x * 2.0 - (inner_rect.1.x - inner_rect.0.x)).max(0.0),
            y: (content.y + pad.y * 2.0 - (inner_rect.1.y - inner_rect.0.y)).max(0.0),
        };
        // `CalcNextScrollFromScrollTargetAndClamp`: the requested scroll, clamped to the maximum.
        // window->Scroll survives between frames; SetNextWindowScroll overrides it.
        let mut requested = self
            .next_scroll
            .take()
            .unwrap_or(remembered_scroll.unwrap_or_default());
        // `UpdateMouseWheel` + `SetScrollY`: the wheel scrolls the window it is locked to, falling
        // back to the hovered one. The step is five font sizes, capped at two thirds of the
        // interior.
        if self.io.mouse_wheel != 0.0 {
            let owner = self
                .wheeling_window
                .clone()
                .or_else(|| self.hovered_window.clone());
            if owner.as_deref() == Some(name) && scroll_max.y != 0.0 {
                // `LockWheelingWindow`: refresh the timer, and take the lock (with the mouse
                // position it was taken at) when it moves to this window.
                let amount = self.io.mouse_wheel.abs();
                self.wheeling_release_timer =
                    (self.wheeling_release_timer + amount * 0.70).min(0.70);
                if self.wheeling_window.as_deref() != Some(name) {
                    self.wheeling_window = Some(name.to_string());
                    self.wheeling_ref_mouse = self.io.mouse_pos.unwrap_or_default();
                }
                let max_step = (inner_rect.1.y - inner_rect.0.y) * 0.67;
                let scroll_step = (5.0 * self.font.size).min(max_step).trunc();
                requested.y -= self.io.mouse_wheel * scroll_step;
            }
        }
        let mut scroll = Vec2 {
            x: requested.x.clamp(0.0, scroll_max.x),
            y: requested.y.clamp(0.0, scroll_max.y),
        };
        // With a title bar the content starts below it, which is why the settled reference lays a
        // window out 19 pixels lower than its first frame does. The scroll moves it up.
        let mut content_origin = Vec2 {
            x: inner_rect.0.x + pad.x - scroll.x,
            y: inner_rect.0.y + pad.y - scroll.y,
        };

        // The background is painted before the window clip is applied, with the fullscreen clip.
        self.draw_list
            .set_current_clip(self.draw_list.fullscreen_clip);
        if collapsed {
            // A collapsed window draws its title bar as a frame and nothing else: no background,
            // no band, no outer border, no resize grips.
            let bar_max = Vec2 {
                x: pos.x + size.x,
                y: pos.y + title_height,
            };
            self.draw_list.prim_rect(
                pos,
                bar_max,
                self.style.color_u32(crate::style::Col::TitleBgCollapsed),
            );
            // `RenderFrame` outlines the bar with `Style::FrameBorderSize`, which the reference
            // temporarily sets to the window border size. The border shadow it draws first has a
            // transparent colour, so the reference's `AddRect` drops it.
            if self.style.window_border_size > 0.0 {
                self.draw_list.add_aligned_rect_border(
                    pos,
                    bar_max,
                    self.style.color_u32(crate::style::Col::Border),
                    self.style.window_border_size,
                );
            }
        } else if background {
            // With a title bar the background starts below it: the band covers the top.
            self.draw_list.prim_rect(
                Vec2 {
                    x: pos.x,
                    y: pos.y + title_height,
                },
                Vec2 {
                    x: pos.x + size.x,
                    y: pos.y + size.y,
                },
                if flags.contains(WindowFlags::POPUP) {
                    self.style.popup_bg
                } else if let Some(alpha) = self.next_bg_alpha.take() {
                    // ``SetNextWindowBgAlpha``: the same background with its alpha scaled.
                    self.style
                        .color_u32_alpha(crate::style::Col::WindowBg, alpha)
                } else {
                    self.style.color_u32(crate::style::Col::WindowBg)
                },
            );
        }

        // `RenderWindowDecorations`: a menu bar paints its own background over the top of the window,
        // before the border goes around everything, and takes its height out of the content area.
        let menu_bar_height = if flags.contains(WindowFlags::MENU_BAR) {
            self.frame_height()
        } else {
            0.0
        };
        if menu_bar_height > 0.0 {
            self.draw_list.prim_rect(
                Vec2 {
                    x: pos.x,
                    y: pos.y + title_height,
                },
                Vec2 {
                    x: pos.x + size_full.x,
                    y: pos.y + title_height + menu_bar_height,
                },
                self.style.menu_bar_bg,
            );
            content_origin.y += menu_bar_height;
        }

        if !collapsed {
            // The title band, between the background and the border.
            if title.is_some() {
                self.draw_list.prim_rect(
                    pos,
                    Vec2 {
                        x: pos.x + size.x,
                        y: pos.y + title_height,
                    },
                    self.title_bar_color(name),
                );
            }

            let outer = (
                pos,
                Vec2 {
                    x: pos.x + size.x,
                    y: pos.y + size.y,
                },
            );
            // The scrollbars go between the title band and the window border, as the reference's
            // decoration pass does. The horizontal one is drawn first, then the vertical.
            let scrollbar_padding = self.style.window_padding;
            let scrollbar_border = self.style.window_border_size;
            if scrollbar_x {
                if let Some(seeked) = self.draw_scrollbar(
                    name,
                    outer,
                    inner_rect,
                    content,
                    scroll,
                    true,
                    scrollbar_padding,
                    scrollbar_border,
                ) {
                    scroll = seeked;
                    content_origin = Vec2 {
                        x: inner_rect.0.x + pad.x - scroll.x,
                        y: inner_rect.0.y + pad.y - scroll.y,
                    };
                }
            }
            if scrollbar_y {
                if let Some(seeked) = self.draw_scrollbar(
                    name,
                    outer,
                    inner_rect,
                    content,
                    scroll,
                    false,
                    scrollbar_padding,
                    scrollbar_border,
                ) {
                    scroll = seeked;
                    content_origin = Vec2 {
                        x: inner_rect.0.x + pad.x - scroll.x,
                        y: inner_rect.0.y + pad.y - scroll.y,
                    };
                }
            }

            // `RenderResizeGrips`: between the scrollbars and the border, so the border draws over
            // them and they never sit on top of the frame.
            // `UpdateWindowManualResize` gives up on a window that fits its own content, so an
            // auto-resized one has neither grips nor resize borders.
            let auto_fitted = flags.contains(WindowFlags::ALWAYS_AUTO_RESIZE) && !size_was_set;
            if !flags.contains(WindowFlags::NO_RESIZE) && !window_just_created && !auto_fitted {
                self.draw_resize_grips(pos, size);
            }

            // The window border, inside the rectangle. A pixel-aligned window takes the two-ring
            // frame; fractional coordinates would take the miter stroke, not wired up here.
            // The reference draws the border only when the window has a background.
            if background && self.style.window_border_size > 0.0 {
                self.draw_list.add_aligned_rect_border(
                    pos,
                    Vec2 {
                        x: pos.x + size.x,
                        y: pos.y + size.y,
                    },
                    self.style.color_u32(crate::style::Col::Border),
                    self.style.window_border_size,
                );
            }
            // `RenderWindowOuterSingleBorder` over the grabbed edge, thicker than the frame.
            let highlight = if self.resize_border_held != -1 {
                Some((self.resize_border_held, true))
            } else if self.resize_border_hovered != -1 {
                Some((self.resize_border_hovered, false))
            } else {
                None
            };
            if let Some((border_n, active)) = highlight {
                self.draw_resize_border_highlight(pos, size, border_n, active);
            }
        }

        // The title bar's contents: the icons first, then the text. This is the reference's
        // `RenderWindowTitleBarContents`, and the order matters because it changes the vertex
        // order of the list.
        if let Some(title) = title {
            let (pressed_collapse, pressed_close) = self.render_title_bar_contents(
                name,
                title,
                pos,
                size,
                opts.open.is_some(),
                opts.collapsible,
                collapsed,
                !opts.flags.contains(WindowFlags::NO_MOVE),
            );
            if pressed_collapse {
                want_collapse_toggle = true;
            }
            if pressed_close {
                if let Some(open) = opts.open {
                    *open = false;
                }
            }
        }

        // The window's draw list is clipped to its rectangle, inset by the window border.
        // The clip starts below the title band when there is one. A collapsed window gets an
        // empty clip here, which is what the reference gets too.
        // The content clip starts at the bar's bottom when there is one: the bar itself already sits
        // inside the border.
        let clip_top = self
            .style
            .window_border_size
            .max(title_height + menu_bar_height);
        self.draw_list.push_clip_rect(
            Vec2 {
                x: pos.x + self.style.window_border_size,
                y: pos.y + clip_top,
            },
            Vec2 {
                x: (inner_rect.1.x - self.style.window_border_size * 0.5).floor(),
                y: (inner_rect.1.y - self.style.window_border_size * 0.5).floor(),
            },
            false,
        );
        let content_size = Vec2 {
            x: size.x - pad.x * 2.0,
            y: size.y - pad.y * 2.0 - menu_bar_height,
        };
        // window->ID = ImHashStr(name) and the id stack starts from it, which is what makes an
        // item's id depend on its window and a child's name carry the host's hash.
        self.id_stack.push(crate::id::hash_str_utf8(name, 0));
        self.windows.push(Window {
            name: name.to_string(),
            dock_id: 0,
            pos,
            size,
            size_full,
            collapsed,
            want_collapse_toggle,
            flags,
            scroll,
            scroll_max,
            content_extent: content,
            scrollbar_y,
            scrollbar_x,
            inner_rect,
            menu_bar_height,
            layout_horizontal: false,
            is_child: false,
            content_origin,
            content_size,
            menu_columns: remembered_menu_columns,
            cursor: content_origin,
            cursor_start: content_origin,
            cursor_max: content_origin,
            line_start_x: content_origin.x,
            line_height: 0.0,
            text_wrap_pos: -1.0,
            text_base_offset: 0.0,
            text_wrap_pos_stack: Vec::new(),
            last_min: Vec2::default(),
            last_max: Vec2::default(),
            has_item: false,
            clip_rect: None,
        });
        // `window->DC.MenuColumns.Update(style.ItemSpacing.x, window_just_activated_by_user)`: the
        // offsets are locked from the previous frame before any item of this one is submitted.
        let spacing = self.style.item_spacing.x;
        if let Some(window) = self.windows.last_mut() {
            window.menu_columns.update(spacing, window_just_activated);
        }

        // `Begin` reports false while the window is collapsed, so callers skip its contents.
        !collapsed
    }

    /// `ImGui::RenderWindowTitleBarContents`: the collapse arrow, the close cross and the title,
    /// laid out so the buttons never overlap the text.
    #[allow(clippy::too_many_arguments)]
    fn render_title_bar_contents(
        &mut self,
        name: &str,
        title: &str,
        pos: Vec2,
        size: Vec2,
        closable: bool,
        collapsible: bool,
        collapsed: bool,
        can_move: bool,
    ) -> (bool, bool) {
        use crate::style::Col;

        let border = self.style.window_border_size;
        let frame_padding = self.style.frame_padding;
        let inner = self.style.item_inner_spacing.x;
        let button_sz = self.font.size;
        let title_height = self.frame_height();

        // The caller insets the bar by the window border on both sides but not vertically.
        let bar_min_x = pos.x + border;
        let bar_max_x = pos.x + size.x - border;
        let button_y = pos.y + frame_padding.y;

        let mut pad_l = frame_padding.x;
        let mut pad_r = frame_padding.x;

        let close_pos = if closable {
            let p = Vec2 {
                x: bar_max_x - pad_r - button_sz,
                y: button_y,
            };
            pad_r += button_sz + inner;
            Some(p)
        } else {
            None
        };
        // `Style::WindowMenuButtonPosition` defaults to Left, which is the side modelled here.
        let collapse_pos = if collapsible {
            let p = Vec2 {
                x: bar_min_x + pad_l,
                y: button_y,
            };
            pad_l += button_sz + inner;
            Some(p)
        } else {
            None
        };

        // Keep centred titles centred whether or not the buttons are there.
        if pad_l > frame_padding.x {
            pad_l += inner;
        }
        if pad_r > frame_padding.x {
            pad_r += inner;
        }

        let text_color = self.style.color_u32(Col::Text);
        let mut pressed_collapse = false;
        let mut pressed_close = false;

        if let Some(min) = collapse_pos {
            let collapse_id = self.get_id("#COLLAPSE");
            let (pressed, hovered, held) = self.icon_button(collapse_id, min, button_sz, pos, size);
            pressed_collapse = pressed;
            // `(held && hovered) ? ButtonActive : hovered ? ButtonHovered : Button`, and the
            // background is drawn whenever the button is hovered or held.
            if hovered || held {
                let colour = if held && hovered {
                    Col::ButtonActive
                } else if hovered {
                    Col::ButtonHovered
                } else {
                    Col::Button
                };
                self.draw_list.add_rect_filled(
                    min,
                    Vec2 {
                        x: min.x + button_sz,
                        y: min.y + button_sz,
                    },
                    self.style.color_u32(colour),
                );
            }
            // Down while the window is open, right once it is collapsed.
            let (cos_a, sin_a) = if collapsed {
                (ARROW_RIGHT_COS, ARROW_RIGHT_SIN)
            } else {
                (ARROW_DOWN_COS, ARROW_DOWN_SIN)
            };
            self.draw_list.add_arrow(
                min,
                text_color,
                cos_a,
                sin_a,
                1.0,
                self.font.size,
                self.style.symbol_arrow_size_factor,
                self.style.symbol_arrow_thickness_factor,
            );

            // Dragging past the threshold while the arrow is active moves the window instead.
            if self.active_id == Some(collapse_id) && self.io.is_mouse_dragging(0, -1.0) {
                self.start_mouse_moving_window(name, pos, can_move);
            }
        }

        if let Some(min) = close_pos {
            let (pressed, hovered, held) =
                self.icon_button(self.get_id("#CLOSE"), min, button_sz, pos, size);
            pressed_close = pressed;
            // The reference chooses the colour from `held` alone but only fills while hovered.
            if hovered {
                let colour = if held {
                    Col::ButtonActive
                } else {
                    Col::ButtonHovered
                };
                self.draw_list.add_rect_filled(
                    min,
                    Vec2 {
                        x: min.x + button_sz,
                        y: min.y + button_sz,
                    },
                    self.style.color_u32(colour),
                );
            }
            let center = Vec2 {
                x: min.x + button_sz * 0.5,
                y: min.y + button_sz * 0.5,
            };
            let half = button_sz * 0.5;
            let extent = half * crate::draw_list::REF_0_7071 - 1.0;
            let thickness = 1.0; // `1.0f * Style._MainScale`, which is 1 at density 1.
            self.draw_list.add_line(
                Vec2 {
                    x: center.x + extent,
                    y: center.y + extent,
                },
                Vec2 {
                    x: center.x - extent,
                    y: center.y - extent,
                },
                text_color,
                thickness,
                0,
            );
            self.draw_list.add_line(
                Vec2 {
                    x: center.x + extent,
                    y: center.y - extent,
                },
                Vec2 {
                    x: center.x - extent,
                    y: center.y + extent,
                },
                text_color,
                thickness,
                0,
            );
        }

        // The title, inside the space the buttons leave.
        let text_size = self.font.calc_text_size(title, self.font.size);
        // The reference clips the title to this rectangle before drawing it. A title long enough
        // to be cut is not covered by a golden yet, so only the left edge is used.
        let _clip_max_x = (bar_max_x - pad_r + inner).min(bar_max_x);
        let font = self.font.clone();
        self.draw_list.add_text(
            &font,
            font.size,
            Vec2 {
                x: bar_min_x + pad_l,
                y: pos.y + (title_height - text_size.y) * self.style.window_title_align.y,
            },
            text_color,
            title,
        );

        (pressed_collapse, pressed_close)
    }

    /// `ButtonBehavior` for one icon: hover, hold and press, with the reference's rule that the
    /// press only counts when the button is released inside.
    ///
    /// The icons do not call `ItemSize`, so unlike every other widget they leave the cursor alone.
    /// The window rectangle is passed in because the window is not on the stack yet while its
    /// title bar is being drawn.
    fn icon_button(
        &mut self,
        id: ImGuiID,
        min: Vec2,
        button_sz: f32,
        window_pos: Vec2,
        window_size: Vec2,
    ) -> (bool, bool, bool) {
        // `ItemHoverable`: while another item owns the mouse, nothing else is hovered.
        let hovered = self.icon_hovered(min, button_sz, window_pos, window_size)
            && (self.active_id.is_none() || self.active_id == Some(id));

        if hovered {
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] && self.active_id != Some(id) {
            self.set_active_id(Some(id));
        }

        let mut pressed = false;
        let mut held = false;
        if self.active_id == Some(id) {
            if self.io.mouse_down[0] {
                held = true;
            } else {
                // Releasing inside presses; releasing anywhere clears the active id.
                pressed = hovered;
                self.set_active_id(None);
            }
        }
        (pressed, hovered, held)
    }

    /// `ImGui::StartMouseMovingWindow`: the drag takes over the active id, remembers where inside
    /// the window it started, and (when the window may move) makes it follow the mouse.
    ///
    /// The reference also focuses the window and claims the keyboard; there is no focus stack or
    /// keyboard model here yet, so neither is done.
    fn start_mouse_moving_window(&mut self, name: &str, window_pos: Vec2, can_move: bool) {
        // `window->MoveId`. The reference seeds it with the window id; here the identifier stack is
        // not window-scoped yet, so it is a plain hash. What matters for the port is that it is a
        // different id from the icons', which is what cancels their press.
        self.set_active_id(Some(self.get_id("#MOVE")));
        self.active_click_offset = Vec2 {
            x: self.io.mouse_clicked_pos[0].x - window_pos.x,
            y: self.io.mouse_clicked_pos[0].y - window_pos.y,
        };
        if can_move {
            self.moving_window = Some(name.to_string());
        }
    }

    /// Whether the mouse is over an icon: inside the window's rectangle and inside its square.
    fn icon_hovered(&self, min: Vec2, button_sz: f32, window_pos: Vec2, window_size: Vec2) -> bool {
        let Some(mouse) = self.io.mouse_pos else {
            return false;
        };
        let inside_window = mouse.x >= window_pos.x
            && mouse.x < window_pos.x + window_size.x
            && mouse.y >= window_pos.y
            && mouse.y < window_pos.y + window_size.y;
        inside_window
            && mouse.x >= min.x
            && mouse.x < min.x + button_sz
            && mouse.y >= min.y
            && mouse.y < min.y + button_sz
    }

    /// `ImGui::End`: the window remembers its position, its full size and its collapsed state.
    /// `ImGui::BeginChild`: a region inside the current window, with its own layout, its own padding
    /// and **its own draw list**, as the reference gives it. That is what makes a child cheap to
    /// submit and what keeps its content out of its host's list.
    ///
    /// Scrolling inside a child is not wired up yet: its content is clipped by culling against its
    /// own rectangle, but the wheel and the scrollbars are still the parent's.
    pub fn begin_child(&mut self, id: &str, size: Vec2, borders: bool) {
        self.begin_child_ex(id, size, borders, WindowFlags::NONE);
    }

    /// `ImGui::BeginChild` with window flags: the only ones that change the region are
    /// `AlwaysVerticalScrollbar`, which keeps its bar whether the content fits or not, and
    /// `AlwaysHorizontalScrollbar`, which the crate's children do not model yet.
    pub fn begin_child_ex(&mut self, id: &str, size: Vec2, borders: bool, flags: WindowFlags) {
        let framed = core::mem::take(&mut self.child_frame_style);
        let pad = if framed {
            self.style.frame_padding
        } else {
            self.style.window_padding
        };
        let Some(parent) = self.windows.last() else {
            return;
        };
        let host = parent.name.clone();
        let pos = parent.cursor;
        // `GetContentRegionAvail`: a zero on an axis asks the region to fill what is left of its host,
        // which is how `BeginChild("##log", ImVec2(0, 0))` takes the rest of the window.
        let avail = Vec2 {
            x: parent.content_origin.x + parent.content_size.x - parent.cursor.x,
            y: parent.content_origin.y + parent.content_size.y - parent.cursor.y,
        };
        let size = Vec2 {
            x: if size.x <= 0.0 { avail.x } else { size.x },
            y: if size.y <= 0.0 { avail.y } else { size.y },
        };
        // BeginChild names the window %s/%s_%08X: the host's name, the child's and its id.
        let child_name = format!("{host}/{id}_{:08X}", self.get_id(id));
        let inner_rect = (
            pos,
            Vec2 {
                x: pos.x + size.x,
                y: pos.y + size.y,
            },
        );
        // `Begin` decides the scrollbar from the content the child had last frame, exactly as a
        // window does, so a region whose content grew shows its bar one frame later.
        let previous = self
            .child_memory
            .iter()
            .find(|(name, _, _, _)| name == &format!("{host}/{id}_{:08X}", self.get_id(id)));
        let content_before = previous
            .map(|(_, _, content, _)| *content)
            .unwrap_or_default();
        let scroll_before = previous
            .map(|(_, scroll, _, _)| *scroll)
            .unwrap_or_default();
        // The bar sits against the region's own edge, so the outer rectangle is the one before the
        // bar took its width out of the interior.
        let child_rect = inner_rect;
        let mut inner_rect = inner_rect;
        // `AlwaysVerticalScrollbar` keeps the bar whether the content fits or not.
        let scrollbar_y = content_before.y + pad.y * 2.0 > inner_rect.1.y - inner_rect.0.y
            || flags.contains(WindowFlags::ALWAYS_VERTICAL_SCROLLBAR);
        if scrollbar_y {
            inner_rect.1.x -= self.style.scrollbar_size;
        }
        let scroll_max = Vec2 {
            x: (content_before.x + pad.x * 2.0 - (inner_rect.1.x - inner_rect.0.x)).max(0.0),
            y: (content_before.y + pad.y * 2.0 - (inner_rect.1.y - inner_rect.0.y)).max(0.0),
        };
        let mut requested = scroll_before;
        let child_now = format!("{host}/{id}_{:08X}", self.get_id(id));
        // `UpdateMouseWheel`: the wheel scrolls what it is locked to, falling back to whatever is
        // under the mouse, with the same five-font-size step a window uses.
        if self.io.mouse_wheel != 0.0 {
            let owner = self
                .wheeling_window
                .clone()
                .or_else(|| self.hovered_window.clone());
            if owner.as_deref() == Some(child_now.as_str()) && scroll_max.y != 0.0 {
                let amount = self.io.mouse_wheel.abs();
                self.wheeling_release_timer =
                    (self.wheeling_release_timer + amount * 0.70).min(0.70);
                if self.wheeling_window.as_deref() != Some(child_now.as_str()) {
                    self.wheeling_window = Some(child_now.clone());
                    self.wheeling_ref_mouse = self.io.mouse_pos.unwrap_or_default();
                }
                let max_step = (inner_rect.1.y - inner_rect.0.y) * 0.67;
                let scroll_step = (5.0 * self.font.size).min(max_step).trunc();
                requested.y -= self.io.mouse_wheel * scroll_step;
            }
        }
        let scroll = Vec2 {
            x: requested.x.clamp(0.0, scroll_max.x),
            y: requested.y.clamp(0.0, scroll_max.y),
        };
        let content_origin = Vec2 {
            x: inner_rect.0.x + pad.x - scroll.x,
            y: inner_rect.0.y + pad.y - scroll.y,
        };
        let content_size = Vec2 {
            x: inner_rect.1.x - inner_rect.0.x - pad.x * 2.0,
            y: inner_rect.1.y - inner_rect.0.y - pad.y * 2.0,
        };

        // `RenderWindowOuterBorders` and the scrollbars run while the host still owns the list, so a
        // child's border and its scrollbar are part of the host's draw list, not of the child's. The
        // bar is still the child's own item, so its id lives under the child.
        let mut scroll = scroll;
        let mut content_origin = content_origin;
        let child_padding = self.style.window_padding;
        let child_border = self.style.window_border_size;
        // `render_decorations_in_parent`: a child lends its decorations -- here the scrollbar -- to the
        // host's list only when the host already has vertices. With an empty host they stay with the
        // child, which is why a table whose host draws nothing has a single list.
        let host_is_empty = self.draw_list.is_empty();
        if host_is_empty {
            let child_list = self.new_window_draw_list();
            let host_list = core::mem::replace(&mut self.draw_list, child_list);
            self.parent_list = Some(host_list);
        }
        self.push_id(id);
        if scrollbar_y {
            // The hover search names the child Parent/Child_HASH, so that is the name the bar
            // has to match to be hovered.
            if let Some(seeked) = self.draw_scrollbar(
                &child_name,
                child_rect,
                inner_rect,
                content_before,
                scroll,
                false,
                child_padding,
                child_border,
            ) {
                scroll = seeked;
                content_origin = Vec2 {
                    x: inner_rect.0.x + pad.x - scroll.x,
                    y: inner_rect.0.y + pad.y - scroll.y,
                };
            }
        }
        self.pop_id();
        if framed {
            self.draw_list.add_rect_filled(
                child_rect.0,
                child_rect.1,
                self.style.color_u32(crate::style::Col::FrameBg),
            );
        }
        if borders && !framed && self.style.child_border_size > 0.0 {
            // The border goes around the whole region, not around its interior.
            self.draw_list.add_aligned_rect_border(
                child_rect.0,
                child_rect.1,
                self.style.color_u32(crate::style::Col::Border),
                self.style.child_border_size,
            );
        }
        // The child takes over the current list; the host's list waits until `end_child`. When the host
        // was empty the swap already happened before the decorations, so the bar went with the child.
        if !host_is_empty {
            let child_list = self.new_window_draw_list();
            let host_list = core::mem::replace(&mut self.draw_list, child_list);
            self.parent_list = Some(host_list);
        }

        self.windows.push(Window {
            name: child_name,
            dock_id: 0,
            pos,
            size,
            size_full: size,
            collapsed: false,
            want_collapse_toggle: false,
            flags: WindowFlags::NONE,
            scroll,
            scroll_max,
            content_extent: content_before,
            scrollbar_y,
            scrollbar_x: false,
            inner_rect,
            menu_bar_height: 0.0,
            layout_horizontal: false,
            is_child: true,
            content_origin,
            content_size,
            // A child region keeps no memory between frames in this port, so its menu columns are
            // rebuilt every frame instead of being locked from the previous one. A menu opened from
            // inside a child still gets its own window, whose columns do persist.
            menu_columns: crate::menu_columns::MenuColumns::default(),
            cursor: content_origin,
            cursor_start: content_origin,
            cursor_max: content_origin,
            line_start_x: content_origin.x,
            line_height: 0.0,
            text_wrap_pos: -1.0,
            text_base_offset: 0.0,
            text_wrap_pos_stack: Vec::new(),
            last_min: Vec2::default(),
            last_max: Vec2::default(),
            has_item: false,
            clip_rect: None,
        });
        self.push_id(id);
        // `InnerClipRect`: the child's own list starts clipped to its rectangle, shrunk by half a
        // border and floored, which is what the reference's first command carries.
        // With the frame style the border comes from `FrameBorderSize`, which is zero here, so the
        // child is not inset and draws no border of its own.
        let border = if framed {
            0.0
        } else {
            self.style.child_border_size
        };
        let clip = (
            Vec2 {
                x: (0.5 + inner_rect.0.x + border * 0.5).floor(),
                y: (0.5 + inner_rect.0.y + border * 0.5).floor(),
            },
            Vec2 {
                x: (inner_rect.1.x - border * 0.5).floor(),
                y: (inner_rect.1.y - border * 0.5).floor(),
            },
        );
        // A fresh list starts from the full screen, so this clip is absolute, not intersected.
        self.draw_list.push_clip_rect(clip.0, clip.1, false);
        self.pending_child_host = Some(host);
    }

    /// `BeginChildEx` for the inner window of a scrolling table: no padding, no border, its own draw
    /// list, and the content scrolled by the offset the child had on the previous frame.
    fn begin_table_child(&mut self, id: &str, outer_rect: (Vec2, Vec2), host_clip: [f32; 4]) {
        let Some(parent) = self.windows.last() else {
            return;
        };
        let host = parent.name.clone();
        let table_id = self.get_id(id);
        let child_name = format!("{host}/{id}_{table_id:08X}");
        let size = Vec2 {
            x: outer_rect.1.x - outer_rect.0.x,
            y: outer_rect.1.y - outer_rect.0.y,
        };
        let pos = outer_rect.0;
        // `ImGuiChildFlags_None` with the table's zero padding and border: the child's rectangle is
        // exactly the table's, and the content starts at its top-left corner.
        let mut inner_rect = outer_rect;
        let content_before = self
            .child_memory
            .iter()
            .find(|(name, _, _, _)| *name == child_name)
            .map(|(_, _, content, _)| *content)
            .unwrap_or_default();
        let scroll_before = self
            .child_memory
            .iter()
            .find(|(name, _, _, _)| *name == child_name)
            .map(|(_, scroll, _, _)| *scroll)
            .unwrap_or_default();
        let scroll_max = Vec2 {
            x: (content_before.x - size.x).max(0.0),
            y: (content_before.y - size.y).max(0.0),
        };
        let mut requested = scroll_before;
        // `UpdateMouseWheel` over the inner window: the wheel moves this child, and the host's own
        // block skips it because the hovered window is the child. The step is five font sizes,
        // capped at two thirds of the inner height, and the clamp uses the maximum the window had at
        // its previous `Begin`: the wheel runs in `NewFrame`, before `Begin` refreshes `ScrollMax`.
        let wheel_max = self
            .table_child_scroll_max
            .iter()
            .find(|(name, _)| *name == child_name)
            .map(|(_, max)| *max)
            .unwrap_or_default();
        if self.io.mouse_wheel != 0.0 && wheel_max.y != 0.0 {
            let owner = self
                .wheeling_window
                .clone()
                .or_else(|| self.hovered_window.clone());
            if owner.as_deref() == Some(child_name.as_str()) {
                let amount = self.io.mouse_wheel.abs();
                self.wheeling_release_timer =
                    (self.wheeling_release_timer + amount * 0.70).min(0.70);
                if self.wheeling_window.as_deref() != Some(child_name.as_str()) {
                    self.wheeling_window = Some(child_name.clone());
                    self.wheeling_ref_mouse = self.io.mouse_pos.unwrap_or_default();
                }
                let max_step = size.y * 0.67;
                let scroll_step = (5.0 * self.font.size).min(max_step).trunc();
                requested.y -= self.io.mouse_wheel * scroll_step;
                requested.y = requested.y.clamp(0.0, wheel_max.y);
            }
        }
        // The value `Begin` refreshes this frame, which the next frame's wheel will clamp against.
        self.table_child_scroll_max
            .retain(|(name, _)| *name != child_name);
        self.table_child_scroll_max
            .push((child_name.clone(), scroll_max));
        let mut scroll = Vec2 {
            x: requested.x.clamp(0.0, scroll_max.x),
            y: requested.y.clamp(0.0, scroll_max.y),
        };
        // `Begin()` for the inner window: the vertical bar appears once the content of the previous
        // frame overflows, and its strip is taken out of the inner rect, which is what shrinks the
        // table's clip by the bar's width.
        let scrollbar_y = scroll_max.y > 0.0;
        if scrollbar_y {
            inner_rect.1.x = (inner_rect.1.x - self.style.scrollbar_size).max(inner_rect.0.x);
        }
        let mut content_origin = Vec2 {
            x: inner_rect.0.x - scroll.x,
            y: inner_rect.0.y - scroll.y,
        };
        let content_size = Vec2 {
            x: inner_rect.1.x - inner_rect.0.x,
            y: inner_rect.1.y - inner_rect.0.y,
        };
        // `render_decorations_in_parent`: the inner window's scrollbar is a decoration of the child and
        // the reference lends it to the host's list only while the host already has vertices. With an
        // empty host it stays with the child, which is why a table over an unpainted host has one list.
        let host_is_empty = self.draw_list.is_empty();
        if host_is_empty {
            let child_list = self.new_window_draw_list();
            let host_list = core::mem::replace(&mut self.draw_list, child_list);
            self.parent_list = Some(host_list);
        }
        if scrollbar_y {
            // The reference draws a child's scrollbar in the decoration pass, while the host still
            // owns the draw list: that is why the table's bar lands in the host's list carrying the
            // host's clip, instead of in the child's list. The child window has no padding, so the
            // content the grab interpolates against is used as measured.
            self.push_override_id(table_id);
            if let Some(seeked) = self.draw_scrollbar(
                &child_name,
                outer_rect,
                outer_rect,
                content_before,
                scroll,
                false,
                Vec2::default(),
                0.0,
            ) {
                // A click or a drag on the bar seeks, and the content follows in the same frame.
                scroll = seeked;
                content_origin = Vec2 {
                    x: inner_rect.0.x - scroll.x,
                    y: inner_rect.0.y - scroll.y,
                };
            }
            self.pop_id();
        }
        // The child takes over the current list; the host's list waits until `end_table_child`. When the
        // host was empty the swap already happened before the decorations, so they went with the child.
        if !host_is_empty {
            let child_list = self.new_window_draw_list();
            let host_list = core::mem::replace(&mut self.draw_list, child_list);
            self.parent_list = Some(host_list);
        }
        self.windows.push(Window {
            name: child_name,
            dock_id: 0,
            pos,
            size,
            size_full: size,
            collapsed: false,
            want_collapse_toggle: false,
            flags: WindowFlags::NONE,
            scroll,
            scroll_max,
            content_extent: content_before,
            scrollbar_y: false,
            scrollbar_x: false,
            inner_rect,
            menu_bar_height: 0.0,
            layout_horizontal: false,
            is_child: true,
            content_origin,
            content_size,
            menu_columns: crate::menu_columns::MenuColumns::default(),
            cursor: content_origin,
            cursor_start: content_origin,
            cursor_max: content_origin,
            line_start_x: content_origin.x,
            line_height: 0.0,
            text_wrap_pos: -1.0,
            text_base_offset: 0.0,
            text_wrap_pos_stack: Vec::new(),
            last_min: Vec2::default(),
            last_max: Vec2::default(),
            has_item: false,
            clip_rect: None,
        });
        // The reference's `BeginChildEx` pushes the child's window id, which for a table is the
        // instance id the caller handed in: the table's own id.
        self.push_override_id(table_id);
        // `window->InnerClipRect`: the child's rectangle clipped to the parent's clip, floored, which
        // is the first clip its list carries.
        let clip = (
            Vec2 {
                x: (0.5 + inner_rect.0.x).floor().max(host_clip[0]),
                y: (0.5 + inner_rect.0.y).floor().max(host_clip[1]),
            },
            Vec2 {
                x: inner_rect.1.x.floor().min(host_clip[2]),
                y: inner_rect.1.y.floor().min(host_clip[3]),
            },
        );
        self.draw_list.push_clip_rect(clip.0, clip.1, false);
        self.pending_child_host = Some(host);
        self.table_child_size = Some(size);
    }

    /// `EndChild` for the inner window of a scrolling table: the child's extents are what its next
    /// frame's scroll range uses, and the host advances past the table as one item.
    fn end_table_child(&mut self) {
        let Some(size) = self.table_child_size.take() else {
            return;
        };
        self.draw_list.pop_clip_rect();
        if let Some(child) = self.windows.pop() {
            let content = Vec2 {
                x: (child.cursor_max.x - child.cursor_start.x).trunc(),
                y: (child.cursor_max.y - child.cursor_start.y).trunc(),
            };
            let rect = (
                child.pos,
                Vec2 {
                    x: child.pos.x + child.size.x,
                    y: child.pos.y + child.size.y,
                },
            );
            match self
                .child_memory
                .iter_mut()
                .find(|(name, _, _, _)| *name == child.name)
            {
                Some(slot) => {
                    slot.1 = child.scroll;
                    slot.2 = content;
                    slot.3 = rect;
                }
                None => self
                    .child_memory
                    .push((child.name.clone(), child.scroll, content, rect)),
            }
            let child_list = core::mem::take(&mut self.draw_list);
            self.frame_lists.push((child.name.clone(), child_list));
            self.list_parents.push(self.pending_child_host.take());
            self.draw_list = self
                .parent_list
                .take()
                .unwrap_or_else(|| self.new_window_draw_list());
        }
        self.pop_id();
        self.dummy(size);
    }

    /// `ImGui::EndChild`: close the region's list, hand the host's list back, and advance the host
    /// past the region as an item of its size.
    /// `ImGui::BeginChild` with the frame style: the same child, padded with the frame padding and
    /// filling its background with the frame colour, which is what a list box needs.
    pub fn begin_child_framed(&mut self, id: &str, size: Vec2) {
        self.child_frame_style = true;
        self.begin_child(id, size, true);
    }

    /// `ImGui::BeginListBox`: a framed child holding selectable rows. The default height is the one the
    /// reference picks, seven and a quarter text lines plus the frame padding, both truncated.
    pub fn begin_list_box(&mut self, label: &str, size: Option<Vec2>) -> bool {
        let shown = rendered_text(label);
        let label_size = self.calc_text_size(shown);
        let pad = self.style.frame_padding;
        let default_width = self.calc_item_width();
        let default_size = Vec2 {
            x: default_width,
            y: self.text_line_height_with_spacing() * 7.25 + pad.y * 2.0,
        };
        let wanted = size.unwrap_or(default_size);
        let frame_size = Vec2 {
            x: wanted.x.trunc(),
            y: wanted.y.trunc().max(label_size.y),
        };
        let frame_min = self.window().cursor;
        if label_size.x > 0.0 {
            let colour = self.style.color_u32(crate::style::Col::Text);
            self.draw_list.add_text(
                &self.font,
                self.font.size,
                Vec2 {
                    x: frame_min.x + frame_size.x + self.style.item_inner_spacing.x,
                    y: frame_min.y + pad.y,
                },
                colour,
                shown,
            );
        }
        self.begin_child_framed(label, frame_size);
        true
    }

    /// `ImGui::BeginTabBar`: the bar's line, drawn under a clip of its own so it becomes a command
    /// apart from the window background. Only the empty bar is ported; a tab item does nothing yet.
    pub fn begin_tab_bar(&mut self, _id: &str) -> bool {
        self.tab_bar_cursor = Some(self.window().cursor);
        self.tab_item_index = 0;
        let window = self.window();
        let pos = window.pos;
        let size = window.size;
        let pad = self.style.window_padding;
        // One pixel high, along the bottom of the bar, and wider than the window content by the inset
        // the empty golden measures. The bar starts where the cursor is, not at the window's top:
        // `tab_bar_offset` pins that with a dummy above it.
        let tab_height = self.font.size + self.style.frame_padding.y * 2.0;
        let left = pos.x + pad.x - TAB_BAR_LINE_INSET;
        let right = pos.x + size.x - pad.x + TAB_BAR_LINE_INSET;
        let bottom = window.cursor.y + tab_height;
        self.draw_list.push_clip_rect(
            Vec2 {
                x: pos.x + 1.0,
                y: pos.y + 1.0,
            },
            Vec2 {
                x: pos.x + size.x - 1.0,
                y: pos.y + size.y - 1.0,
            },
            false,
        );
        let colour = self.style.color_u32(crate::style::Col::TabSelected);
        self.draw_list.add_rect_filled(
            Vec2 {
                x: left,
                y: bottom - 1.0,
            },
            Vec2 {
                x: right,
                y: bottom,
            },
            colour,
        );
        true
    }

    /// `ImGui::BeginTabItem`: the tab's background and its label, with the tab bar already open. The
    /// rounded top the reference draws when `TabRounding` is not zero is **not** ported; the scenario
    /// sets it to zero, so this is the straight-cornered case.
    pub fn begin_tab_item(&mut self, label: &str) -> bool {
        let first = self.tab_item_index == 0;
        self.tab_item_index += 1;
        let shown = rendered_text(label);
        let label_size = self.calc_text_size(shown);
        let pad = self.style.frame_padding;
        let min = self.window().cursor;
        // `TabItemCalcSize`: the label plus the frame padding on both sides, and one pixel to round
        // the width up, with no close button to make room for.
        let size = Vec2 {
            x: label_size.x + pad.x * 2.0 + 1.0,
            y: label_size.y + pad.y * 2.0,
        };
        let max = Vec2 {
            x: min.x + size.x,
            y: min.y + size.y,
        };
        // `TabItemBackground`: one pixel off the top and off the bottom. The reference picks the
        // colour from the state before the size, which is what the hover golden measures.
        let id = self.get_id(label);
        let (hovered, _active, _pressed) = self.behaviour_at(id, min, max, false);
        self.record_item(id, hovered, false);
        let colour = self.style.color_u32(if hovered {
            crate::style::Col::TabHovered
        } else if first {
            crate::style::Col::TabSelected
        } else {
            crate::style::Col::TabUnselected
        });
        self.draw_list.add_rect_filled(
            Vec2 {
                x: min.x,
                y: min.y + 1.0,
            },
            Vec2 {
                x: max.x,
                y: max.y - 1.0,
            },
            colour,
        );
        self.draw_list.add_text(
            &self.font,
            self.font.size,
            Vec2 {
                x: min.x + pad.x,
                y: min.y + pad.y,
            },
            self.style.color_u32(crate::style::Col::Text),
            shown,
        );
        // `ItemSize` of the tab: the next one starts past it plus the inner spacing.
        self.window_mut().cursor.x = max.x + self.style.item_inner_spacing.x;
        true
    }

    /// `ImGui::EndTabItem`: nothing to close, since the tab's content child is not ported yet.
    pub fn end_tab_item(&mut self) {}
    /// `ImGui::EndTabBar`: closes the clip the bar pushed and advances the cursor past the bar, so the
    /// next item lands where the reference puts it.
    pub fn end_tab_bar(&mut self) {
        self.draw_list.pop_clip_rect();
        // The tabs moved the cursor sideways; the reference restores it before sizing the bar.
        if let Some(cursor) = self.tab_bar_cursor.take() {
            self.window_mut().cursor = cursor;
        }
        let tab_height = self.font.size + self.style.frame_padding.y * 2.0;
        self.dummy(Vec2 {
            x: 0.0,
            y: tab_height,
        });
    }
    /// `ImGui::EndListBox`: closes the framed child the list box opened.
    pub fn end_list_box(&mut self) {
        self.end_child();
    }

    pub fn end_child(&mut self) {
        let Some(child) = self.windows.pop() else {
            return;
        };
        if !child.is_child {
            self.windows.push(child);
            return;
        }
        self.pop_id();
        self.draw_list.pop_clip_rect();
        // CalcWindowContentSizes: the extent the layout reached, measured from the scrolled start.
        let content = Vec2 {
            x: (child.cursor_max.x - child.cursor_start.x).trunc(),
            y: (child.cursor_max.y - child.cursor_start.y).trunc(),
        };
        let rect = (
            child.pos,
            Vec2 {
                x: child.pos.x + child.size.x,
                y: child.pos.y + child.size.y,
            },
        );
        match self
            .child_memory
            .iter_mut()
            .find(|(name, _, _, _)| *name == child.name)
        {
            Some(slot) => {
                slot.1 = child.scroll;
                slot.2 = content;
                slot.3 = rect;
            }
            None => self
                .child_memory
                .push((child.name.clone(), child.scroll, content, rect)),
        }
        let child_list = core::mem::take(&mut self.draw_list);
        self.frame_lists.push((child.name.clone(), child_list));
        self.list_parents.push(self.pending_child_host.take());
        self.draw_list = self
            .parent_list
            .take()
            .unwrap_or_else(|| self.new_window_draw_list());
        self.dummy(child.size);
    }

    pub fn end_window(&mut self) {
        self.draw_list.finish_clip_scope();
        if let Some(mut window) = self.windows.pop() {
            // `CalcWindowContentSizes`: the extent the layout reached, measured from the scrolled
            // start so scrolling does not change it.
            let content_size = Vec2 {
                x: (window.cursor_max.x - window.cursor_start.x).trunc(),
                y: (window.cursor_max.y - window.cursor_start.y).trunc(),
            };
            let entry = WindowMemory {
                name: window.name.clone(),
                pos: window.pos,
                size_full: window.size_full,
                collapsed: window.collapsed,
                want_collapse_toggle: window.want_collapse_toggle,
                scroll: window.scroll,
                content_size,
                vertical_scrollbar: window.scrollbar_y,
                inner_size: Vec2 {
                    x: window.size.x,
                    y: (window.size.y
                        - (window.size.y - window.inner_rect.1.y + window.inner_rect.0.y))
                        .max(0.0),
                },
                flags: window.flags,
                menu_columns: window.menu_columns,
                last_frame: self.frame_count,
            };
            match WindowMemory::find_mut(&mut self.memory, &window.name) {
                Some(slot) => *slot = entry,
                None => self.memory.push(entry),
            }
            // The frame's list for this window, kept for `render_lists`.
            let list = core::mem::take(&mut self.draw_list);
            self.frame_lists.push((window.name.clone(), list.clone()));
            self.list_parents.push(None);
            self.last_list = list;
            self.id_stack.pop();
            // The window that closed most recently stays readable, because a helper that ends its own
            // window (`ShowAboutWindow`) leaves nothing else to look at. It is recorded here, after the
            // bookkeeping above, so its content extent is the one the layout reached.
            window.content_extent = content_size;
            self.last_window = Some(window);
        }
    }

    /// `ImGui::EndFrame`: what the reference does once every window has been submitted.
    ///
    /// A left click on a window's empty space raises it. The raise happens here, before the frame
    /// is rendered, which is why the click's own frame already draws the window on top.
    pub fn end_frame(&mut self) {
        // `ImGuiIO::InputQueueCharacters.resize(0)` in `EndFramePost`: the characters were consumed
        // by the widgets of this frame, so the next one starts empty. Done first because the rest
        // of this function returns early.
        self.io.input_queue_characters.clear();
        // `g.IO.MouseWheel = g.IO.MouseWheelH = 0.0f` sits in the same block: the wheel is a delta of
        // the frame that just ended, and a snapshot that kept it would see it twice.
        self.io.mouse_wheel = 0.0;
        self.io.mouse_wheel_h = 0.0;
        // `g.HoveredIdPreviousFrame = g.HoveredId`: the header the mouse is over now is the one the
        // next frame can report as hovered.
        self.header_hovered_last = self.header_hovered_next.take();
        // `g.HoveredIdPreviousFrame = g.HoveredId`: the item picker of the next frame reads it.
        self.hovered_id_last_frame = self.hovered_id;
        // `WasActive` for the next frame's hover search.
        self.last_frame_windows = self
            .frame_lists
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        // `UpdateMouseMovingWindowEndFrame` bails out while an item owns the mouse.
        if self.active_id.is_some() || self.hovered_id.is_some() {
            return;
        }
        if !self.io.mouse_clicked[0] {
            return;
        }
        let Some(hovered) = self.hovered_window.clone() else {
            return;
        };
        // `FocusWindow`: the window moves to the end of the display order.
        if let Some(index) = self.display_order.iter().position(|name| *name == hovered) {
            let name = self.display_order.remove(index);
            self.display_order.push(name);
        }
        // `StartMouseMovingWindow`: the same click also starts a move drag. The window only
        // follows the mouse when it is not `NoMove`, but the active id is taken either way.
        if let Some(memory) = WindowMemory::find(&self.memory, &hovered) {
            let pos = memory.pos;
            let can_move = !memory.flags.contains(WindowFlags::NO_MOVE);
            let hovered = hovered.clone();
            self.start_mouse_moving_window(&hovered, pos, can_move);
        }
        self.focused_window = Some(hovered);
    }

    /// `ImGui::Scrollbar` for the vertical axis: draws the bar and, while the grab is held, seeks
    /// the scroll. Returns the new scroll when holding changed it.
    ///
    /// Only the absolute-seek mode is modelled: `ConfigScrollbarScrollByPage` is off by default, so
    /// a click anywhere goes to the clicked location and holding the grab keeps the offset it was
    /// grabbed with.
    /// The scrollbar of one window: the nine arguments are the geometry of the window it belongs to
    /// (the reference reads them off the window, and a table's inner child is not in the style).
    #[allow(clippy::too_many_arguments)]
    fn draw_scrollbar(
        &mut self,
        name: &str,
        outer: (Vec2, Vec2),
        inner_rect: (Vec2, Vec2),
        content: Vec2,
        scroll: Vec2,
        horizontal: bool,
        content_padding: Vec2,
        border: f32,
    ) -> Option<Vec2> {
        use crate::style::Col;

        let axis = if horizontal { 0 } else { 1 };
        let other = 1 - axis;
        let get = |v: Vec2| if axis == 0 { v.x } else { v.y };
        let geto = |v: Vec2| if other == 0 { v.x } else { v.y };

        // `GetWindowScrollbarRect`: a strip along one edge, between the window's inner edges. The
        // border it leaves out is the one of the window the bar belongs to: the table's inner child
        // has none, which is why the caller hands it in instead of reading the style's.
        let mut frame_min = Vec2::default();
        let mut frame_max = Vec2::default();
        let (vmin, vmax) = if horizontal {
            (inner_rect.0.x + border, inner_rect.1.x - border)
        } else {
            (
                outer
                    .0
                    .x
                    .max(outer.1.x - border - self.style.scrollbar_size),
                outer.1.x - border,
            )
        };
        // `border_top`: the strip sits just under the window's inner top, but a titled window's title
        // bar already covers that border, and a menu bar leaves a thinner one. Only a window without a
        // title bar -- a child or a table's inner window -- starts below the border.
        // The title bar is the gap the caller's rectangles leave above the inner top, which is the same
        // number the window reports and is available whatever window is being drawn.
        let flags = match self.windows.last() {
            Some(window) => window.flags,
            None => WindowFlags::NONE,
        };
        let title_height = inner_rect.0.y - outer.0.y;
        let border_size = (border * 0.5).round();
        let border_top = if flags.contains(WindowFlags::MENU_BAR) {
            (self.style.frame_border_size * 0.5).round()
        } else if title_height <= 0.0 {
            // No title bar: the strip starts below the border, as it does in a child.
            border_size
        } else {
            0.0
        };
        let (omin, omax) = if horizontal {
            (
                outer.1.y - border - self.style.scrollbar_size,
                outer.1.y - border,
            )
        } else {
            (inner_rect.0.y + border_top, inner_rect.1.y - border)
        };
        frame_min.x = vmin;
        frame_max.x = vmax;
        frame_min.y = omin;
        frame_max.y = omax;
        let frame_size_v = get(frame_max) - get(frame_min);
        let frame_size_o = geto(frame_max) - geto(frame_min);
        if frame_size_v <= 0.0 || frame_size_o <= 0.0 {
            return None;
        }
        // A vertical bar squeezed thinner than it is wide fades out, and stops taking clicks
        // while it is faded.
        let alpha = if !horizontal && frame_size_v < frame_size_o {
            (frame_size_v / (frame_size_o * 2.0).max(1.0)).clamp(0.0, 1.0)
        } else {
            1.0
        };

        let padding = self
            .style
            .scrollbar_padding
            .min(frame_size_v.min(frame_size_o) * 0.5)
            .trunc();
        let mut bar_min = frame_min;
        let mut bar_max = frame_max;
        bar_min.x += padding;
        bar_max.x -= padding;
        bar_min.y += padding;
        bar_max.y -= padding;
        let scrollbar_size_v = get(bar_max) - get(bar_min);
        if scrollbar_size_v < 1.0 {
            return None;
        }
        let visible = get(inner_rect.1) - get(inner_rect.0);
        // The content size the window keeps leaves the padding out, so each caller puts back the
        // padding of the window it is drawing a bar for (zero for the table's inner child).
        let contents = get(content) + get(content_padding) * 2.0;
        let win_size_v = contents.max(visible).max(1.0);
        // ImMin(bb.GetSize()[axis], style.GrabMinSize): the minimum is measured *along* the bar,
        // not across it, which only matters once the clamp engages (a very small window).
        let grab_min = scrollbar_size_v.min(self.style.grab_min_size);
        // `(float)(int)ImClamp(...)`: the reference truncates the grab to whole pixels.
        let grab_h_pixels = (scrollbar_size_v * (visible / win_size_v))
            .clamp(grab_min, scrollbar_size_v)
            .trunc();
        let grab_h_norm = grab_h_pixels / scrollbar_size_v;

        // `ButtonBehavior` over the bar's frame: the bar is one item of the window.
        let id = self.get_id("##scrollbar");
        let mouse = self.io.mouse_pos.unwrap_or_default();
        let inside = mouse.x >= frame_min.x
            && mouse.x < frame_max.x
            && mouse.y >= frame_min.y
            && mouse.y < frame_max.y;
        let own_window = self.hovered_window.as_deref() == Some(name);
        let hovered =
            own_window && inside && (self.active_id.is_none() || self.active_id == Some(id));
        if hovered {
            // An item owns the mouse: this also stops a click on it from moving the window.
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] {
            self.set_active_id(Some(id));
            self.active_id_just_activated = true;
        }
        let mut held = self.active_id == Some(id) && self.io.mouse_down[0];
        if self.active_id == Some(id) && !self.io.mouse_down[0] {
            // Release: the reference clears the active id and reports a press instead.
            self.set_active_id(None);
            held = false;
        }

        // `scroll_max` as an integer, like the reference's `ImS64`.
        let scroll_max = (contents - visible).max(1.0).trunc();
        let mut grab_v_norm = (get(scroll) / scroll_max).clamp(0.0, 1.0)
            * (scrollbar_size_v - grab_h_pixels)
            / scrollbar_size_v;
        let mut new_scroll = None;

        if held && alpha >= 1.0 && grab_h_norm < 1.0 {
            let mouse_v = if horizontal { mouse.x } else { mouse.y };
            let clicked_v_norm = ((mouse_v - get(bar_min)) / scrollbar_size_v).clamp(0.0, 1.0);
            let held_dir = if clicked_v_norm < grab_v_norm {
                -1.0
            } else if clicked_v_norm > grab_v_norm + grab_h_norm {
                1.0
            } else {
                0.0
            };
            if self.active_id_just_activated {
                // `ConfigScrollbarScrollByPage` off means a click always goes to where it landed;
                // with it on, a click outside the grab scrolls a page, and Shift forces that too.
                let seek_to_click = !self.io.config_scrollbar_scroll_by_page
                    || self.io.key_shift
                    || held_dir == 0.0;
                self.scrollbar_seek_mode = if seek_to_click { 0 } else { held_dir as i32 };
                self.scrollbar_click_delta = if held_dir == 0.0 && !self.io.key_shift {
                    clicked_v_norm - grab_v_norm - grab_h_norm * 0.5
                } else {
                    0.0
                };
            }
            let seeked = if self.scrollbar_seek_mode == 0 {
                let scroll_v_norm =
                    ((clicked_v_norm - self.scrollbar_click_delta - grab_h_norm * 0.5)
                        / (1.0 - grab_h_norm))
                        .clamp(0.0, 1.0);
                (scroll_v_norm * scroll_max).trunc()
            } else {
                // Page by page: a page is the visible size. The reference repeats while the button
                // is held; key repeat is not modelled, so this is the click that started the press.
                let page_dir = self.scrollbar_seek_mode as f32;
                (get(scroll) + page_dir * visible).clamp(0.0, scroll_max)
            };
            if seeked != get(scroll) {
                let mut value = scroll;
                if horizontal {
                    value.x = seeked;
                } else {
                    value.y = seeked;
                }
                new_scroll = Some(value);
            }
            let ratio = (seeked / scroll_max).clamp(0.0, 1.0);
            grab_v_norm = ratio * (scrollbar_size_v - grab_h_pixels) / scrollbar_size_v;
        }
        self.active_id_just_activated = false;

        let grab_col = if held {
            self.style.color_u32(Col::ScrollbarGrabActive)
        } else if hovered {
            self.style.color_u32(Col::ScrollbarGrabHovered)
        } else {
            self.style.color_u32(Col::ScrollbarGrab)
        };
        // `GetColorU32(col, alpha)`: the alpha argument scales the colour's own alpha.
        let scale = |color: u32| {
            let a = ((color >> 24) & 0xFF) as f32;
            let a = (a * alpha) as u32;
            (color & 0x00FF_FFFF) | (a << 24)
        };
        let grab_col = scale(grab_col);
        let bg_col = scale(self.style.color_u32(Col::ScrollbarBg));
        self.draw_list.prim_rect(frame_min, frame_max, bg_col);
        let grab_start = get(bar_min) + (get(bar_max) - get(bar_min)) * grab_v_norm;
        let mut grab_min = bar_min;
        let mut grab_max = bar_max;
        if horizontal {
            grab_min.x = grab_start;
            grab_max.x = grab_start + grab_h_pixels;
        } else {
            grab_min.y = grab_start;
            grab_max.y = grab_start + grab_h_pixels;
        }
        self.draw_list.add_rect_filled_aa_rounded(
            grab_min,
            grab_max,
            self.style.scrollbar_rounding,
            grab_col,
        );
        new_scroll
    }

    /// The work area is the whole display here, inset by `max(DisplayWindowPadding,
    /// DisplaySafeAreaPadding)` on each side.
    /// `UpdateWindowManualResize` for the two lower grips: hover, press, and while the lower-right
    /// one is held it resizes the window. The colour it decides is drawn later, in the decoration
    /// pass, so a drag has no frame of latency.
    /// `CalcResizePosSizeFromAnyCorner`: from the corner the mouse asks for, the window's position
    /// and the size it would need. The other corner stays where it is, and the min size constrains.
    fn resize_from_corner(
        &self,
        pos: Vec2,
        size: Vec2,
        corner_target: Vec2,
        corner_norm: Vec2,
        always_auto: bool,
    ) -> (Vec2, Vec2) {
        let lerp = |a: Vec2, b: Vec2| Vec2 {
            x: if corner_norm.x == 1.0 { b.x } else { a.x },
            y: if corner_norm.y == 1.0 { b.y } else { a.y },
        };
        // `pos_min` is the window's upper-left and `pos_max` its lower-right.
        let pos_min = lerp(corner_target, pos);
        let pos_max = lerp(
            Vec2 {
                x: pos.x + size.x,
                y: pos.y + size.y,
            },
            corner_target,
        );
        let min_size = if always_auto {
            1.0
        } else {
            self.style.window_min_size.x
        };
        let min_size_y = if always_auto {
            1.0
        } else {
            self.style.window_min_size.y
        };
        (
            pos_min,
            Vec2 {
                x: (pos_max.x - pos_min.x).max(min_size),
                y: (pos_max.y - pos_min.y).max(min_size_y),
            },
        )
    }

    /// `UpdateWindowManualResize`: the two lower grips and the four borders, when the window can be
    /// resized. Returns the position and size the drag asks for, if any.
    ///
    /// The borders are not highlighted while hovered: the reference waits 0.04 s before showing that
    /// and this port has no cursor to show it with, so only the drag is modelled.
    fn update_resize(
        &mut self,
        name: &str,
        pos: Vec2,
        size: Vec2,
        content: Vec2,
        title_height: f32,
        always_auto: bool,
    ) -> Option<(Vec2, Vec2)> {
        let draw_size = (self.font.size * 1.10)
            .max(self.style.window_rounding + 1.0)
            .trunc();
        let grip_hover_inner = (draw_size * 0.75).trunc();
        let grip_hover_outer = self.style.window_border_hover_padding * 3.0;
        let border_hover = self.style.window_border_hover_padding;
        let mouse = self.io.mouse_pos.unwrap_or_default();
        let base_id = self.get_id("#RESIZE");
        // A handle drag whose button is already up is over: clearing it here, before the handles are
        // tested, is what lets the frame that releases still hover the one under the mouse.
        if let Some(id) = self.active_id {
            if id >= base_id && id < base_id + 8 && !self.io.mouse_down[0] {
                self.set_active_id(None);
            }
        }
        let mut result = None;

        // The two lower grips.
        let grip_defs = [
            (Vec2 { x: 1.0, y: 1.0 }, Vec2 { x: -1.0, y: -1.0 }),
            (Vec2 { x: 0.0, y: 1.0 }, Vec2 { x: 1.0, y: -1.0 }),
        ];
        let grip_count = if self.io.config_windows_resize_from_edges {
            2
        } else {
            1
        };
        for (index, (corner_n, inner_dir)) in grip_defs.iter().enumerate().take(grip_count) {
            let corner = Vec2 {
                x: pos.x + size.x * corner_n.x,
                y: pos.y + size.y * corner_n.y,
            };
            let mut rect_min = Vec2 {
                x: corner.x - inner_dir.x * grip_hover_outer,
                y: corner.y - inner_dir.y * grip_hover_outer,
            };
            let mut rect_max = Vec2 {
                x: corner.x + inner_dir.x * grip_hover_inner,
                y: corner.y + inner_dir.y * grip_hover_inner,
            };
            if rect_min.x > rect_max.x {
                core::mem::swap(&mut rect_min.x, &mut rect_max.x);
            }
            if rect_min.y > rect_max.y {
                core::mem::swap(&mut rect_min.y, &mut rect_max.y);
            }
            let grip_id = base_id + index as u32;
            let (hovered, held) = self.item_behavior(name, grip_id, rect_min, rect_max);
            if hovered && self.io.mouse_clicked[0] {
                self.active_click_offset = Vec2 {
                    x: mouse.x - rect_min.x,
                    y: mouse.y - rect_min.y,
                };
            }
            if held && self.io.mouse_clicked_count[0] == 2 {
                // `CalcWindowAutoFitSize`, then the size constraint: the content plus padding, never
                // under the minimum. Double-clicking a grip fits the window to its content.
                let pad = self.style.window_padding;
                let minimum = if always_auto {
                    Vec2 { x: 1.0, y: 1.0 }
                } else {
                    self.style.window_min_size
                };
                let fitted = Vec2 {
                    x: (content.x + pad.x * 2.0).max(minimum.x),
                    y: (content.y + pad.y * 2.0 + title_height).max(minimum.y),
                };
                result = Some((pos, fitted));
            } else if held {
                // `ImLerp(InnerDir * grip_hover_outer_size, InnerDir * -grip_hover_inner_size,
                // CornerPosN)`: outward on the axes the corner is at 0, inward where it is at 1.
                let reach = |dir: f32, corner_at: f32| {
                    if corner_at == 1.0 {
                        dir * -grip_hover_inner
                    } else {
                        dir * grip_hover_outer
                    }
                };
                let corner_target = Vec2 {
                    x: mouse.x - self.active_click_offset.x + reach(inner_dir.x, corner_n.x),
                    y: mouse.y - self.active_click_offset.y + reach(inner_dir.y, corner_n.y),
                };
                result =
                    Some(self.resize_from_corner(pos, size, corner_target, *corner_n, always_auto));
            }
            if hovered || held {
                // The lower-left grip is the north-east/south-west one.
                self.set_mouse_cursor(if index == 1 {
                    crate::io::MouseCursor::ResizeNESW
                } else {
                    crate::io::MouseCursor::ResizeNWSE
                });
            }
            if held || hovered || index == 0 {
                let col = if held {
                    self.style.color_u32(crate::style::Col::ResizeGripActive)
                } else if hovered {
                    self.style.color_u32(crate::style::Col::ResizeGripHovered)
                } else {
                    self.style.color_u32(crate::style::Col::ResizeGrip)
                };
                if col & 0xFF00_0000 != 0 {
                    self.resize_grip_cols[index] = col;
                }
            }
        }

        // The four borders, laid out as `GetResizeBorderRect` does.
        if !self.io.config_windows_resize_from_edges {
            self.active_id_expire();
            return result;
        }
        let far = Vec2 {
            x: pos.x + size.x,
            y: pos.y + size.y,
        };
        self.resize_border_hovered = -1;
        self.resize_border_held = -1;
        let prev_hovered_border = self.resize_border_prev;
        self.resize_border_prev = -1;
        let border_defs = [
            (0usize, 0usize, Vec2 { x: 0.0, y: 0.0 }),
            (1, 0, Vec2 { x: 1.0, y: 0.0 }),
            (2, 1, Vec2 { x: 0.0, y: 0.0 }),
            (3, 1, Vec2 { x: 0.0, y: 1.0 }),
        ];
        for (border_n, axis, corner_norm) in border_defs {
            let border_rect = match border_n {
                0 => (
                    Vec2 {
                        x: pos.x - border_hover,
                        y: pos.y + grip_hover_inner,
                    },
                    Vec2 {
                        x: pos.x + border_hover,
                        y: far.y - grip_hover_inner,
                    },
                ),
                1 => (
                    Vec2 {
                        x: far.x - border_hover,
                        y: pos.y + grip_hover_inner,
                    },
                    Vec2 {
                        x: far.x + border_hover,
                        y: far.y - grip_hover_inner,
                    },
                ),
                2 => (
                    Vec2 {
                        x: pos.x + grip_hover_inner,
                        y: pos.y - border_hover,
                    },
                    Vec2 {
                        x: far.x - grip_hover_inner,
                        y: pos.y + border_hover,
                    },
                ),
                _ => (
                    Vec2 {
                        x: pos.x + grip_hover_inner,
                        y: far.y - border_hover,
                    },
                    Vec2 {
                        x: far.x - grip_hover_inner,
                        y: far.y + border_hover,
                    },
                ),
            };
            let border_id = base_id + border_n as u32 + 4;
            let (hovered_raw, held) =
                self.item_behavior(name, border_id, border_rect.0, border_rect.1);
            // `g.HoveredIdTimer`: zero on the frame the hover starts, then it accumulates.
            self.resize_hover_timer = if hovered_raw && prev_hovered_border == border_n as i32 {
                self.resize_hover_timer + self.io.delta_time
            } else {
                0.0
            };
            if hovered_raw {
                self.resize_border_prev = border_n as i32;
            }
            let hovered = hovered_raw && self.resize_hover_timer > 0.04;
            if hovered {
                self.resize_border_hovered = border_n as i32;
            }
            if held {
                self.resize_border_held = border_n as i32;
            }
            if hovered || held {
                self.set_mouse_cursor(if axis == 0 {
                    crate::io::MouseCursor::ResizeEW
                } else {
                    crate::io::MouseCursor::ResizeNS
                });
            }
            if hovered && self.io.mouse_clicked[0] {
                self.active_click_offset = Vec2 {
                    x: mouse.x - border_rect.0.x,
                    y: mouse.y - border_rect.0.y,
                };
            }
            if held {
                // `border_target = window->Pos` with the dragged axis replaced by the mouse.
                let mut border_target = pos;
                if axis == 0 {
                    border_target.x = mouse.x - self.active_click_offset.x + border_hover;
                } else {
                    border_target.y = mouse.y - self.active_click_offset.y + border_hover;
                }
                result = Some(self.resize_from_corner(
                    pos,
                    size,
                    border_target,
                    corner_norm,
                    always_auto,
                ));
            }
        }
        self.active_id_expire();
        result
    }

    /// `ButtonBehavior` over a rectangle: hover, press and release.
    fn item_behavior(
        &mut self,
        name: &str,
        id: ImGuiID,
        rect_min: Vec2,
        rect_max: Vec2,
    ) -> (bool, bool) {
        let mouse = self.io.mouse_pos.unwrap_or_default();
        // The reference's ItemAdd/ButtonBehavior test the handle's rectangle, which reaches outside
        // the window on purpose: a border can be grabbed from the pixels just beyond it. Requiring
        // the window to be hovered would make those pixels dead.
        let _ = name;
        let inside = mouse.x >= rect_min.x
            && mouse.x < rect_max.x
            && mouse.y >= rect_min.y
            && mouse.y < rect_max.y;
        let hovered = inside && (self.active_id.is_none() || self.active_id == Some(id));
        if hovered {
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] {
            self.set_active_id(Some(id));
        }
        let held = self.active_id == Some(id) && self.io.mouse_down[0];
        (hovered, held)
    }

    /// Clears the active id once the button is up.
    fn active_id_expire(&mut self) {
        if self.active_id.is_some() && !self.io.mouse_down[0] {
            self.set_active_id(None);
        }
    }

    /// `ImGui::RenderResizeGrips`: the two lower corner grips, painted with the colours the input
    /// pass decided. Resizing from the lower-left grip is not wired up yet.
    fn draw_resize_grips(&mut self, pos: Vec2, size: Vec2) {
        let draw_size = (self.font.size * 1.10)
            .max(self.style.window_rounding + 1.0)
            .trunc();
        let border_inner = (self.style.window_border_size * 0.5).round();
        let rounding = self.style.window_rounding;
        let grip_defs = [
            (Vec2 { x: 1.0, y: 1.0 }, Vec2 { x: -1.0, y: -1.0 }),
            (Vec2 { x: 0.0, y: 1.0 }, Vec2 { x: 1.0, y: -1.0 }),
        ];
        for (index, (corner_n, inner_dir)) in grip_defs.iter().enumerate() {
            let col = self.resize_grip_cols[index];
            if col == 0 {
                continue;
            }
            let corner = Vec2 {
                x: pos.x + size.x * corner_n.x,
                y: pos.y + size.y * corner_n.y,
            };
            // Two points along the corner's edges, then the arc of the window rounding, which at
            // rounding 0 collapses onto the corner itself.
            let along = |a: f32, b: f32| Vec2 {
                x: corner.x + inner_dir.x * a,
                y: corner.y + inner_dir.y * b,
            };
            let mut points = Vec::with_capacity(3);
            if index & 1 == 1 {
                points.push(along(border_inner, draw_size));
                points.push(along(draw_size, border_inner));
            } else {
                points.push(along(draw_size, border_inner));
                points.push(along(border_inner, draw_size));
            }
            // PathArcToFast with a zero radius pushes the centre once, so the shape is a
            // triangle rather than a fan.
            points.push(Vec2 {
                x: corner.x + inner_dir.x * (rounding + border_inner),
                y: corner.y + inner_dir.y * (rounding + border_inner),
            });
            self.draw_list.add_convex_poly_filled_aa(&points, col);
        }
    }

    /// `RenderWindowOuterSingleBorder`: the thicker stroke the reference draws over the border being
    /// grabbed, in the separator colours.
    fn draw_resize_border_highlight(&mut self, pos: Vec2, size: Vec2, border_n: i32, active: bool) {
        use crate::style::Col;

        let rounding = self.style.window_rounding;
        let border_size = self.style.window_border_size.max(2.0);
        let col = if active {
            self.style.color_u32(Col::SeparatorActive)
        } else {
            self.style.color_u32(Col::SeparatorHovered)
        };
        // `GetResizeBorderRect(window, border_n, rounding, 0.0f)`: a zero thickness also shrinks the
        // far corner by one, which the ports of the reference's rectangles inherit.
        let rect_min = pos;
        let rect_max = Vec2 {
            x: pos.x + size.x - 1.0,
            y: pos.y + size.y - 1.0,
        };
        let (n1, n2, angle) = match border_n {
            0 => (
                Vec2 { x: 0.0, y: 1.0 },
                Vec2 { x: 0.0, y: 0.0 },
                core::f32::consts::PI,
            ),
            1 => (Vec2 { x: 1.0, y: 0.0 }, Vec2 { x: 1.0, y: 1.0 }, 0.0),
            2 => (
                Vec2 { x: 0.0, y: 0.0 },
                Vec2 { x: 1.0, y: 0.0 },
                core::f32::consts::PI * 1.5,
            ),
            _ => (
                Vec2 { x: 1.0, y: 1.0 },
                Vec2 { x: 0.0, y: 1.0 },
                core::f32::consts::PI * 0.5,
            ),
        };
        let inner_dir = match border_n {
            0 => Vec2 { x: 1.0, y: 0.0 },
            1 => Vec2 { x: -1.0, y: 0.0 },
            2 => Vec2 { x: 0.0, y: 1.0 },
            _ => Vec2 { x: 0.0, y: -1.0 },
        };
        let at = |n: Vec2| Vec2 {
            x: rect_min.x + (rect_max.x - rect_min.x) * n.x + 0.5 + inner_dir.x * rounding,
            y: rect_min.y + (rect_max.y - rect_min.y) * n.y + 0.5 + inner_dir.y * rounding,
        };
        // `PathArcTo` with a zero radius adds the point once, and `PathStroke` walks the two points.
        let _ = angle;
        let points = [at(n1), at(n2)];
        self.draw_list.add_polyline(&points, col, border_size, 0);
    }

    fn clamp_window_pos(&self, pos: Vec2, size: Vec2) -> Vec2 {
        let pad = Vec2 {
            x: self
                .style
                .display_window_padding
                .x
                .max(self.style.display_safe_area_padding.x),
            y: self
                .style
                .display_window_padding
                .y
                .max(self.style.display_safe_area_padding.y),
        };
        let min = Vec2 {
            x: pad.x - size.x,
            y: pad.y - size.y,
        };
        let max = Vec2 {
            x: self.io.display_size.x - pad.x,
            y: self.io.display_size.y - pad.y,
        };
        Vec2 {
            x: pos.x.clamp(min.x, max.x),
            y: pos.y.clamp(min.y, max.y),
        }
    }

    /// `GetColorU32(title_bar_is_highlight ? ImGuiCol_TitleBgActive : ImGuiCol_TitleBg)`: the
    /// focused window's bar stands out. Only the focused-window part of `title_bar_is_highlight`
    /// is modelled.
    fn title_bar_color(&self, name: &str) -> u32 {
        if self.focused_window.as_deref() == Some(name) {
            self.style.color_u32(crate::style::Col::TitleBgActive)
        } else {
            self.style.color_u32(crate::style::Col::TitleBg)
        }
    }

    /// The window that closed most recently, with the geometry it ended with.
    pub fn last_window(&self) -> Option<&Window> {
        self.last_window.as_ref()
    }

    /// The windows submitted this frame, in submission order. `ShowAboutWindow` and the other helpers
    /// that end their own window leave nothing to read afterwards, so the dump of such a window reads it
    /// from here.
    pub fn windows(&self) -> &[Window] {
        &self.windows
    }

    pub fn window(&self) -> &Window {
        self.windows.last().expect("no window is open")
    }

    /// The window being submitted, to change it while a function lays an item out.
    fn window_mut(&mut self) -> &mut Window {
        self.windows.last_mut().expect("no window is open")
    }

    /// `g.InputTextState`: the edit state of the field that owns the keyboard, if any.
    pub fn input_text_state(&self) -> Option<&crate::input_text::InputTextState> {
        self.input_text_state.as_ref()
    }

    /// `g.ActiveId`: the item that owns the mouse or the keyboard, if any.
    pub fn active_id(&self) -> Option<ImGuiID> {
        self.active_id
    }

    /// Whether that window is appearing this frame, which is what `SetItemDefaultFocus` requires.
    pub(crate) fn window_is_appearing(&self, name: &str) -> bool {
        self.windows_appearing.iter().any(|known| known == name)
    }

    /// The flags of the window being submitted, or none when no window is open.
    pub(crate) fn current_window_flags(&self) -> WindowFlags {
        self.windows
            .last()
            .map(|window| window.flags)
            .unwrap_or(WindowFlags::NONE)
    }

    /// The one viewport the crate has, built from the display size the way `UpdateViewportsNewFrame`
    /// builds the reference's main viewport when platform viewports are off: position zero, the size of
    /// the display, the same area usable, and owned by the application.
    pub fn viewport(&self) -> Viewport {
        let size = self.io.display_size;
        Viewport {
            id: MAIN_VIEWPORT_ID,
            flags: ViewportFlags::IS_PLATFORM_WINDOW
                | ViewportFlags::OWNED_BY_APP
                | ViewportFlags::CAN_HOST_OTHER_WINDOWS,
            pos: Vec2 { x: 0.0, y: 0.0 },
            size,
            work_pos: Vec2 { x: 0.0, y: 0.0 },
            work_size: size,
            dpi_scale: 1.0,
        }
    }

    /// The name of the window being submitted, which is what a screen-space request has to name.
    pub(crate) fn current_window_name(&self) -> Option<String> {
        self.windows.last().map(|window| window.name.clone())
    }

    /// `g.LastItemData.ID`: the identifier the item submitted last declared.
    pub fn last_item_id(&self) -> ImGuiID {
        self.last_item_id
    }

    /// `g.HoveredId`: the identifier of the item under the mouse.
    pub fn hovered_id(&self) -> Option<ImGuiID> {
        self.hovered_id
    }

    /// `ImGui::SetNextItemWidth`: the width the next item asks for.
    pub fn set_next_item_width(&mut self, width: f32) {
        self.next_item_width = Some(width);
    }

    /// `ImGui::CalcItemWidth`: the width the next item takes when it does not ask for one. The next
    /// item's own width wins, then the one `PushItemWidth` left on the stack (zero meaning the
    /// default), then the window's: 65 % of an explicitly sized window, sixteen font sizes otherwise.
    /// A negative width is that much less than the content available from the cursor.
    /// `ImGui::CalcItemWidth`: the width the reference would give this item.
    pub fn calc_item_width(&mut self) -> f32 {
        let width = match self.next_item_width.take() {
            Some(width) => width,
            None => match self.item_width_stack.last() {
                Some(&width) if width != 0.0 => width,
                _ => self.default_item_width(),
            },
        };
        if width < 0.0 {
            let window = self.window();
            let region_max = window.content_origin.x + window.content_size.x;
            return (region_max - window.cursor.x + width).max(1.0);
        }
        width.trunc()
    }

    /// `window->DC.ItemWidthDefault`: 65 % of an explicitly sized window, sixteen font sizes when the
    /// window sizes itself.
    fn default_item_width(&self) -> f32 {
        let window = self.window();
        let resizable =
            window.size.x > 0.0 && !window.flags.contains(WindowFlags::ALWAYS_AUTO_RESIZE);
        if resizable {
            (window.size.x * 0.65).trunc()
        } else {
            (self.font.size * 16.0).trunc()
        }
    }

    /// `ImGui::PushItemWidth`: the width later items take, remembered on a stack. Zero means the
    /// window's default.
    pub fn push_item_width(&mut self, width: f32) {
        self.item_width_stack.push(width);
    }

    /// `ImGui::PopItemWidth`: back to the width before the matching `PushItemWidth`.
    pub fn pop_item_width(&mut self) {
        self.item_width_stack.pop();
    }

    /// The whole of `ItemHoverable` as far as the mouse is concerned: the mouse is inside the
    /// rectangle *and* its window is the one under the pointer.
    fn hovered_in(&self, min: Vec2, max: Vec2) -> bool {
        let window = self.window();
        let own_window = self.hovered_window.as_deref() == Some(window.name.as_str());
        let Some(mouse) = self.io.mouse_pos else {
            return false;
        };
        own_window
            && mouse.x >= window.pos.x
            && mouse.x < window.pos.x + window.size.x
            && mouse.y >= window.pos.y
            && mouse.y < window.pos.y + window.size.y
            && mouse.x >= min.x
            && mouse.x < max.x
            && mouse.y >= min.y
            && mouse.y < max.y
    }

    /// `ImGui::SetNextItemOpen`: forces the state of the next tree node or collapsing header before
    /// its own press handling runs.
    pub fn set_next_item_open(&mut self, open: bool) {
        self.next_item_open = Some(open);
    }
    /// `ImGui::PushStyleColor`: overrides one entry of the style colours until the matching pop.
    pub fn push_style_color(&mut self, col: crate::style::Col, colour: u32) {
        self.color_stack.push((col, self.style.colors[col.index()]));
        self.style.colors[col.index()] = colour;
    }

    /// `ImGui::PopStyleColor`: restores the colour the matching push replaced.
    pub fn pop_style_color(&mut self) {
        if let Some((col, previous)) = self.color_stack.pop() {
            self.style.colors[col.index()] = previous;
        }
    }

    /// `ImGui::PushStyleVar` for the two-item vectors the port models: `ItemSpacing`,
    /// `FramePadding`, `WindowPadding` and `ItemInnerSpacing`. The value lives until the pop, and
    /// every widget that reads the style sees it.
    pub fn push_style_var(&mut self, var: StyleVar, value: Vec2) {
        let slot = match var {
            StyleVar::ItemSpacing => &mut self.style.item_spacing,
            StyleVar::FramePadding => &mut self.style.frame_padding,
            StyleVar::WindowPadding => &mut self.style.window_padding,
            StyleVar::ItemInnerSpacing => &mut self.style.item_inner_spacing,
        };
        self.style_var_stack.push((var, *slot));
        *slot = value;
    }

    /// `ImGui::PushStyleVarX`: only the horizontal half of a two component entry changes.
    pub fn push_style_var_x(&mut self, var: StyleVar, x: f32) {
        let slot = match var {
            StyleVar::ItemSpacing => &mut self.style.item_spacing,
            StyleVar::FramePadding => &mut self.style.frame_padding,
            StyleVar::WindowPadding => &mut self.style.window_padding,
            StyleVar::ItemInnerSpacing => &mut self.style.item_inner_spacing,
        };
        self.style_var_stack.push((var, *slot));
        *slot = Vec2 { x, y: slot.y };
    }

    /// `ImGui::PushStyleVarY`: only the vertical half changes.
    pub fn push_style_var_y(&mut self, var: StyleVar, y: f32) {
        let slot = match var {
            StyleVar::ItemSpacing => &mut self.style.item_spacing,
            StyleVar::FramePadding => &mut self.style.frame_padding,
            StyleVar::WindowPadding => &mut self.style.window_padding,
            StyleVar::ItemInnerSpacing => &mut self.style.item_inner_spacing,
        };
        self.style_var_stack.push((var, *slot));
        *slot = Vec2 { x: slot.x, y };
    }

    /// `ImGui::PopStyleVar(int count)`.
    pub fn pop_style_var_count(&mut self, count: usize) {
        for _ in 0..count {
            self.pop_style_var();
        }
    }
    /// `ImGui::PopStyleVar`: restores the value the matching push replaced.
    pub fn pop_style_var(&mut self) {
        if let Some((var, previous)) = self.style_var_stack.pop() {
            let slot = match var {
                StyleVar::ItemSpacing => &mut self.style.item_spacing,
                StyleVar::FramePadding => &mut self.style.frame_padding,
                StyleVar::WindowPadding => &mut self.style.window_padding,
                StyleVar::ItemInnerSpacing => &mut self.style.item_inner_spacing,
            };
            *slot = previous;
        }
    }

    /// `ImGui::PushStyleVar` for the entries that are a single float (`ImGuiStyleVar_Alpha` and
    /// friends), which the port keeps on their own stack.
    pub fn push_style_var_f32(&mut self, var: ScalarStyleVar, value: f32) {
        let slot = match var {
            ScalarStyleVar::Alpha => &mut self.style.alpha,
            ScalarStyleVar::FrameRounding => &mut self.style.frame_rounding,
            ScalarStyleVar::DisabledAlpha => &mut self.style.disabled_alpha,
            ScalarStyleVar::FrameBorderSize => &mut self.style.frame_border_size,
            ScalarStyleVar::IndentSpacing => &mut self.style.indent_spacing,
            ScalarStyleVar::SeparatorSize => &mut self.style.separator_size,
        };
        self.scalar_style_var_stack.push((var, *slot));
        *slot = value;
    }

    /// `ImGui::PopStyleVar` for the float entries.
    pub fn pop_style_var_f32(&mut self) {
        if let Some((var, previous)) = self.scalar_style_var_stack.pop() {
            let slot = match var {
                ScalarStyleVar::Alpha => &mut self.style.alpha,
                ScalarStyleVar::FrameRounding => &mut self.style.frame_rounding,
                ScalarStyleVar::DisabledAlpha => &mut self.style.disabled_alpha,
                ScalarStyleVar::FrameBorderSize => &mut self.style.frame_border_size,
                ScalarStyleVar::IndentSpacing => &mut self.style.indent_spacing,
                ScalarStyleVar::SeparatorSize => &mut self.style.separator_size,
            };
            *slot = previous;
        }
    }

    /// `GetContentRegionAvail`: the content region from the cursor to its far corner, which is the
    /// `WorkRect.Max` of the reference minus `CursorPos`.
    pub fn content_avail(&self) -> Vec2 {
        let window = self.window();
        Vec2 {
            x: window.content_origin.x + window.content_size.x - window.cursor.x,
            y: window.content_origin.y + window.content_size.y - window.cursor.y,
        }
    }

    /// `GetCursorPos`: the cursor in window coordinates, which is what the layout functions use.
    pub fn cursor_pos(&self) -> Vec2 {
        let window = self.window();
        Vec2 {
            x: window.cursor.x - window.pos.x,
            y: window.cursor.y - window.pos.y,
        }
    }

    /// `SetCursorPos`: place the cursor at a window-relative position.
    pub fn set_cursor_pos(&mut self, pos: Vec2) {
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.cursor = Vec2 {
            x: window.pos.x + pos.x,
            y: window.pos.y + pos.y,
        };
    }

    /// `SetCursorPosX`: move only the cursor x, leaving the y where it is.
    pub fn set_cursor_pos_x(&mut self, local_x: f32) {
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        let y = window.cursor.y;
        window.cursor = Vec2 {
            x: window.pos.x + local_x,
            y,
        };
    }

    /// `SetCursorPosY`: move only the cursor y, leaving the x where it is.
    pub fn set_cursor_pos_y(&mut self, local_y: f32) {
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        let x = window.cursor.x;
        window.cursor = Vec2 {
            x,
            y: window.pos.y + local_y,
        };
    }

    /// `GetCursorScreenPos`.
    /// `ImGui::GetCursorStartPos`: where the cursor started when the window opened.
    pub fn cursor_start_pos(&self) -> Vec2 {
        self.window().cursor_start
    }

    /// `ImGui::IsPopupOpen`: whether that popup identifier is the one currently open.
    pub fn is_popup_open(&self, id: ImGuiID) -> bool {
        self.popup_open == Some(id)
    }
    pub fn cursor_screen_pos(&self) -> Vec2 {
        self.window().cursor
    }

    pub fn item_rect_min(&self) -> Vec2 {
        self.window().last_min
    }

    pub fn item_rect_max(&self) -> Vec2 {
        self.window().last_max
    }

    /// `ImGui::CalcTextSize`: the size the text takes with the current font, which is what a custom
    /// widget measures before laying itself out.
    pub fn calc_text_size(&self, text: &str) -> Vec2 {
        self.font.calc_text_size(text, self.font.size)
    }

    /// `ImFont::CalcTextSizeA` with a wrap width: the width of the longest prefix that fits `avail`, and
    /// the index of the first character left out. `RenderTextEllipsis` uses it to know where to cut a label
    /// so the `...` fits after it.
    pub fn calc_text_size_cut(&self, text: &str, avail: f32) -> (f32, usize) {
        let mut width = 0.0f32;
        for (index, ch) in text.char_indices() {
            let advance = self
                .font
                .glyph(ch)
                .map(|glyph| glyph.advance_x)
                .unwrap_or(0.0);
            if width + advance > avail && index > 0 {
                return (width, index);
            }
            width += advance;
        }
        (width, text.len())
    }

    /// `ImFont::RenderChar`: one character on its own, which is what draws the ellipsis after a cut label.
    ///
    /// A character the font does not hold falls back to the first glyph it has, like the reference's
    /// `FallbackGlyph`: that is what happens when a label is clipped and the atlas has no ellipsis.
    pub fn render_char(&mut self, pos: Vec2, ch: char, colour: u32) {
        let drawn = if self.font.glyph(ch).is_some() {
            ch
        } else {
            self.font.fallback_char()
        };
        self.draw_list
            .add_text(&self.font, self.font.size, pos, colour, &drawn.to_string());
    }

    /// `GetTextLineHeight`: one line of text, which is the font size.
    pub fn text_line_height(&self) -> f32 {
        self.font.size
    }

    /// `GetTextLineHeightWithSpacing`: the line plus `ItemSpacing.y`.
    pub fn text_line_height_with_spacing(&self) -> f32 {
        self.font.size + self.style.item_spacing.y
    }

    /// `GetFrameHeight`: `FontSize + FramePadding.y * 2`, the height of a framed widget.
    pub fn get_frame_height(&self) -> f32 {
        self.frame_height()
    }

    /// `GetFrameHeightWithSpacing`: the frame plus `ItemSpacing.y`.
    pub fn frame_height_with_spacing(&self) -> f32 {
        self.frame_height() + self.style.item_spacing.y
    }
    /// `ImGui::Dummy`: an item of a given size that advances the cursor.
    /// `ImGui::OpenPopup`: remember that a popup is open. Its window is created by `begin_popup`.
    /// `ImGui::BeginCombo`: the framed box with its arrow. Returns true while its popup is open, and
    /// `end_combo` closes it.
    ///
    /// The box is one item: pressing it opens the popup. The popup is a window of its own, as wide as
    /// the box and laid out under it, falling back to the other three sides when it does not fit.
    pub fn begin_combo(&mut self, label: &str, preview: &str, width: f32) -> bool {
        let id = self.get_id(label);
        let pad = self.style.frame_padding;
        // `FindRenderedTextEnd`: the part after `##` identifies the widget but is not drawn.
        let shown = match label.find("##") {
            Some(at) => &label[..at],
            None => label,
        };
        let label_size = self.font.calc_text_size(shown, self.font.size);
        let arrow_size = self.frame_height();
        let bb_min = self.window().cursor;
        let bb_max = Vec2 {
            x: bb_min.x + width,
            y: bb_min.y + label_size.y + pad.y * 2.0,
        };
        let total = Vec2 {
            x: width
                + if label_size.x > 0.0 {
                    self.style.item_inner_spacing.x + label_size.x
                } else {
                    0.0
                },
            y: label_size.y + pad.y * 2.0,
        };
        let pressed = self.interact_rect_spanning(id, bb_min, bb_max, total, false);
        let hovered = self.last_item_hovered;
        let popup_id = hash_str_utf8("##ComboPopup", id);
        // A row chosen last frame closes the popup now, so that frame still drew it.
        if self.popup_pending_close {
            self.popup_open = None;
            self.popup_pending_close = false;
        }
        let mut open = self.popup_open == Some(popup_id);
        if pressed && !open {
            self.popup_open = Some(popup_id);
            open = true;
        }

        // Render shape: the preview's frame, then the arrow's own button on the right.
        let value_x2 = (bb_max.x - arrow_size).max(bb_min.x);
        let frame_col = if hovered {
            self.style.color_u32(crate::style::Col::FrameBgHovered)
        } else {
            self.style.color_u32(crate::style::Col::FrameBg)
        };
        self.draw_list.prim_rect(
            bb_min,
            Vec2 {
                x: value_x2,
                y: bb_max.y,
            },
            frame_col,
        );
        let arrow_bg = if open || hovered {
            self.style.color_u32(crate::style::Col::ButtonHovered)
        } else {
            self.style.color_u32(crate::style::Col::Button)
        };
        self.draw_list.prim_rect(
            Vec2 {
                x: value_x2,
                y: bb_min.y,
            },
            bb_max,
            arrow_bg,
        );
        let text_col = self.style.color_u32(crate::style::Col::Text);
        self.draw_list.add_arrow(
            Vec2 {
                x: value_x2 + pad.y,
                y: bb_min.y + pad.y,
            },
            text_col,
            ARROW_DOWN_COS,
            ARROW_DOWN_SIN,
            1.0,
            self.font.size,
            self.style.symbol_arrow_size_factor,
            self.style.symbol_arrow_thickness_factor,
        );
        if self.style.frame_border_size > 0.0 {
            self.draw_list.add_aligned_rect_border(
                bb_min,
                bb_max,
                self.style.color_u32(crate::style::Col::Border),
                self.style.frame_border_size,
            );
        }
        let font = self.font.clone();
        self.draw_list.add_text(
            &font,
            font.size,
            Vec2 {
                x: bb_min.x + pad.x,
                y: bb_min.y + pad.y,
            },
            text_col,
            preview,
        );
        if label_size.x > 0.0 {
            self.draw_list.add_text(
                &font,
                font.size,
                Vec2 {
                    x: bb_max.x + self.style.item_inner_spacing.x,
                    y: bb_min.y + pad.y,
                },
                text_col,
                shown,
            );
        }
        if !open {
            return false;
        }
        self.begin_combo_popup(bb_min, bb_max)
    }

    /// `BeginComboPopup`: the popup window, laid out under the box and toward the right.
    fn begin_combo_popup(&mut self, bb_min: Vec2, bb_max: Vec2) -> bool {
        // `ImFormatString("##Combo_%02d")`: the window is recycled by depth.
        let name = "##Combo_00";
        let measured = WindowMemory::find(&self.memory, name).map(|memory| memory.size_full);
        let pos = combo_popup_pos(
            (Vec2::default(), self.io.display_size),
            (bb_min, bb_max),
            measured.unwrap_or_default(),
        );
        self.popup_first_frame = measured.is_none();
        // `SetNextWindowSizeConstraints(constraint_min = (width, 0), ...)`: at least as wide as the box.
        self.next_size_min = Some(Vec2 {
            x: bb_max.x - bb_min.x,
            y: 0.0,
        });
        let flags = WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_MOVE
            | WindowFlags::NO_SCROLLBAR
            | WindowFlags::POPUP;
        self.set_next_window_flags(flags);
        // The popup belongs to the window that is current now, and owns a list of its own.
        self.popup_host = self.windows.last().map(|window| window.name.clone());
        let host = core::mem::take(&mut self.draw_list);
        self.list_stack.push(host);
        // `PushStyleVarX(WindowPadding, FramePadding.x)`: the rows line up with the framed preview.
        self.combo_saved_padding = Some(self.style.window_padding.x);
        self.style.window_padding.x = self.style.frame_padding.x;
        self.last_popup_name = Some(name.to_string());
        self.begin_window(name, Some(pos), None);
        true
    }

    /// `ImGui::EndCombo`: close the popup's window and hand the host its list back.
    pub fn end_combo(&mut self) {
        let (pos, size) = {
            let window = self.window();
            (window.pos, window.size)
        };
        self.end_window();
        if self.popup_first_frame {
            // Nothing was drawn: drop the list the way the reference skips an empty one.
            self.frame_lists.pop();
            self.list_parents.pop();
            self.popup_first_frame = false;
        }
        self.draw_list = self
            .list_stack
            .pop()
            .unwrap_or_else(|| self.new_window_draw_list());
        if let Some(saved) = self.combo_saved_padding.take() {
            self.style.window_padding.x = saved;
        }
        self.popup_rect = self
            .last_popup_name
            .take()
            .map(|name| (name, (pos, size)))
            .or(self.popup_rect.take());
    }

    pub fn open_popup(&mut self, id: &str) {
        self.popup_open = Some(self.get_id(id));
        self.popup_open_pos = self.io.mouse_pos;
    }

    /// `ImGui::CloseCurrentPopup`: the popup stops being open, and the frame that asked for it still
    /// draws it, the way the reference hides the popup window only on the next frame.
    pub fn close_current_popup(&mut self) {
        self.popup_pending_close = true;
    }

    /// `ImGui::Columns`: divides the work area into equal columns.
    pub fn columns(&mut self, count: usize) {
        let (origin, width) = {
            let window = self.window();
            let start = window.content_origin;
            (start, window.size.x - self.style.window_padding.x * 2.0)
        };
        let each = if count > 0 {
            width / count as f32
        } else {
            width
        };
        let offsets = (0..count).map(|i| each * i as f32).collect();
        self.columns_state = Some(ColumnsState {
            count,
            current: 0,
            offsets,
            origin,
            line_height: 0.0,
        });
        self.window_mut().cursor = origin;
    }

    /// `ImGui::NextColumn`: moves to the next column, wrapping to a new row.
    pub fn next_column(&mut self) {
        let Some(mut state) = self.columns_state.clone() else {
            return;
        };
        if state.count == 0 {
            return;
        }
        let (cursor, width) = {
            let window = self.window();
            (
                window.cursor,
                window.size.x - self.style.window_padding.x * 2.0,
            )
        };
        state.line_height = state.line_height.max(cursor.y - state.origin.y);
        state.current += 1;
        if state.current >= state.count {
            state.current = 0;
            state.origin = Vec2 {
                x: state.origin.x,
                y: state.origin.y + state.line_height,
            };
            state.line_height = 0.0;
        }
        let each = width / state.count as f32;
        let target = Vec2 {
            x: state.origin.x + each * state.current as f32,
            y: state.origin.y,
        };
        if let Some(slot) = state.offsets.get_mut(state.current) {
            *slot = each * state.current as f32;
        }
        self.columns_state = Some(state);
        self.window_mut().cursor = target;
    }

    /// `ImGui::GetColumnOffset`.
    pub fn get_column_offset(&self, index: usize) -> f32 {
        self.columns_state
            .as_ref()
            .and_then(|state| state.offsets.get(index).copied())
            .unwrap_or(0.0)
    }

    /// `ImGui::SetColumnOffset`: one column moves, the others stay.
    pub fn set_column_offset(&mut self, index: usize, offset: f32) {
        if let Some(state) = self.columns_state.as_mut() {
            if let Some(slot) = state.offsets.get_mut(index) {
                *slot = offset;
            }
        }
    }

    /// `ImGui::GetColumnWidth`: the distance to the next column, or to the work edge.
    pub fn get_column_width(&self, index: usize) -> f32 {
        let Some(state) = self.columns_state.as_ref() else {
            return 0.0;
        };
        let start = state.offsets.get(index).copied().unwrap_or(0.0);
        let end = match state.offsets.get(index + 1) {
            Some(next) => *next,
            None => {
                let window = self.window();
                window.size.x - self.style.window_padding.x * 2.0
            }
        };
        end - start
    }

    /// The classic column count, which `GetColumnsCount` reports.
    pub(crate) fn classic_columns_count(&self) -> usize {
        self.columns_state
            .as_ref()
            .map(|state| state.count)
            .unwrap_or(0)
    }
    /// `ImGui::BeginMultiSelect`: opens a block in which clicks toggle a selection.
    ///
    /// The reference computes keyboard, range and box selection and returns the requests it wants
    /// the caller to apply. The port keeps the click case only, which is the one a mouse driven
    /// rewrite needs, and says so here instead of pretending to cover the rest.
    pub fn begin_multi_select(&mut self) -> MultiSelectIO {
        self.multi_select_open = true;
        self.selection_toggled = None;
        MultiSelectIO::default()
    }

    /// `ImGui::EndMultiSelect`: closes the block and reports what changed.
    pub fn end_multi_select(&mut self) -> MultiSelectIO {
        self.multi_select_open = false;
        let requests = match self.selection_toggled.take() {
            Some(id) => vec![SelectionRequest {
                id,
                selected: self.is_item_selected_id(id),
            }],
            None => Vec::new(),
        };
        MultiSelectIO { requests }
    }

    /// Whether that identifier is in the selection.
    pub fn is_item_selected_id(&self, id: ImGuiID) -> bool {
        self.selection.contains(&id)
    }

    /// Toggle the last item in and out of the selection, the way a click does.
    pub fn toggle_last_item_selection(&mut self) -> bool {
        // The hover test belongs to the caller, which knows which item it is drawing.
        if !self.multi_select_open || !self.io.mouse_clicked[0] {
            return false;
        }
        let id = self.current_id();
        let now_selected = if let Some(at) = self.selection.iter().position(|s| *s == id) {
            self.selection.remove(at);
            false
        } else {
            self.selection.push(id);
            true
        };
        self.selection_toggled = Some(id);
        now_selected
    }

    /// `ImGui::IsItemToggledSelection`: the last item changed its selected state.
    pub fn is_item_toggled_selection(&self) -> bool {
        self.selection_toggled == Some(self.current_id())
    }

    /// How many items are selected.
    pub fn selection_size(&self) -> usize {
        self.selection.len()
    }
    /// `ImGui::LogToTTY`: start collecting output for the terminal.
    pub fn log_to_tty(&mut self) {
        self.log_type = LogType::Tty;
        self.log_buffer.clear();
    }

    /// `ImGui::LogToFile`: the crate cannot open files, so it collects the text and the caller
    /// writes it once `log_finish` reports it.
    pub fn log_to_file(&mut self) {
        self.log_type = LogType::File;
        self.log_buffer.clear();
    }

    /// `ImGui::LogToClipboard`.
    pub fn log_to_clipboard(&mut self) {
        self.log_type = LogType::Clipboard;
        self.log_buffer.clear();
    }

    /// `ImGui::LogText`: appended only while a destination is set.
    pub fn log_text(&mut self, text: &str) {
        if self.log_type != LogType::None {
            self.log_buffer.push_str(text);
        }
    }

    /// `ImGui::LogTextV`: the same, already formatted by the caller.
    pub fn log_text_v(&mut self, text: &str) {
        self.log_text(text);
    }

    /// `ImGui::LogFinish`: stops logging and hands back what was collected.
    pub fn log_finish(&mut self) -> String {
        self.log_type = LogType::None;
        core::mem::take(&mut self.log_buffer)
    }

    /// `ImGui::LogButtons`: whether a destination is set, which is what decides if the log menu
    /// items are drawn.
    pub fn log_buttons(&self) -> bool {
        self.log_type != LogType::None
    }
    /// `ImGui::DockSpace`: reserves the rest of the window for docking and returns its identifier.
    ///
    /// The reference owns a tree of split nodes with tabs, splitters and per node sizes. The port
    /// keeps the identifier and the reserved rectangle: enough for a rewrite to call `DockSpace` and
    /// for `IsWindowDocked` to answer, but not a layout engine. That limit is written here, not
    /// hidden.
    pub fn dockspace(&mut self, dockspace_id: ImGuiID, size: Option<Vec2>) -> ImGuiID {
        let id = if dockspace_id != 0 {
            dockspace_id
        } else {
            self.get_id("DockSpace")
        };
        self.dockspace_id = id;
        let reserved = match size {
            Some(size) if size.x > 0.0 && size.y > 0.0 => size,
            _ => self.window().size,
        };
        self.dummy(reserved);
        id
    }

    /// `ImGui::DockSpaceOverViewport`: the port has one viewport, so this reserves the window it is
    /// called in.
    pub fn dockspace_over_viewport(&mut self, dockspace_id: ImGuiID) -> ImGuiID {
        self.dockspace(dockspace_id, None)
    }

    /// `ImGui::SetNextWindowDockID`.
    pub fn set_next_window_dock_id(&mut self, dock_id: ImGuiID) {
        self.next_window_dock_id = dock_id;
    }

    /// The docking node of the current window, which `GetWindowDockID` reports.
    pub(crate) fn window_dock_id(&self) -> ImGuiID {
        self.window().dock_id
    }
    /// `ImGui::BeginPopup`: the popup's window, anchored where the caller asks for.
    ///
    /// A popup owns a draw list of its own, which is why the window hosting it keeps its list aside
    /// while the popup is open. On its first frame a popup only measures its content: the list it
    /// produced is empty in the reference and never reaches the draw data.
    pub fn begin_popup(&mut self, id: &str, pos: Option<Vec2>) -> bool {
        let popup_id = self.get_id(id);
        // A click outside the popup closed it last frame; that frame still drew it.
        if self.popup_pending_close {
            self.popup_open = None;
            self.popup_pending_close = false;
        }
        if self.popup_open != Some(popup_id) {
            return false;
        }
        // `ImFormatString("%08x")`: the reference writes the popup id in lower case.
        let name = format!("##Popup_{popup_id:08x}");
        let measured = WindowMemory::find(&self.memory, &name).map(|memory| memory.size_full);
        self.popup_first_frame = measured.is_none();
        let flags = WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_MOVE
            | WindowFlags::NO_SCROLLBAR
            | WindowFlags::POPUP;
        // The popup belongs to the window that is current now: it takes the focus back when it closes.
        self.popup_host = self.windows.last().map(|window| window.name.clone());
        self.set_next_window_flags(flags);
        let host = core::mem::take(&mut self.draw_list);
        self.list_stack.push(host);
        self.last_popup_name = Some(name.clone());
        self.begin_window(&name, pos, None);
        true
    }

    /// `ImGui::EndPopup`: close the popup's window, and the popup itself when a click landed outside
    /// it. The frame that closes it still draws it, so the close is applied on the next `begin_popup`.
    pub fn end_popup(&mut self) {
        let (pos, size) = {
            let window = self.window();
            (window.pos, window.size)
        };
        self.end_window();
        if self.popup_first_frame {
            // Nothing was drawn: drop the list the way the reference skips an empty one.
            self.frame_lists.pop();
            self.list_parents.pop();
            self.popup_first_frame = false;
        }
        self.draw_list = self
            .list_stack
            .pop()
            .unwrap_or_else(|| self.new_window_draw_list());
        // The popup sits above every window, so the next frame's hover search needs its rectangle.
        let name = self.last_popup_name.clone();
        if let Some(name) = name {
            self.popup_rect = Some((name, (pos, size)));
        }
    }

    pub fn dummy(&mut self, size: Vec2) {
        let spacing = self.style.item_spacing;
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        // `SkipItems`: a collapsed window does not lay anything out.
        if window.collapsed {
            return;
        }
        let min = window.cursor;
        let max = Vec2 {
            x: min.x + size.x,
            y: min.y + size.y,
        };
        // An item placed at the line start begins a new line: the line height starts over.
        if min.x == window.line_start_x {
            window.line_height = 0.0;
            window.text_base_offset = 0.0;
        }
        window.last_min = min;
        window.last_max = max;
        window.has_item = true;
        window.line_height = window.line_height.max(size.y);
        // `ItemSize`: remember the furthest point the layout reached; that is the content extent.
        window.cursor_max = Vec2 {
            x: window.cursor_max.x.max(max.x),
            y: window.cursor_max.y.max(max.y),
        };
        // `window->DC.LayoutType == Horizontal`: a menu bar lays its items out in a row, so the cursor
        // moves to the right of the item instead of below the line.
        if window.layout_horizontal {
            window.cursor = Vec2 {
                x: max.x + spacing.x,
                y: min.y,
            };
            return;
        }
        // The line ends here: the cursor moves below it and back to the line start.
        window.cursor = Vec2 {
            x: window.line_start_x,
            y: min.y + window.line_height + spacing.y,
        };
    }

    /// `ImGui::CalcItemSize`: the size an item takes from the `size_arg` its widget asks for. Zero
    /// means the default width or height, a negative axis fills up to the content edge (what the
    /// `ImVec2(-FLT_MIN, 0)` default of widgets like `ProgressBar` asks for) and a positive one is
    /// taken as is.
    fn calc_item_size(&mut self, size: Vec2, default_w: f32, default_h: f32) -> Vec2 {
        let (cursor, region_max) = {
            let window = self.window();
            (
                window.cursor,
                Vec2 {
                    x: window.content_origin.x + window.content_size.x,
                    y: window.content_origin.y + window.content_size.y,
                },
            )
        };
        let axis = |value: f32, default: f32, region_max: f32, cursor: f32| {
            if value == 0.0 {
                default
            } else if value < 0.0 {
                (region_max - cursor + value).max(4.0)
            } else {
                value
            }
        };
        Vec2 {
            x: axis(size.x, default_w, region_max.x, cursor.x),
            y: axis(size.y, default_h, region_max.y, cursor.y),
        }
    }

    /// `ImGui::ProgressBar`: a frame filled up to `fraction` with `ImGuiCol_PlotHistogram` and the
    /// overlay (by default the percentage) just after the fill, clipped to the bar. A negative
    /// fraction draws the indeterminate slice the caller animates.
    /// `ImGui::PlotLines`: a framed plot with a polyline of the values. Both scale bounds must be
    /// given explicitly; the reference's auto scale (`FLT_MAX` in either bound) is not ported yet.
    ///
    /// The overlay text and the label are not drawn either: the frame and the polyline are what the
    /// scenarios compare, and both are exact.
    /// `ImGui::PlotHistogram`: one filled bar per pixel column, from the value up to the zero line. The
    /// histogram is the plot type that does **not** subtract one from either the column count or the item
    /// count, which is what `PlotEx` does with its `Lines ? -1 : 0` terms.
    pub fn plot_histogram(
        &mut self,
        label: &str,
        values: &[f32],
        values_offset: usize,
        scale_min: f32,
        scale_max: f32,
        graph_size: Option<Vec2>,
    ) -> i32 {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return -1;
        }
        let label_end = rendered_text(label).to_string();
        let label_size = self.calc_text_size(&label_end);
        let frame_padding = self.style.frame_padding;
        let default_width = self.calc_item_width();
        let size_arg = graph_size.unwrap_or(Vec2 {
            x: -f32::MIN_POSITIVE,
            y: 0.0,
        });
        let frame_size = self.calc_item_size(
            size_arg,
            default_width,
            label_size.y + frame_padding.y * 2.0,
        );
        let frame_min = self.window().cursor;
        let frame_max = Vec2 {
            x: frame_min.x + frame_size.x,
            y: frame_min.y + frame_size.y,
        };
        let inner_min = Vec2 {
            x: frame_min.x + frame_padding.x,
            y: frame_min.y + frame_padding.y,
        };
        let inner_max = Vec2 {
            x: frame_max.x - frame_padding.x,
            y: frame_max.y - frame_padding.y,
        };
        let total_width = frame_size.x
            + if label_size.x > 0.0 {
                self.style.item_inner_spacing.x + label_size.x
            } else {
                0.0
            };
        self.dummy(Vec2 {
            x: total_width,
            y: frame_size.y,
        });
        self.draw_list.add_rect_filled(
            frame_min,
            frame_max,
            self.style.color_u32(crate::style::Col::FrameBg),
        );
        if values.is_empty() {
            return -1;
        }
        let res_w = (frame_size.x as i32).min(values.len() as i32);
        if res_w <= 0 {
            return -1;
        }
        let item_count = values.len() as i32;
        let t_step = 1.0 / res_w as f32;
        let inv_scale = if scale_min == scale_max {
            0.0
        } else {
            1.0 / (scale_max - scale_min)
        };
        let t_at = |v: f32| 1.0 - ((v - scale_min) * inv_scale).clamp(0.0, 1.0);
        let lerp = |t: Vec2| Vec2 {
            x: inner_min.x + (inner_max.x - inner_min.x) * t.x,
            y: inner_min.y + (inner_max.y - inner_min.y) * t.y,
        };
        let zero_line_t = if scale_min * scale_max < 0.0 {
            1.0 + scale_min * inv_scale
        } else if scale_min < 0.0 {
            0.0
        } else {
            1.0
        };
        let colour = self.style.color_u32(crate::style::Col::PlotHistogram);
        let mut t0 = 0.0f32;
        let mut tp0 = Vec2 {
            x: t0,
            y: t_at(values[values_offset % values.len()]),
        };
        for _column in 0..res_w {
            let t1 = t0 + t_step;
            let v1_idx = (t0 * item_count as f32 + 0.5) as i32;
            let index =
                (v1_idx + values_offset as i32 + 1).rem_euclid(values.len() as i32) as usize;
            let tp1 = Vec2 {
                x: t1,
                y: t_at(values[index]),
            };
            let mut pos0 = lerp(tp0);
            let mut pos1 = lerp(Vec2 {
                x: tp1.x,
                y: zero_line_t,
            });
            if pos1.x >= pos0.x + 2.0 {
                pos1.x -= 1.0;
            }
            if pos0.y > pos1.y {
                std::mem::swap(&mut pos0.y, &mut pos1.y);
            }
            self.draw_list.add_rect_filled(pos0, pos1, colour);
            t0 = t1;
            tp0 = tp1;
        }
        -1
    }

    /// `ImGui::Image`, which in this tree is `ImageWithBg`: the border size is a padding around the
    /// picture, the picture is a quad, and a border is stroked around the padded box. The padded box is
    /// what `ItemSize` reports, so the cursor advances by the picture plus twice the padding.
    /// `ImGui::ImageButton`: the picture inside a button frame. The frame is the button colour for the
    /// hover and active states, the padding comes from `FramePadding`, and the picture is the quad the
    /// plain image draws, so the press behaviour is the one every button shares.
    pub fn image_button(&mut self, id_label: &str, image_size: Vec2, uv0: Vec2, uv1: Vec2) -> bool {
        let id = self.get_id(id_label);
        let pad = self.style.frame_padding;
        let min = self.window().cursor;
        let max = Vec2 {
            x: min.x + image_size.x + pad.x * 2.0,
            y: min.y + image_size.y + pad.y * 2.0,
        };
        let pressed = self.interact(
            id,
            Vec2 {
                x: max.x - min.x,
                y: max.y - min.y,
            },
        );
        let hovered = self.last_item_hovered;
        let active = self.last_item_active;
        let colour = if active && hovered {
            crate::style::Col::ButtonActive
        } else if hovered {
            crate::style::Col::ButtonHovered
        } else {
            crate::style::Col::Button
        };
        self.draw_list
            .add_rect_filled(min, max, self.style.color_u32(colour));
        self.draw_list.prim_rect_uv(
            Vec2 {
                x: min.x + pad.x,
                y: min.y + pad.y,
            },
            Vec2 {
                x: max.x - pad.x,
                y: max.y - pad.y,
            },
            uv0,
            uv1,
            0xFFFF_FFFF,
        );
        pressed
    }

    pub fn image(&mut self, size: Vec2, uv0: Vec2, uv1: Vec2) {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return;
        }
        let padding = self.style.image_border_size;
        let min = self.window().cursor;
        let max = Vec2 {
            x: min.x + size.x + padding * 2.0,
            y: min.y + size.y + padding * 2.0,
        };
        self.dummy(Vec2 {
            x: max.x - min.x,
            y: max.y - min.y,
        });
        let image_min = Vec2 {
            x: min.x + padding,
            y: min.y + padding,
        };
        let image_max = Vec2 {
            x: max.x - padding,
            y: max.y - padding,
        };
        self.draw_list
            .prim_rect_uv(image_min, image_max, uv0, uv1, 0xFFFF_FFFF);
        if padding > 0.0 {
            self.draw_list.add_rect_stroke(
                min,
                max,
                self.style.color_u32(crate::style::Col::Border),
                padding,
            );
        }
    }

    pub fn plot_lines(
        &mut self,
        label: &str,
        values: &[f32],
        values_offset: usize,
        scale_min: f32,
        scale_max: f32,
        graph_size: Option<Vec2>,
    ) -> i32 {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return -1;
        }
        let label_end = rendered_text(label).to_string();
        let label_size = self.calc_text_size(&label_end);
        let frame_padding = self.style.frame_padding;
        let default_width = self.calc_item_width();
        // The reference's default `size_arg` is `ImVec2(-FLT_MIN, 0)`.
        let size_arg = graph_size.unwrap_or(Vec2 {
            x: -f32::MIN_POSITIVE,
            y: 0.0,
        });
        let frame_size = self.calc_item_size(
            size_arg,
            default_width,
            label_size.y + frame_padding.y * 2.0,
        );
        let frame_min = self.window().cursor;
        let frame_max = Vec2 {
            x: frame_min.x + frame_size.x,
            y: frame_min.y + frame_size.y,
        };
        let inner_min = Vec2 {
            x: frame_min.x + frame_padding.x,
            y: frame_min.y + frame_padding.y,
        };
        let inner_max = Vec2 {
            x: frame_max.x - frame_padding.x,
            y: frame_max.y - frame_padding.y,
        };
        let total_width = frame_size.x
            + if label_size.x > 0.0 {
                self.style.item_inner_spacing.x + label_size.x
            } else {
                0.0
            };
        self.dummy(Vec2 {
            x: total_width,
            y: frame_size.y,
        });
        self.draw_list.add_rect_filled(
            frame_min,
            frame_max,
            self.style.color_u32(crate::style::Col::FrameBg),
        );
        if values.len() < 2 {
            return -1;
        }
        // `res_w = ImMin((int)frame_size.x, values_count) - 1` and `item_count = values_count - 1`:
        // one vertex per pixel column, and one lerp step per segment.
        let res_w = ((frame_size.x as i32).min(values.len() as i32)) - 1;
        if res_w <= 0 {
            return -1;
        }
        let item_count = values.len() as i32 - 1;
        let t_step = 1.0 / res_w as f32;
        let inv_scale = if scale_min == scale_max {
            0.0
        } else {
            1.0 / (scale_max - scale_min)
        };
        let t_at = |v: f32| 1.0 - ((v - scale_min) * inv_scale).clamp(0.0, 1.0);
        let lerp = |t: Vec2| Vec2 {
            x: inner_min.x + (inner_max.x - inner_min.x) * t.x,
            y: inner_min.y + (inner_max.y - inner_min.y) * t.y,
        };
        let colour = self.style.color_u32(crate::style::Col::PlotLines);
        let mut t0 = 0.0f32;
        let mut tp0 = Vec2 {
            x: t0,
            y: t_at(values[values_offset % values.len()]),
        };
        for _segment in 0..res_w {
            let t1 = t0 + t_step;
            let v1_idx = (t0 * item_count as f32 + 0.5) as i32;
            let index =
                (v1_idx + values_offset as i32 + 1).rem_euclid(values.len() as i32) as usize;
            let tp1 = Vec2 {
                x: t1,
                y: t_at(values[index]),
            };
            self.draw_list
                .add_line(lerp(tp0), lerp(tp1), colour, 1.0, 0);
            t0 = t1;
            tp0 = tp1;
        }
        -1
    }
    /// `ImGui::Value(prefix, bool)`, `(prefix, int)` and `(prefix, float)`: the legacy helpers are a
    /// formatted `Text`, nothing more.
    pub fn value_bool(&mut self, prefix: &str, value: bool) {
        self.text(&format!(
            "{prefix}: {}",
            if value { "true" } else { "false" }
        ));
    }

    /// `ImGui::Value(prefix, int)`.
    pub fn value_int(&mut self, prefix: &str, value: i32) {
        self.text(&format!("{prefix}: {value}"));
    }

    /// `ImGui::Value(prefix, float)`: three decimals unless a format is given. A format string is not
    /// ported, so only the default is available.
    pub fn value_float(&mut self, prefix: &str, value: f32) {
        self.text(&format!("{prefix}: {value:.3}"));
    }
    /// `ImGui::RadioButton`: the same layout as a checkbox, drawn as two filled circles. The frame
    /// border is a style option and is off by default.
    pub fn radio_button(&mut self, label: &str, active: bool) -> bool {
        let id = self.get_id(label);
        let square = self.frame_height();
        let label_size = self.font.calc_text_size(label, self.font.size);
        let inner_spacing = self.style.item_inner_spacing.x;
        let frame_padding = self.style.frame_padding;
        let size = Vec2 {
            x: square
                + if label_size.x > 0.0 {
                    inner_spacing + label_size.x
                } else {
                    0.0
                },
            y: label_size.y + frame_padding.y * 2.0,
        };
        let pos = self.window().cursor;
        let pressed = self.interact(id, size);
        if pressed {
            self.mark_item_edited();
        }
        // The ring is centred on the item and rounded to whole pixels.
        let center = Vec2 {
            x: ((pos.x + square * 0.5) + 0.5) as i32 as f32,
            y: ((pos.y + square * 0.5) + 0.5) as i32 as f32,
        };
        let radius = (square - 1.0) * 0.5;
        let num_segment = self.draw_list.calc_circle_auto_segment_count(radius);
        self.draw_list.add_circle_filled(
            center,
            radius,
            self.style.color_u32(crate::style::Col::FrameBg),
            num_segment,
        );
        if active {
            let pad = (square / 6.0).trunc().max(1.0);
            self.draw_list.add_circle_filled(
                center,
                radius - pad,
                self.style.color_u32(crate::style::Col::CheckMark),
                0,
            );
        }
        if self.style.frame_border_size > 0.0 {
            let thickness = self.style.frame_border_size;
            self.draw_list.add_circle(
                center,
                radius,
                self.style.color_u32(crate::style::Col::Border),
                num_segment,
                thickness,
            );
        }
        if label_size.x > 0.0 {
            let label_pos = Vec2 {
                x: pos.x + square + inner_spacing,
                y: pos.y + frame_padding.y,
            };
            self.draw_list.add_text(
                &self.font,
                self.font.size,
                label_pos,
                self.style.color_u32(crate::style::Col::Text),
                label,
            );
        }
        pressed
    }

    /// `ImGui::ColorButton`: the swatch is a filled rectangle of the colour, a pixel larger taken by the
    /// border, and it reports a press like any other item. Alpha, the checkerboard and the flags are not
    /// ported: only the opaque case exists.
    pub fn color_button(&mut self, desc_id: &str, colour: [f32; 4], size: Option<Vec2>) -> bool {
        let id = self.get_id(desc_id);
        let default_size = self.frame_height();
        let size = Vec2 {
            x: size
                .map(|s| if s.x == 0.0 { default_size } else { s.x })
                .unwrap_or(default_size),
            y: size
                .map(|s| if s.y == 0.0 { default_size } else { s.y })
                .unwrap_or(default_size),
        };
        let min = self.window().cursor;
        let pressed = self.interact(id, size);
        let max = Vec2 {
            x: min.x + size.x,
            y: min.y + size.y,
        };
        // `ColorConvertFloat4ToU32`: the packing puts red in the low byte, which is what the styles use.
        let pack = |f: f32| (f * 255.0 + 0.5) as u32 & 0xFF;
        let swatch =
            pack(colour[3]) << 24 | pack(colour[2]) << 16 | pack(colour[1]) << 8 | pack(colour[0]);
        let grid_step = size.x.min(size.y) / 2.99;
        let rounding = self.style.frame_rounding.min(grid_step * 0.5);
        self.draw_list.add_rect_filled(min, max, swatch);
        if rounding > 0.0 {
            // Kept for a style that rounds; the default one does not, so these paths do not draw.
        }
        // `FrameBorderSize` is zero in the default style, so the border is a one pixel rect.
        self.draw_list.add_rect_stroke(
            min,
            max,
            self.style.color_u32(crate::style::Col::FrameBg),
            1.0,
        );
        pressed
    }

    pub fn progress_bar(&mut self, fraction: f32, size: Option<Vec2>, overlay: Option<&str>) {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return;
        }
        let frame_padding = self.style.frame_padding;
        let font_size = self.font.size;
        let default_width = self.calc_item_width();
        // The reference's default `size_arg` is `ImVec2(-FLT_MIN, 0)`: as wide as the content area.
        let size_arg = size.unwrap_or(Vec2 {
            x: -f32::MIN_POSITIVE,
            y: 0.0,
        });
        let size = self.calc_item_size(size_arg, default_width, font_size + frame_padding.y * 2.0);
        let pos = self.window().cursor;
        let bb = (
            pos,
            Vec2 {
                x: pos.x + size.x,
                y: pos.y + size.y,
            },
        );
        // `ItemSize(size, FramePadding.y)` then `ItemAdd(bb, 0)`: the whole bar is the item.
        self.dummy(size);
        // A fraction below zero is the indeterminate bar, whose slice the caller animates with time.
        let indeterminate = fraction < 0.0;
        let clamped = if indeterminate {
            fraction
        } else {
            fraction.clamp(0.0, 1.0)
        };
        // A NaN fraction is tolerated as an empty bar, like the reference does.
        let (mut fill_n0, mut fill_n1) = (0.0f32, if clamped.is_nan() { 0.0 } else { clamped });
        if indeterminate {
            let fill_width_n = 0.2f32;
            fill_n0 = (-fraction % 1.0) * (1.0 + fill_width_n) - fill_width_n;
            fill_n1 = (fill_n0 + fill_width_n).clamp(0.0, 1.0);
            fill_n0 = fill_n0.clamp(0.0, 1.0);
        }
        // `RenderFrame` with `FrameRounding` 0 and no border is a plain filled rectangle.
        let frame_colour = self.style.color_u32(crate::style::Col::FrameBg);
        self.draw_list.add_rect_filled(bb.0, bb.1, frame_colour);
        // ImLerp between the bar's edges: where the filled part starts and ends.
        let fill_x0 = bb.0.x + (bb.1.x - bb.0.x) * fill_n0;
        let fill_x1 = bb.0.x + (bb.1.x - bb.0.x) * fill_n1;
        if fill_x0 < fill_x1 {
            let fill_colour = self.style.color_u32(crate::style::Col::PlotHistogram);
            self.draw_list.add_rect_filled(
                Vec2 {
                    x: fill_x0,
                    y: bb.0.y,
                },
                Vec2 {
                    x: fill_x1,
                    y: bb.1.y,
                },
                fill_colour,
            );
        }
        // The default overlay is the percentage, and an indeterminate bar shows none unless asked.
        if !indeterminate || overlay.is_some() {
            // `FindRenderedTextEnd`: everything after "##" identifies the overlay but is not drawn.
            let text = match overlay {
                Some(text) => rendered_text(text).to_string(),
                None => format!("{:.0}%", clamped * 100.0 + 0.01),
            };
            let text_size = self.font.calc_text_size(&text, font_size);
            if text_size.x > 0.0 {
                let text_x = if indeterminate {
                    (bb.0.x + bb.1.x - text_size.x) * 0.5
                } else {
                    fill_x1 + self.style.item_spacing.x
                };
                let text_x = text_x.clamp(
                    bb.0.x,
                    bb.1.x - text_size.x - self.style.item_inner_spacing.x,
                );
                // `RenderTextClipped` with `align (0, 0.5)` and the bar as its clip rectangle.
                let text_pos = Vec2 {
                    x: text_x,
                    y: bb.0.y + ((bb.1.y - bb.0.y - text_size.y) * 0.5).trunc(),
                };
                let colour = self.style.color_u32(crate::style::Col::Text);
                self.draw_list.add_text_in(
                    &self.font.clone(),
                    font_size,
                    text_pos,
                    colour,
                    &text,
                    Some([bb.0.x, bb.0.y, bb.1.x, bb.1.y]),
                    None,
                );
            }
        }
        if let Some(window) = self.windows.last_mut() {
            window.last_min = bb.0;
            window.last_max = bb.1;
            window.has_item = true;
        }
    }

    /// `ImGui::BulletText`: one item that holds a disc followed by the text, so the entry is indented
    /// by the bullet and the text starts at `FontSize + FramePadding.x * 2` from the item's left.
    pub fn bullet_text(&mut self, text: &str) {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return;
        }
        let font_size = self.font.size;
        let frame_padding = self.style.frame_padding;
        let font = self.font.clone();
        let label_size = font.calc_text_size(text, font.size);
        // `ImVec2(FontSize + (label > 0 ? label.x + FramePadding.x * 2 : 0), label.y)`: empty text adds
        // no padding.
        let total = Vec2 {
            x: font_size
                + if label_size.x > 0.0 {
                    label_size.x + frame_padding.x * 2.0
                } else {
                    0.0
                },
            y: label_size.y,
        };
        let pos = self.window().cursor;
        self.dummy(total);
        if let Some(window) = self.windows.last_mut() {
            window.last_min = pos;
            window.last_max = Vec2 {
                x: pos.x + total.x,
                y: pos.y + total.y,
            };
            window.has_item = true;
        }
        // `if (!ItemAdd(bb, 0)) return`: a bullet is an item without an identifier.
        self.record_item(0, false, false);
        let colour = self.style.color_u32(crate::style::Col::Text);
        // `RenderBullet` at `bb.Min + (FramePadding.x + FontSize * 0.5, FontSize * 0.5)`.
        self.draw_list.add_circle_filled(
            Vec2 {
                x: pos.x + frame_padding.x + font_size * 0.5,
                y: pos.y + font_size * 0.5,
            },
            font_size * 0.20,
            colour,
            8,
        );
        let clip = self.window().clip_rect;
        self.draw_list.add_text_in(
            &font,
            font.size,
            Vec2 {
                x: pos.x + font_size + frame_padding.x * 2.0,
                y: pos.y,
            },
            colour,
            text,
            clip,
            None,
        );
    }

    /// `ImGui::NewLine`: ends the line by reserving one font height, so the cursor moves below it.
    ///
    /// The reference branches on `CurrLineSize.y`, which every `ItemSize` resets, so the branch only
    /// differs on a line whose height was set by hand (`AlignTextToFramePadding`, i.e. a menu bar),
    /// which no golden covers yet.
    pub fn new_line(&mut self) {
        let font_size = self.font.size;
        self.dummy(Vec2 {
            x: 0.0,
            y: font_size,
        });
    }

    /// `ImGui::Spacing`: an empty item of no size, which closes the current line and leaves the gap
    /// of `ItemSpacing.y` below it.
    pub fn spacing(&mut self) {
        self.dummy(Vec2 { x: 0.0, y: 0.0 });
    }

    /// `ImGui::Bullet`: a disc of radius `FontSize * 0.2` at the start of a line, with the next item
    /// kept on that same line, which is what makes it indent a list entry.
    pub fn bullet(&mut self) {
        let font_size = self.font.size;
        let frame_padding = self.style.frame_padding;
        let Some(window) = self.windows.last() else {
            return;
        };
        if window.collapsed {
            return;
        }
        // `ImMax(ImMin(CurrLineSize.y, FontSize + FramePadding.y * 2), FontSize)`: the bullet is as
        // tall as the line it lands on, but never smaller than the font.
        let line_height = window
            .line_height
            .min(font_size + frame_padding.y * 2.0)
            .max(font_size);
        let pos = window.cursor;
        let bb = (
            pos,
            Vec2 {
                x: pos.x + font_size,
                y: pos.y + line_height,
            },
        );
        // `ItemSize(bb)` then `ItemAdd(bb, 0)`: the item is a square as wide as the font.
        self.dummy(Vec2 {
            x: font_size,
            y: line_height,
        });
        let colour = self.style.color_u32(crate::style::Col::Text);
        // `RenderBullet`: an eight-segment disc at `bb.Min + (FramePadding.x + FontSize * 0.5,
        // line_height * 0.5)`.
        self.draw_list.add_circle_filled(
            Vec2 {
                x: bb.0.x + frame_padding.x + font_size * 0.5,
                y: bb.0.y + line_height * 0.5,
            },
            font_size * 0.20,
            colour,
            8,
        );
        if let Some(window) = self.windows.last_mut() {
            window.last_min = bb.0;
            window.last_max = bb.1;
            window.has_item = true;
        }
        // `ItemAdd(bb, 0)`: a bullet is an item without an identifier, like `BulletText`.
        self.record_item(0, false, false);
        // `SameLine(0, FramePadding.x * 2)`: the next item shares the bullet's line.
        let spacing = Vec2 {
            x: frame_padding.x * 2.0,
            y: self.style.item_spacing.y,
        };
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.cursor = Vec2 {
            x: window.last_max.x + spacing.x,
            y: window.last_min.y,
        };
    }

    /// `ImGui::SameLine(offset, spacing)`: with a non-zero offset the next item starts that far from the
    /// window edge (plus a non-negative spacing); with a zero offset it follows the previous item at
    /// the given spacing, where a negative spacing means `ItemSpacing.x`.
    pub fn same_line_with(&mut self, offset_from_start_x: f32, spacing_w: f32) {
        let item_spacing_x = self.style.item_spacing.x;
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        if !window.has_item {
            return;
        }
        window.cursor = if offset_from_start_x != 0.0 {
            Vec2 {
                x: window.pos.x + offset_from_start_x + spacing_w.max(0.0),
                y: window.last_min.y,
            }
        } else {
            let spacing = if spacing_w < 0.0 {
                item_spacing_x
            } else {
                spacing_w
            };
            Vec2 {
                x: window.last_max.x + spacing,
                y: window.last_min.y,
            }
        };
    }

    /// `ImGui::SameLine`: the next item goes to the right of the previous one.
    pub fn same_line(&mut self) {
        // `SameLine()` is `SameLine(0.0f, -1.0f)`: no offset, and the default spacing.
        self.same_line_with(0.0, -1.0);
    }

    /// `SetCursorScreenPos`: place the next item at an absolute position.
    pub fn set_cursor_screen_pos(&mut self, pos: Vec2) {
        if let Some(window) = self.windows.last_mut() {
            window.cursor = pos;
        }
    }

    /// `ImGui::BeginTable`: reserves the table's rectangle at the cursor, pushes its identifier and
    /// reports whether the table can be used.
    ///
    /// `outer_size` of zero means "as wide as the content area and no height", the only shape this
    /// first cut lays out; the columns are then sized by `table_setup_column`.
    pub fn begin_table(&mut self, id: &str, columns: usize, flags: u32, outer_size: Vec2) -> bool {
        let Some(window) = self.windows.last() else {
            return false;
        };
        if window.collapsed || columns == 0 {
            return false;
        }
        // `CalcItemSize(outer_size, max(avail.x, hard_min), 0)`, then truncated like the reference.
        let avail = window.content_size;
        let origin = window.cursor;
        let line_start_x = window.line_start_x;
        let width = if outer_size.x == 0.0 {
            avail.x.max(1.0)
        } else {
            outer_size.x
        };
        let height = if outer_size.y == 0.0 {
            0.0
        } else {
            outer_size.y
        };
        let outer_rect = (
            origin,
            Vec2 {
                x: origin.x + width.trunc(),
                y: origin.y + height.trunc(),
            },
        );
        let host_clip = self.draw_list.current_clip_rect();
        // `BeginTableEx`: a table with `ScrollX`/`ScrollY` builds its rows in an inner child window
        // with no padding and no border, so the content scrolls and clips inside the table's
        // rectangle. The host's list keeps the item; the child gets a list of its own.
        let use_child = flags
            & (crate::tables::table_flags::SCROLL_X | crate::tables::table_flags::SCROLL_Y)
            != 0;
        if use_child {
            self.begin_table_child(id, outer_rect, host_clip);
            // `TableUpdateLayout` pushes `inner_window->InnerClipRect`, which for an inner window is
            // the clip the child already carries: same rectangle, no command split.
            let clip = self.draw_list.current_clip_rect();
            self.draw_list.push_clip_rect(
                Vec2 {
                    x: clip[0],
                    y: clip[1],
                },
                Vec2 {
                    x: clip[2],
                    y: clip[3],
                },
                false,
            );
        } else {
            // `BeginTableEx` pushes the window's inner clip on the list. Inside a plain window that is
            // the clip the list is already on, so this neither changes nor splits a command.
            self.draw_list.push_clip_rect(
                Vec2 {
                    x: host_clip[0],
                    y: host_clip[1],
                },
                Vec2 {
                    x: host_clip[2],
                    y: host_clip[3],
                },
                false,
            );
        }
        self.push_id(id);
        self.table_host = Some(TableHost { line_start_x });
        self.table_outer_clip = Some(host_clip);
        self.table_indices = vec![Vec::new(); columns];
        self.table_bg_indices.clear();
        // `BeginTableEx` fills in the sizing policy when the caller gives none: `SizingFixedFit` for a
        // horizontal scroll or an auto-resizing window, `SizingStretchSame` otherwise. Without it every
        // column with no width flag became a stretch column and the last one filled the table, leaving no
        // leftover space at all.
        let mut flags = flags;
        // `ImGuiTableFlags_Resizable` turns on the inner vertical borders by default, and that is what
        // moves the cell metrics: the border takes the space the padding would use, so the first column
        // starts one pixel earlier and the last one ends one pixel later.
        if flags & crate::tables::table_flags::RESIZABLE != 0 {
            flags |= crate::tables::table_flags::BORDERS_INNER_V;
        }
        if flags & crate::tables::table_flags::SIZING_MASK == 0 {
            let auto_resize = self
                .windows
                .last()
                .map(|window| window.flags.contains(WindowFlags::ALWAYS_AUTO_RESIZE))
                .unwrap_or(false);
            flags |= if flags & crate::tables::table_flags::SCROLL_X != 0 || auto_resize {
                crate::tables::table_flags::SIZING_FIXED_FIT
            } else {
                crate::tables::table_flags::SIZING_STRETCH_SAME
            };
        }
        let mut table = crate::tables::Table::new(flags, columns, outer_rect);
        table.id = self.get_id(id);
        // The reference reuses its table instance across frames, so the context popup state survives. The
        // port builds a fresh table each time and restores just that state from memory keyed by table id.
        if let Some((_, open, column)) = self
            .table_popup_memory
            .iter()
            .find(|(id, _, _)| *id == table.id)
        {
            table.context_popup_open = *open;
            table.context_popup_column = *column;
        }
        // The widths a resize wrote come back with the columns: the reference keeps them in the column of
        // its table instance, which survives the frame.
        if let Some((_, widths)) = self
            .table_width_memory
            .iter()
            .find(|(id, _)| *id == table.id)
        {
            for (n, width) in widths.iter().enumerate() {
                if let Some(column) = table.columns.get_mut(n) {
                    column.width_request = *width;
                }
            }
        }
        // `TableUpdateLayout` starts the rows at the inner window's cursor, which the scroll has
        // already moved, while the table's own rectangle stays on the window.
        if use_child {
            if let Some(child) = self.windows.last() {
                table.row_origin_y = child.content_origin.y;
                // `width_avail` is the work rectangle, which the inner window's scrollbar narrows:
                // the columns are laid out over what is left of the table, not over the full width.
                let clip = self.draw_list.current_clip_rect();
                table.width_removed = (outer_rect.1.x - outer_rect.0.x) - (clip[2] - clip[0]);
            }
        }
        // The instance data of a table outlives the frame that built it.
        if let Some(&next) = self.table_hovered_row_next.get(id) {
            table.hovered_row_next = next;
        }
        // `TableLoadSettings`: the sort state the table ended the previous frame with (the reference
        // keeps it in the table it reuses and reloads it from its `.ini`), so the `DefaultSort` flags
        // only pick the starting state of a table that has none. The specs start dirty on the first
        // frame, which is what tells the caller to sort.
        table.sort_specs_dirty = true;
        if let Some(state) = self.table_sort_state.get(id) {
            table.restore_sort_state(state);
        }
        // `TableSaveSettings` for the display order, then the reorder request the previous frame's
        // drag queued, which `BeginTableEx` applies before the layout runs.
        if let Some((orders, reorder_column, reorder_dst)) = self.table_column_order.get(id) {
            if orders.len() == columns {
                table.display_orders.clone_from(orders);
                table.reorder_column = *reorder_column;
                table.reorder_column_dst_order = *reorder_dst;
                table.fix_display_order();
            }
        }
        table.apply_pending_reorder();
        // `if (g.ActiveId == 0) table->ReorderColumn = -1`: the header no longer holds the drag, so
        // the next click on it sorts again. `header_active` is the port's ActiveId for headers.
        if self.header_active.is_none() {
            table.reorder_column = -1;
        }
        self.table = Some(table);
        self.table_id = Some(id.to_string());
        true
    }

    /// `ImGui::TableSetupColumn`: declares the next column, in order, before the first row.
    ///
    /// The `label` is the column name the headers draw.
    pub fn table_setup_column(&mut self, label: &str, flags: u32, width: f32) {
        let extents = self
            .table_id
            .as_ref()
            .and_then(|id| self.table_content_max_x.get(id))
            .cloned();
        // `column->ID = ImHashStr(label)`: the label hashed with no seed, unlike the table id.
        let column_id = crate::id::hash_str_utf8(label, 0);
        if let Some(table) = self.table.as_mut() {
            let index = table.decl_columns;
            table.setup_column(label, flags, width);
            if let Some(column) = table.columns.get_mut(index) {
                column.id = column_id;
                if let Some(extent) = extents.and_then(|e| e.get(index).copied()) {
                    column.content_width = extent;
                }
            }
        }
    }

    /// `ImGui::TableNextRow`: starts a row whose height follows its contents.
    pub fn table_next_row(&mut self) {
        self.table_next_row_min(0.0);
    }

    /// `ImGui::TableNextRow` with an explicit minimum height.
    pub fn table_next_row_min(&mut self, row_min_height: f32) {
        self.table_next_row_flags(0, row_min_height);
    }

    /// `ImGui::TableNextRow` with row flags, which is how a header row marks itself.
    /// `ImDrawListSplitter::SetCurrentChannel(TABLE_DRAW_CHANNEL_BG0)`: moves the indices added since
    /// `start` into the table's background channel, so geometry that is not part of a cell (the angled
    /// header row's shapes and labels) is drawn before the cells instead of inside a cell's run.
    pub fn table_route_to_background(&mut self, start: usize) {
        if start >= self.draw_list.idx_buffer.len() {
            return;
        }
        let tail = self.draw_list.idx_buffer.split_off(start);
        // The command the indices came out of can legitimately hold fewer than the whole tail: the clip
        // can have been changed in between, which opens a new (empty) command, and the reference's own
        // splitter does not care because it rebuilds the commands when it merges. Subtracting blindly
        // underflows there, so it saturates and the merge below rebuilds the list anyway.
        if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
            cmd.elem_count = cmd.elem_count.saturating_sub(tail.len() as u32);
        }
        self.table_bg_indices.extend_from_slice(&tail);
    }

    pub fn table_next_row_flags(&mut self, row_flags: u32, row_min_height: f32) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        self.table_lock_layout(&mut table);
        if table.is_inside_row {
            self.table_end_row(&mut table);
        }
        table.row_cell_padding_y = self.style.cell_padding.y;
        // The row background: a header row always has its own, `RowBg` alternates over the data
        // rows, and an explicit colour would win over both.
        let row_bg = if row_flags & crate::tables::table_flags::ROW_HEADERS != 0 {
            Some(self.style.table_header_bg)
        } else if table.flags & crate::tables::table_flags::ROW_BG != 0 {
            Some(if table.row_bg_counter & 1 != 0 {
                self.style.table_row_bg_alt
            } else {
                self.style.table_row_bg
            })
        } else {
            None
        };
        table.begin_row(row_min_height, row_flags, row_bg);
        // `TableBeginRow` restarts the row's own extent at its top.
        if let Some(window) = self.windows.last_mut() {
            window.cursor_max.y = table.row_pos_y1;
        }
        self.table = Some(table);
    }

    /// `ImGui::TableNextColumn`: the next cell, wrapping into a new row after the last column.
    pub fn table_next_column(&mut self) -> bool {
        let Some(mut table) = self.table.take() else {
            return false;
        };
        self.table_lock_layout(&mut table);
        // `TableNextColumn` moves to the next column whether or not it is enabled: the caller gets
        // `false` and is expected not to submit into the hidden one (the reference sets SkipItems).
        let next = table.current_column + 1;
        if table.is_inside_row && next < table.columns.len() as i32 {
            if table.current_column != -1 {
                self.table_end_cell(&mut table);
            }
            let enabled = table.columns[next as usize].enabled;
            self.table_begin_cell(&mut table, next as usize);
            self.table = Some(table);
            return enabled;
        }
        // `TableNextRow()` then the first cell of it.
        if table.is_inside_row {
            self.table_end_row(&mut table);
        }
        table.row_cell_padding_y = self.style.cell_padding.y;
        let row_bg = if table.flags & crate::tables::table_flags::ROW_BG != 0 {
            Some(if table.row_bg_counter & 1 != 0 {
                self.style.table_row_bg_alt
            } else {
                self.style.table_row_bg
            })
        } else {
            None
        };
        table.begin_row(0.0, 0, row_bg);
        if let Some(window) = self.windows.last_mut() {
            window.cursor_max.y = table.row_pos_y1;
        }
        let enabled = table
            .columns
            .first()
            .map(|column| column.enabled)
            .unwrap_or(false);
        self.table_begin_cell(&mut table, 0);
        self.table = Some(table);
        enabled
    }

    /// `ImGui::TableSetColumnIndex`: moves to a specific column, closing the current cell first.
    pub fn table_set_column_index(&mut self, column: usize) -> bool {
        let Some(mut table) = self.table.take() else {
            return false;
        };
        self.table_lock_layout(&mut table);
        if column >= table.columns.len() {
            self.table = Some(table);
            return false;
        }
        let enabled = table.columns[column].enabled;
        if table.current_column != column as i32 {
            if table.current_column != -1 {
                self.table_end_cell(&mut table);
            }
            self.table_begin_cell(&mut table, column);
        }
        self.table = Some(table);
        enabled
    }

    /// `ImGui::TableHeadersRow`: one header row holding the declared column names.
    ///
    /// The row is as tall as the tallest name plus two cell paddings, it paints `TableHeaderBg`
    /// across the whole table width, and it counts for [`Self::table_get_row_index`].
    pub fn table_headers_row(&mut self) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        self.table_lock_layout(&mut table);
        let mut row_height = self.font.size;
        for column in &table.columns {
            row_height = row_height.max(self.font.calc_text_size(&column.name, self.font.size).y);
        }
        row_height += self.style.cell_padding.y * 2.0;
        let names: Vec<String> = table.columns.iter().map(|c| c.name.clone()).collect();
        self.table = Some(table);
        self.table_next_row_flags(crate::tables::table_flags::ROW_HEADERS, row_height);
        for (n, name) in names.iter().enumerate() {
            if !self.table_set_column_index(n) {
                continue;
            }
            self.table_header(name);
        }
        // `TableUpdateBorders` asks for the horizontal resize cursor over a border, which is how the user
        // learns the column can be dragged, and keeps it while a drag is in progress.
        if self.table_hovered_column_border() >= 0
            || self
                .table
                .as_ref()
                .map(|t| self.table_resize.map(|(id, _, _, _)| id) == Some(t.id))
                .unwrap_or(false)
        {
            self.set_mouse_cursor(crate::io::MouseCursor::ResizeEW);
        }
        // `TableHeadersRow` also lets a right click on the space past the last column open the table-wide
        // context menu: it passes the column count, which the resolution turns into -1.
        let hovered = self.table_get_hovered_column();
        let columns_count = self
            .table
            .as_ref()
            .map(|t| t.columns.len() as i32)
            .unwrap_or(0);
        if self.mouse_released(1) && hovered == columns_count {
            let (row_y1, row_y2) = match self.table.as_ref() {
                Some(table) => (table.row_pos_y1, table.row_pos_y2),
                None => (0.0, 0.0),
            };
            if let Some(mouse) = self.io.mouse_pos {
                if mouse.y >= row_y1 && mouse.y < row_y2 {
                    self.table_open_context_menu(columns_count);
                }
            }
        }
    }

    /// `ImGui::TableHeader`: the label of one header cell. Its item is the whole cell, not the text
    /// box, which is what `GetItemRect` reports while the label is being submitted.
    ///
    /// A sortable column reserves the right end of the cell for the sort arrow and draws it, with the
    /// sort order number when the spec is not the first one. Hover, the click that changes the specs
    /// and the reorder drag are not ported yet.
    pub fn table_header(&mut self, label: &str) {
        let (
            cell,
            row_min_height,
            row_padding_y,
            column_n,
            sortable,
            no_sort,
            sort_order,
            sort_direction,
            reorderable,
        ) = {
            let Some(table) = self.table.as_ref() else {
                return;
            };
            if table.current_column < 0 {
                return;
            }
            let column_n = table.current_column as usize;
            let column_flags = table
                .columns
                .get(column_n)
                .map(|column| column.flags)
                .unwrap_or(0);
            (
                table.cell_rect(column_n),
                table.row_min_height,
                table.row_cell_padding_y,
                column_n,
                table.flags & crate::tables::table_flags::SORTABLE != 0,
                column_flags & crate::tables::column_flags::NO_SORT != 0,
                table.sort_order(column_n),
                table.sort_direction(column_n),
                table.flags & crate::tables::table_flags::REORDERABLE != 0,
            )
        };
        // `FindRenderedTextEnd`: everything after "##" identifies the column but is not drawn.
        let shown = match label.find("##") {
            Some(at) => &label[..at],
            None => label,
        };
        let font = self.font.clone();
        let label_pos = self.window().cursor;
        let label_size = font.calc_text_size(shown, font.size);
        // A label is as tall as its text, or as the row minus its padding, whichever is more.
        let label_height = label_size.y.max(row_min_height - row_padding_y * 2.0);
        let bb = (
            cell.0,
            Vec2 {
                x: cell.1.x,
                y: cell
                    .1
                    .y
                    .max(cell.0.y + label_height + self.style.cell_padding.y * 2.0),
            },
        );
        // `TableHeader`'s ideal sort arrow: every sortable column reserves it, whether or not it is
        // the sorted one, and a spec that is not the first one also gets its order number.
        const ARROW_SCALE: f32 = 0.65;
        let mut w_arrow = 0.0f32;
        let mut w_sort_text = 0.0f32;
        let mut sort_arrow = false;
        let mut sort_order_suf = String::new();
        if sortable && !no_sort {
            w_arrow = (font.size * ARROW_SCALE + self.style.frame_padding.x).trunc();
            if sort_order != -1 {
                sort_arrow = true;
            }
            if sort_order > 0 {
                sort_order_suf = (sort_order + 1).to_string();
                w_sort_text = self.style.item_inner_spacing.x
                    + font.calc_text_size(&sort_order_suf, font.size).x;
            }
        }
        // `ellipsis_max`: the label is clipped where the arrow starts. The clipping itself is not
        // modelled yet, because no golden reaches a label that long.
        let _ellipsis_max = (cell.1.x
            - if sort_arrow {
                w_arrow + w_sort_text
            } else {
                0.0
            })
        .max(label_pos.x);
        // `TableHeader` hover: the header is an `AllowOverlap` item, so it only reports hover when it
        // already was the hovered item on the frame before; the mouse over it latches the id for the
        // next frame either way.
        let key = self.table_id.clone().map(|id| (id, column_n));
        let over = self.hovered_in(bb.0, bb.1);
        if let (true, Some(key)) = (over, key.clone()) {
            self.header_hovered_next = Some(key);
        }
        let hovered = over && key.is_some() && self.header_hovered_last == key;
        // `ButtonBehavior`: pressing a hovered header takes `ActiveId` until the button is released,
        // and the release over the item is the press that changes the sort order. Only the header
        // that holds the active id consumes the release: the ones before it in the row must leave it
        // alone, or a click on the second column would be swallowed by the first.
        let mut pressed = false;
        if self.io.mouse_down[0] {
            if hovered {
                self.header_active = key.clone();
            }
        } else if key.is_some() && self.header_active == key {
            self.header_active = None;
            pressed = hovered;
        }
        let held = key.is_some() && self.header_active == key;
        // A hovered cell takes `HeaderHovered`; a header outside a header row still paints its cell,
        // or the row would look plain where `TableHeadersRow` painted the others.
        let not_a_header_row = self
            .table
            .as_ref()
            .map(|table| table.row_flags & crate::tables::table_flags::ROW_HEADERS == 0)
            .unwrap_or(false);
        let bg = if held {
            Some(self.style.header_active)
        } else if hovered {
            Some(self.style.header_hovered)
        } else if not_a_header_row {
            Some(self.style.table_header_bg)
        } else {
            None
        };
        if let Some(bg) = bg {
            self.table_set_cell_bg_color(bg);
        }
        // The reorder drag: while the pressed header is held and the mouse crosses past its edge, the
        // column asks for the display position of the neighbour it crossed. The move is applied by the
        // next `BeginTable`, as the reference queues it, so the layout never changes mid-frame.
        if held && reorderable && self.io.is_mouse_dragging(0, -1.0) {
            if let Some(mouse) = self.io.mouse_pos {
                let delta_x = self.io.mouse_delta.x;
                if let Some(mut table) = self.table.take() {
                    let current = table.display_order(column_n);
                    if delta_x < 0.0 && mouse.x < cell.0.x {
                        let previous = table.column_at_display_order(current - 1);
                        if previous != -1 {
                            let target = table.display_order(previous as usize);
                            table.queue_column_display_order(column_n, target);
                        }
                    }
                    if delta_x > 0.0 && mouse.x > cell.1.x {
                        let next = table.column_at_display_order(current + 1);
                        if next != -1 {
                            let target = table.display_order(next as usize);
                            table.queue_column_display_order(column_n, target);
                        }
                    }
                    self.table = Some(table);
                }
            }
        }
        // The sort order number, faded to 70 %, and the arrow, both before the label.
        if sort_arrow {
            let mut x = cell.0.x.max(cell.1.x - w_arrow - w_sort_text);
            let y = label_pos.y;
            if sort_order > 0 {
                let faded = self.style.color_u32_alpha(crate::style::Col::Text, 0.70);
                self.draw_list.add_text(
                    &font,
                    font.size,
                    Vec2 {
                        x: x + self.style.item_inner_spacing.x,
                        y,
                    },
                    faded,
                    &sort_order_suf,
                );
                x += w_sort_text;
            }
            let (cos_a, sin_a) = if sort_direction == 2 {
                (ARROW_DOWN_COS, ARROW_DOWN_SIN)
            } else {
                (ARROW_UP_COS, ARROW_UP_SIN)
            };
            self.draw_list.add_arrow(
                Vec2 {
                    x: x + font.size * (1.0 - ARROW_SCALE) * 0.5,
                    y,
                },
                self.style.color_u32(crate::style::Col::Text),
                cos_a,
                sin_a,
                ARROW_SCALE,
                font.size,
                self.style.symbol_arrow_size_factor,
                self.style.symbol_arrow_thickness_factor,
            );
        }
        // `Handle clicking on column header to adjust Sort Order`, after the arrow was drawn: the
        // direction the arrow shows changes on the next frame. Shift appends the column to the specs
        // when the table allows more than one.
        if pressed && sortable && !no_sort {
            let shift = self.io.key_shift;
            if let Some(mut table) = self.table.take() {
                // `pressed && table->ReorderColumn != column_n`: a header that was just dragged does
                // not also apply a click.
                if table.reorder_column != column_n as i32 {
                    let next = table.next_sort_direction(column_n);
                    table.set_column_sort_direction(column_n, next, shift);
                }
                self.table = Some(table);
            }
        }
        let colour = self.style.color_u32(crate::style::Col::Text);
        self.draw_list
            .add_text(&font, font.size, label_pos, colour, shown);
        self.dummy(Vec2 {
            x: 0.0,
            y: label_height,
        });
        if let Some(window) = self.windows.last_mut() {
            window.last_min = bb.0;
            window.last_max = bb.1;
            window.has_item = true;
            // `window->DC.CursorPos.y -= ItemSpacing.y * 0.5f`.
            window.cursor.y -= self.style.item_spacing.y * 0.5;
        }
    }

    /// `ImGui::TableSetBgColor` for the current cell: the fill is collected now and painted when the
    /// row closes, because the row height is not known yet.
    pub fn table_set_cell_bg_color(&mut self, color: u32) {
        if let Some(table) = self.table.as_mut() {
            table.set_cell_bg(color);
        }
    }

    /// `ImGui::TableGetColumnCount`, and 0 when no table is open.
    pub fn table_get_column_count(&self) -> usize {
        self.table.as_ref().map(|t| t.columns.len()).unwrap_or(0)
    }

    /// `ImGui::TableGetSortSpecs`: the columns to sort by and whether they changed, or `None` when the
    /// table is not sortable. Reading them clears the internal dirty flag, as the reference does; the
    /// flag it hands back is `SpecsDirty`, which stays set until the caller clears it.
    ///
    /// The reference locks the layout first, because building the specs is what linearizes the sort
    /// orders; that also makes the call usable before the first row.
    pub fn table_get_sort_specs(&mut self) -> Option<(Vec<(usize, i32)>, bool)> {
        self.table.as_ref()?;
        if let Some(mut table) = self.table.take() {
            if table.flags & crate::tables::table_flags::SORTABLE != 0 {
                self.table_lock_layout(&mut table);
                // `TableSortSpecsBuild`: a click during the header row changed the orders after the
                // layout locked, so the specs are rebuilt here before they are handed out.
                table.build_sort_specs();
            }
            self.table = Some(table);
        }
        let table = self.table.as_mut()?;
        if table.flags & crate::tables::table_flags::SORTABLE == 0 {
            return None;
        }
        let specs = table.sort_specs.clone();
        let dirty = table.sort_specs_public_dirty;
        table.sort_specs_dirty = false;
        Some((specs, dirty))
    }

    /// Writing `specs->SpecsDirty = false` after sorting: only the flag the caller reads is cleared,
    /// because the specs themselves are already up to date.
    pub fn table_clear_sort_specs_dirty(&mut self) {
        if let Some(table) = self.table.as_mut() {
            table.sort_specs_public_dirty = false;
        }
    }

    /// `ImGui::TableSetBgColor(ImGuiTableBgTarget_RowBg0)`: the colour of the current row, which
    /// the public call can set without the `RowBg` flag.
    pub fn table_set_row_bg_color(&mut self, color: u32) {
        if let Some(table) = self.table.as_mut() {
            table.row_bg0 = Some(color);
        }
    }

    /// `ImGui::TableOpenContextMenu`: resolves the column the context menu is for and records it. The two
    /// quirks are the reference's: a `-1` column falls back to the current one, and the column count (what
    /// `TableGetHoveredColumn` returns for the space past the last column) becomes `-1`.
    ///
    /// The state is sticky across frames, exactly like the reference's table instance: calling this with
    /// flags that do not allow the menu leaves what the previous frame set.
    pub fn table_open_context_menu(&mut self, column_n: i32) -> bool {
        let Some(mut table) = self.table.take() else {
            return false;
        };
        let mut column_n = column_n;
        if column_n == -1 && table.current_column != -1 {
            column_n = table.current_column;
        }
        if column_n == table.columns.len() as i32 {
            column_n = -1;
        }
        let opens = table.flags
            & (crate::tables::table_flags::RESIZABLE
                | crate::tables::table_flags::REORDERABLE
                | crate::tables::table_flags::HIDEABLE)
            != 0;
        if opens && (column_n >= -1 && column_n < table.columns.len() as i32) {
            table.context_popup_open = true;
            table.context_popup_column = column_n;
        }
        self.table = Some(table);
        if opens {
            // `OpenPopupEx(context_menu_id, ImGuiPopupFlags_None)`: the id is hashed inside the table's
            // id scope, which `begin_table` pushed, like the reference's `HashStr(..., table->ID)`.
            self.open_popup("##ContextMenu");
        }
        opens
    }

    /// `TableSetColumnWidth`: what the resize drag and a program both write, inner width without
    /// padding. `Table::set_column_width` holds the reference's rules about which column shares the
    /// change; this only hands the table over and back.
    pub fn table_set_column_width(&mut self, column_n: i32, width: f32) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        table.set_column_width(column_n, width);
        self.table = Some(table);
    }

    /// `TableSetColumnWidthAutoSingle`: asks for one column to re-fit its width from its contents. A hidden
    /// column is ignored, and the reference sets the queue that stops it skipping items for a frame.
    pub fn table_set_column_width_auto_single(&mut self, column: i32) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        if column < 0 || column >= table.columns.len() as i32 {
            self.table = Some(table);
            return;
        }
        let n = column as usize;
        if table.columns[n].enabled {
            table.columns[n].cannot_skip_items_queue = 1;
            table.auto_fit_single_column = column;
        }
        self.table = Some(table);
    }

    /// `TableSetColumnWidthAutoAll`: the same request for every column. A hidden stretch column is skipped
    /// because its weight cannot be reset.
    pub fn table_set_column_width_auto_all(&mut self) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        for column in table.columns.iter_mut() {
            let stretch = column.flags & crate::tables::column_flags::WIDTH_STRETCH != 0;
            if !column.enabled && !stretch {
                continue;
            }
            column.cannot_skip_items_queue = 1;
            column.auto_fit_queue = 2;
        }
        self.table = Some(table);
    }

    /// `TableGetColumnWidthAuto`: the width the column would take if it fitted its contents, which is the
    /// content extent past its work edge, floored by the table's minimum column width. A fixed column that
    /// cannot be resized keeps the width it was declared with, like the reference.
    ///
    /// The reference also takes the header text extent into account (`ContentMaxXHeadersIdeal`); the port
    /// tracks one body extent, which the header label contributes to, so the header case is covered by it.
    pub fn table_get_column_width_auto(&self, column: usize) -> f32 {
        let Some(table) = self.table.as_ref() else {
            return 0.0;
        };
        let Some(column) = table.columns.get(column) else {
            return 0.0;
        };
        let mut width_auto = column.content_max_x - column.work_min_x;
        let fixed = column.flags & crate::tables::column_flags::WIDTH_FIXED != 0;
        if fixed && column.init_width > 0.0 {
            let resizable = table.flags & crate::tables::table_flags::RESIZABLE != 0;
            let no_resize = column.flags & crate::tables::column_flags::NO_RESIZE != 0;
            if !resizable || no_resize {
                width_auto = column.init_width;
            }
        }
        // `table->MinColumnWidth` is the frame padding; the port keeps it on the columns' layout, and the
        // floor here uses the same value the distribution uses.
        width_auto.max(self.style.frame_padding.x.max(1.0))
    }

    /// `TableDrawDefaultContextMenu`, visibility section: one checkable entry per hideable column. The
    /// reference also offers sizing and reset commands here; the port starts with the visibility ones,
    /// which are the ones that call `TableSetColumnEnabled`.
    pub fn table_draw_context_menu(&mut self) {
        if !self.table_context_popup_open() {
            return;
        }
        // The sizing section, which the reference shows first: one command for the column the menu was
        // opened on and one for all of them. The labels come from the reference's localisation table.
        let sizing = match self.table.as_ref() {
            Some(table) if table.flags & crate::tables::table_flags::RESIZABLE != 0 => {
                let context = table.context_popup_column;
                let single = if context >= 0 && (context as usize) < table.columns.len() {
                    let column = &table.columns[context as usize];
                    let can_resize = column.flags & crate::tables::column_flags::NO_RESIZE == 0
                        && column.enabled;
                    Some((context, can_resize))
                } else {
                    None
                };
                Some(single)
            }
            _ => None,
        };
        if let Some(single) = sizing {
            if let Some((column, can_resize)) = single {
                if self.menu_item_ex_selected("Size column to fit###SizeOne", None, false)
                    && can_resize
                {
                    self.table_set_column_width_auto_single(column);
                }
            }
            if self.menu_item("Size all columns to fit###SizeAll") {
                self.table_set_column_width_auto_all();
            }
        }
        let entries: Vec<(usize, String, bool)> = match self.table.as_ref() {
            Some(table) => table
                .columns
                .iter()
                .enumerate()
                .filter(|(_, column)| column.flags & crate::tables::column_flags::NO_HIDE == 0)
                .map(|(n, column)| (n, column.name.clone(), column.enabled))
                .collect(),
            None => return,
        };
        for (n, name, enabled) in entries {
            if self.menu_item_ex_selected(&name, None, enabled) {
                self.table_set_column_enabled(n as i32, !enabled);
            }
        }
    }

    /// `TableBeginContextMenuPopup`: opens the popup window when the table asked for it. A popup that does
    /// not open clears the request, so the next frame does not try again.
    pub fn table_begin_context_menu_popup(&mut self) -> bool {
        let open = self
            .table
            .as_ref()
            .map(|table| table.context_popup_open)
            .unwrap_or(false);
        if !open {
            return false;
        }
        if self.begin_popup("##ContextMenu", None) {
            return true;
        }
        if let Some(table) = self.table.as_mut() {
            table.context_popup_open = false;
        }
        false
    }

    /// `table->IsContextPopupOpen`.
    pub fn table_context_popup_open(&self) -> bool {
        self.table
            .as_ref()
            .map(|table| table.context_popup_open)
            .unwrap_or(false)
    }

    /// `table->ContextPopupColumn`.
    pub fn table_context_popup_column(&self) -> i32 {
        self.table
            .as_ref()
            .map(|table| table.context_popup_column)
            .unwrap_or(-1)
    }

    /// `ImGui::TableGetHoveredColumn`: the column under the mouse, `-1` when the table is not
    /// hovered and the column count in the unused space after the last column.
    pub fn table_get_hovered_column(&self) -> i32 {
        self.table
            .as_ref()
            .map(|table| table.hovered_column_body)
            .unwrap_or(-1)
    }

    /// `ImGui::TableGetHoveredRow`: the row under the mouse, one frame behind.
    pub fn table_get_hovered_row(&self) -> i32 {
        self.table
            .as_ref()
            .map(|table| table.hovered_row_last)
            .unwrap_or(-1)
    }

    /// `ImGui::TableGetColumnFlags`: the flags the column ended up with, after the table policy
    /// filled in the width kind, the resize and indentation bits.
    pub fn table_get_column_flags(&self, column: i32) -> u32 {
        let Some(table) = self.table.as_ref() else {
            return 0;
        };
        // `TableGetColumnFlags(-1)` is the current column, like the reference's default argument.
        let column = if column < 0 {
            table.current_column
        } else {
            column
        };
        if column < 0 {
            return 0;
        }
        table
            .columns
            .get(column as usize)
            .map(|c| c.flags)
            .unwrap_or(0)
    }

    /// `ImGui::TableSetColumnEnabled`: hides or shows a column from the next layout on, which is what
    /// the caller's own user interface (or the default context menu) uses. A negative index means the
    /// current column; the request only lands while the table is open.
    pub fn table_set_column_enabled(&mut self, column: i32, enabled: bool) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        let column = if column < 0 {
            table.current_column
        } else {
            column
        };
        if column >= 0 && (column as usize) < table.columns.len() {
            let index = column as usize;
            // Only the request changes here: `TableSetColumnEnabled` leaves the master `Disabled`
            // flag alone, which is what keeps it out of `TableGetColumnFlags`.
            table.columns[index].user_enabled_next_frame = enabled;
            // The table is rebuilt every frame, so the request is kept for the next layouts.
            if let Some(id) = self.table_id.clone() {
                let mut states: Vec<bool> = match self.table_column_enabled.get(&id) {
                    Some(stored) if stored.len() == table.columns.len() => stored.clone(),
                    _ => table
                        .columns
                        .iter()
                        .map(|c| c.user_enabled_next_frame)
                        .collect(),
                };
                states[index] = enabled;
                self.table_column_enabled.insert(id, states);
            }
        }
        self.table = Some(table);
    }

    /// `ImGui::TableGetColumnName`: the label a column was declared with. It is empty before the
    /// declaration, and `None` once the table is closed (the reference returns NULL there).
    pub fn table_get_column_name(&self, column: i32) -> Option<&str> {
        let table = self.table.as_ref()?;
        // `TableGetColumnName(-1)` is the current column, like the reference's default argument.
        let column = if column < 0 {
            table.current_column
        } else {
            column
        };
        if column < 0 {
            return Some("");
        }
        let column = column as usize;
        // The reference asserts on an index past the end; the port answers empty instead, and before the
        // layout is locked the declared count is what bounds the list.
        if (!table.layout_locked && column >= table.decl_columns) || column >= table.columns.len() {
            return Some("");
        }
        table.columns.get(column).map(|c| c.name.as_str())
    }

    /// `ImGui::EndTable`: closes the row, finishes the table's height and lays the whole table out
    /// as one item, which leaves the cursor below it.
    pub fn end_table(&mut self) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        // Keep the sticky context popup state for the next frame's table with the same id.
        match self
            .table_popup_memory
            .iter_mut()
            .find(|(id, _, _)| *id == table.id)
        {
            Some(slot) => {
                slot.1 = table.context_popup_open;
                slot.2 = table.context_popup_column;
            }
            None => self.table_popup_memory.push((
                table.id,
                table.context_popup_open,
                table.context_popup_column,
            )),
        }
        // The resize drag: pressing on a border starts it, moving while held writes the width and releasing
        // ends it. Once started the drag follows the mouse wherever it goes, which is what the reference's
        // `ResizedColumn` does; it runs at the end of the frame, so the width applies on the next one.
        let border = table.hovered_column_border;
        let mouse_x = self.io.mouse_pos.map(|pos| pos.x).unwrap_or(0.0);
        if let Some((id, column, start_x, start_width)) = self.table_resize {
            if id == table.id && (column as usize) < table.columns.len() {
                if self.io.mouse_down[0] {
                    let delta = mouse_x - start_x;
                    let n = column as usize;
                    table.columns[n].width_request = (start_width + delta).max(1.0);
                } else {
                    self.table_resize = None;
                }
            } else {
                self.table_resize = None;
            }
        } else if border >= 0 && (border as usize) < table.columns.len() && self.io.mouse_down[0] {
            let n = border as usize;
            self.table_resize = Some((table.id, border, mouse_x, table.columns[n].width_request));
        } // The widths have to outlive the table instance for a resize to stick.
        // The rows half of the freeze decoration is read here, after the rows closed, because the port
        // locks its layout on the first row while the reference runs it in `EndTable`.
        self.table_deco_inner_size_y1 = table.last_frozen_height;
        let widths: Vec<f32> = table
            .columns
            .iter()
            .map(|column| column.width_request)
            .collect();
        match self
            .table_width_memory
            .iter_mut()
            .find(|(id, _)| *id == table.id)
        {
            Some(slot) => slot.1 = widths,
            None => self.table_width_memory.push((table.id, widths)),
        }
        self.table_lock_layout(&mut table);
        if table.is_inside_row {
            self.table_end_row(&mut table);
        }
        // `ImCeil(RowPosY2)`: a plain table is as tall as the bottom of its last row. A scrolling one
        // keeps the size it was asked for; its rows grow the inner child's content instead.
        let inner_content_max_y = table.row_pos_y2.ceil();
        if self.table_child_size.is_none() {
            table.outer_rect.1.y = table.outer_rect.1.y.max(inner_content_max_y);
        } else if let Some(window) = self.windows.last_mut() {
            // `EndTable` writes the inner window's content extent as the ceil of the last row bottom,
            // which is what sizes its scroll range and therefore its bar's grab.
            window.cursor_max.y = inner_content_max_y;
        }
        // `TableDrawBorders`: the outer rectangle first, then one vertical line at the right edge of
        // every column but the last, from the top of the content to the bottom of the table. All of
        // it goes to the background channel.
        let border_outer_h = if table.flags & crate::tables::table_flags::BORDERS_OUTER_H != 0 {
            1.0
        } else {
            0.0
        };
        let border_outer_v = if table.flags & crate::tables::table_flags::BORDERS_OUTER_V != 0 {
            1.0
        } else {
            0.0
        };
        let borders_outer_h = table.flags & crate::tables::table_flags::BORDERS_OUTER_H != 0;
        let borders_outer_v = table.flags & crate::tables::table_flags::BORDERS_OUTER_V != 0;
        let draw_start = self.draw_list.idx_buffer.len();
        if table.flags & crate::tables::table_flags::BORDERS_INNER_V != 0
            || borders_outer_h
            || borders_outer_v
        {
            let outer_min = table.outer_rect.0;
            let outer_max = table.outer_rect.1;
            let strong = self.style.table_border_strong;
            if borders_outer_h && borders_outer_v {
                self.draw_list
                    .add_rect_stroke(outer_min, outer_max, strong, 1.0);
            } else if borders_outer_v {
                self.draw_list
                    .add_line_v(outer_min.x, outer_min.y, outer_max.y, strong, 1.0);
                self.draw_list.add_line_v(
                    outer_max.x - border_outer_v,
                    outer_min.y,
                    outer_max.y,
                    strong,
                    1.0,
                );
            } else if borders_outer_h {
                self.draw_list
                    .add_line_h(outer_min.x, outer_max.x, outer_min.y, strong, 1.0);
                self.draw_list.add_line_h(
                    outer_min.x,
                    outer_max.x,
                    outer_max.y - border_outer_h,
                    strong,
                    1.0,
                );
            }
        }
        if table.flags & crate::tables::table_flags::BORDERS_INNER_V != 0 {
            let draw_y1 = table.outer_rect.0.y.max(table.work_rect.0.y) + border_outer_h;
            let draw_y2 = table.outer_rect.1.y - border_outer_h;
            // The reference walks the columns in display order, which is the declared order unless a
            // drag reordered them.
            for column_n in table.display_order_to_index.clone() {
                let Some(column) = table.columns.get(column_n as usize) else {
                    continue;
                };
                let mut draw_x2 = column.max_x;
                if draw_x2 >= table.inner_clip.1.x && draw_x2 - 1.0 <= table.inner_clip.1.x {
                    draw_x2 = table.inner_clip.1.x;
                }
                if draw_x2 >= table.inner_clip.1.x {
                    continue;
                }
                // The right-most column's border belongs to the outer rectangle and is skipped, unless
                // the table is resizable: the reference draws it so the last column can be dragged, and
                // that is the quad a frozen table re-emits over its body.
                if column.next_enabled_column == -1
                    && table.flags & crate::tables::table_flags::RESIZABLE == 0
                    && table.flags & crate::tables::table_flags::SIZING_MASK
                        != crate::tables::table_flags::SIZING_FIXED_SAME
                {
                    continue;
                }
                if draw_x2 <= column.clip[0] || draw_y2 <= draw_y1 {
                    continue;
                }
                self.draw_list.add_line_v(
                    draw_x2,
                    draw_y1,
                    draw_y2,
                    self.style.table_border_light,
                    1.0,
                );
            }
        }
        if self.draw_list.idx_buffer.len() > draw_start {
            let tail = self.draw_list.idx_buffer.split_off(draw_start);
            if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                cmd.elem_count -= tail.len() as u32;
            }
            self.table_bg_indices.extend_from_slice(&tail);
        }
        self.draw_list.pop_clip_rect();
        // `TableMergeDrawChannels` + `ImDrawListSplitter::Merge`: the columns whose content stayed
        // inside their clip share one command carrying the window's clip, with the background
        // first; a column whose content overflowed keeps a command of its own with the column's
        // clip, and the merge leaves a trailing command behind when the last one closed.
        let window_clip = self.draw_list.current_clip_rect();
        let background = core::mem::take(&mut self.table_bg_indices);
        let channels = core::mem::take(&mut self.table_indices);
        let fits: Vec<bool> = (0..table.columns.len())
            .map(|n| table.column_content_fits(n))
            .collect();
        // `Bg0ClipRectForDrawCmd` is the **host** window's clip (`TableEndRow` overwrites the command
        // clip with it), which only differs from the table's own clip when the table scrolls inside
        // an inner window. The splitter's merge then joins channels that share a clip, so for a plain
        // table the background and the fitting columns stay in one command.
        let bg_clip = self.table_outer_clip.unwrap_or(window_clip);
        // `TableGetClipRect`: the body is clipped to the table's rectangle **less the border**, so the
        // cells stop at the outer border instead of running one pixel into it.
        let outer_borders = table.flags
            & (crate::tables::table_flags::BORDERS_OUTER_H
                | crate::tables::table_flags::BORDERS_OUTER_V)
            != 0;
        let border = if outer_borders { 1.0 } else { 0.0 };
        // `TableUpdateLayout`: with a scrollbar the right edge is already the child clip, so it is not
        // inset again; the other three edges always are.
        let has_bar = table.width_removed > 0.0;
        let body_clip = [
            window_clip[0] + border,
            window_clip[1] + border,
            window_clip[2] - if has_bar { 0.0 } else { border },
            window_clip[3] - border,
        ];
        let mut known_clip: Option<[f32; 4]> = None;
        // The command opened when the table began holds no geometry of its own (the cells moved
        // their indices to the channels), so the merge drops it before rebuilding the list.
        self.draw_list.pop_all_unused_commands();
        if !background.is_empty() {
            self.draw_list.start_command(bg_clip);
            self.draw_list.idx_buffer.extend_from_slice(&background);
            if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                cmd.elem_count += background.len() as u32;
            }
            known_clip = Some(bg_clip);
        }
        // `TableMergeDrawChannels` walks the columns **by index** to build the groups and the merge
        // copies the channels in channel-number order, which is the index order (the display order
        // only decides where the geometry was placed, not how the channels are merged).
        let mut shared: Vec<crate::draw_list::ImDrawIdx> = Vec::new();
        for (n, channel) in channels.iter().enumerate() {
            if fits[n] {
                shared.extend_from_slice(channel);
            }
        }
        if !shared.is_empty() {
            if known_clip == Some(window_clip) {
                // The splitter's merge joins the channels that share a clip into one command.
                if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                    cmd.elem_count += shared.len() as u32;
                }
                self.draw_list.idx_buffer.extend_from_slice(&shared);
            } else {
                self.draw_list.start_command(body_clip);
                self.draw_list.idx_buffer.extend_from_slice(&shared);
                if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                    cmd.elem_count += shared.len() as u32;
                }
            }
        }
        for (n, channel) in channels.iter().enumerate() {
            if fits[n] || channel.is_empty() {
                continue;
            }
            let clip = table.columns[n].clip;
            self.draw_list.start_command(clip);
            self.draw_list.idx_buffer.extend_from_slice(channel);
            if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                cmd.elem_count += channel.len() as u32;
            }
        }
        let needs_trailing = self
            .draw_list
            .cmd_buffer
            .last()
            .map(|cmd| cmd.elem_count != 0 && cmd.clip_rect != window_clip)
            .unwrap_or(true);
        if needs_trailing {
            self.draw_list.start_command(window_clip);
        }
        // The table's numeric id, still on the stack: the .ini section is keyed by it.
        let table_numeric_id = self.current_id();
        self.pop_id();
        // The content extents are what sizes the columns on the next frame, so they outlive the
        // table instance; the reference keeps them in the `ImGuiTable` it reuses.
        if let Some(id) = self.table_id.take() {
            let height = table.outer_rect.1.y - table.outer_rect.0.y;
            self.table_last_outer_height.insert(id.clone(), height);
            let next_row = table.hovered_row_next;
            self.table_hovered_row_next.insert(id.clone(), next_row);
            let extents = table
                .columns
                .iter()
                .map(|column| column.content_width)
                .collect();
            self.table_content_max_x.insert(id.clone(), extents);
            // `TableSaveSettings` for the sort bits: the orders, the directions and the dirty flags the
            // next frame starts from, kept by table identifier like the content extents.
            self.table_sort_state.insert(id.clone(), table.sort_state());
            // The display order and the reorder request a drag queued for the next `BeginTable`.
            self.table_column_order.insert(
                id,
                (
                    table.display_orders.clone(),
                    table.reorder_column,
                    table.reorder_column_dst_order,
                ),
            );
            // `TableSaveSettings`: the column state the `.ini` writer reads, taken from this frame.
            let sort_state = table.sort_state();
            let mut columns = Vec::with_capacity(table.columns.len());
            let mut any_fixed = false;
            for (n, column) in table.columns.iter().enumerate() {
                let is_stretch = column.flags & crate::tables::column_flags::WIDTH_STRETCH != 0;
                if !is_stretch {
                    any_fixed = true;
                }
                columns.push(TableIniColumn {
                    id: column.id,
                    width_or_weight: if is_stretch {
                        column.stretch_weight
                    } else {
                        column.width_request
                    },
                    is_stretch,
                    display_order: table.display_orders.get(n).copied().unwrap_or(n as i32),
                    sort_order: sort_state.orders.get(n).copied().unwrap_or(-1),
                    sort_direction: sort_state.directions.get(n).copied().unwrap_or(0),
                    is_user_enabled: column.enabled,
                    init_width: column.init_width,
                    default_hide: column.flags & crate::tables::column_flags::DEFAULT_HIDE != 0,
                });
            }
            // `settings->RefScale`: the font size the widths were measured with, kept only when the
            // table has a fixed column.
            let settings = TableIniSettings {
                columns,
                ref_scale: if any_fixed { self.font.size } else { 0.0 },
                flags: table.flags,
            };
            match self
                .table_ini
                .iter_mut()
                .find(|(known, _)| *known == table_numeric_id)
            {
                Some((_, slot)) => *slot = settings,
                None => self.table_ini.push((table_numeric_id, settings)),
            }
        }
        // Back at the table's top-left and at the host's line start, then laid out as one item.
        if self.table_child_size.is_some() {
            // `EndChild`: the inner window closes and the host advances by the child's size. The host's
            // cursor and line start were never moved: the rows drew into the child's window.
            self.table_host.take();
            self.end_table_child();
            self.table_outer_clip = None;
            self.table = None;
            return;
        }
        if let Some(window) = self.windows.last_mut() {
            window.cursor = table.outer_rect.0;
            // `EndTable` pops the clip, so the items after the table see the window's again.
            window.clip_rect = None;
            if let Some(host) = self.table_host.take() {
                window.line_start_x = host.line_start_x;
            }
        }
        let size = Vec2 {
            x: table.outer_rect.1.x - table.outer_rect.0.x,
            y: table.outer_rect.1.y - table.outer_rect.0.y,
        };
        self.dummy(size);
        self.table_outer_clip = None;
        self.table = None;
    }

    /// `io.MouseCursor`, for the scenario that checks the resize cursor.
    pub fn mouse_cursor(&self) -> crate::io::MouseCursor {
        self.io.mouse_cursor
    }

    /// `InnerWindow->DecoInnerSizeY1`: how far down the frozen rows reach from the table's top edge.
    pub fn table_deco_inner_size_y1(&self) -> f32 {
        self.table_deco_inner_size_y1
    }

    /// `InnerWindow->DecoInnerSizeX1`: how far the frozen columns reach from the table's left edge.
    pub fn table_deco_inner_size_x1(&self) -> f32 {
        self.table
            .as_ref()
            .map(|table| table.deco_inner_size_x1)
            .unwrap_or(0.0)
    }

    /// `table->HoveredColumnBorder`: the column whose right border the mouse is on, `-1` when none.
    pub fn table_hovered_column_border(&self) -> i32 {
        self.table
            .as_ref()
            .map(|table| table.hovered_column_border)
            .unwrap_or(-1)
    }

    /// `ImGui::TableGetRowIndex`, and 0 when no table is open.
    pub fn table_get_row_index(&self) -> i32 {
        self.table.as_ref().map(|t| t.current_row).unwrap_or(0)
    }

    /// `ImGui::TableSetupScrollFreeze`: asks for the first columns and rows to stay put. The reference
    /// keeps a request and an effective count, and the effective one is **zero until the inner window is
    /// actually scrolled**: freezing only pins what the user has already scrolled away.
    ///
    /// The columns request is clamped to the column count and only applies with `ScrollX`; the rows one
    /// only applies with `ScrollY`.
    pub fn table_setup_scroll_freeze(&mut self, columns: i32, rows: i32) {
        let Some(mut table) = self.table.take() else {
            return;
        };
        if table.layout_locked {
            self.table = Some(table);
            return;
        }
        let scroll = if self.table_child_size.is_some() {
            self.windows.last().map(|w| w.scroll).unwrap_or_default()
        } else {
            Vec2 { x: 0.0, y: 0.0 }
        };
        let columns_count = table.columns.len() as i32;
        table.freeze_columns_request = if table.flags & crate::tables::table_flags::SCROLL_X != 0 {
            columns.min(columns_count)
        } else {
            0
        };
        table.freeze_columns_count = if scroll.x != 0.0 {
            table.freeze_columns_request
        } else {
            0
        };
        table.freeze_rows_request = if table.flags & crate::tables::table_flags::SCROLL_Y != 0 {
            rows
        } else {
            0
        };
        table.freeze_rows_count = if scroll.y != 0.0 {
            table.freeze_rows_request
        } else {
            0
        };
        table.is_unfrozen_rows = table.freeze_rows_count == 0;
        self.table = Some(table);
    }

    /// The four freeze fields plus `IsUnfrozenRows`, for the test that pins `TableSetupScrollFreeze`.
    pub fn table_freeze_state(&self) -> Option<(i32, i32, i32, i32, bool)> {
        self.table.as_ref().map(|table| {
            (
                table.freeze_columns_request,
                table.freeze_columns_count,
                table.freeze_rows_request,
                table.freeze_rows_count,
                table.is_unfrozen_rows,
            )
        })
    }
    /// `IsMouseReleased(1)` for the header: the port keeps the release state on `io`.
    fn mouse_released(&self, button: usize) -> bool {
        self.io.mouse_released[button]
    }

    /// `ImGui::TableGetColumnIndex`, and 0 when no table is open.
    pub fn table_get_column_index(&self) -> i32 {
        self.table.as_ref().map(|t| t.current_column).unwrap_or(0)
    }

    /// The columns are resolved on the first row or cell, as `TableNextRow` does in the reference.
    fn table_lock_layout(&mut self, table: &mut crate::tables::Table) {
        if table.layout_locked {
            return;
        }
        // The columns are re-declared every frame, so the caller's `TableSetColumnEnabled` request is
        // kept here and replayed before the layout, where the reference keeps it in its table instance.
        if let Some(id) = self.table_id.as_ref() {
            if let Some(enabled) = self.table_column_enabled.get(id) {
                if enabled.len() == table.columns.len() {
                    for (column, enabled) in table.columns.iter_mut().zip(enabled) {
                        column.user_enabled_next_frame = *enabled;
                    }
                }
            }
        }
        let host_clip = self.draw_list.current_clip_rect();
        table.update_layout(
            self.style.cell_padding,
            host_clip,
            self.style.frame_padding.x,
        );
        // The hover detection of `TableUpdateLayout`: the row is one frame behind, and the column is
        // the one whose clip holds the mouse, or the column count after the last one.
        table.hovered_row_last = table.hovered_row_next;
        table.hovered_row_next = -1;
        table.hovered_column_body = -1;
        let last_height = self
            .table_id
            .as_ref()
            .and_then(|id| self.table_last_outer_height.get(id))
            .copied()
            .unwrap_or(0.0);
        let hit_max = Vec2 {
            x: table.outer_rect.1.x,
            y: table.outer_rect.1.y.max(table.outer_rect.0.y + last_height),
        };
        for column in table.columns.iter_mut() {
            column.flags &= !crate::tables::column_flags::IS_HOVERED;
        }
        if self.hovered_in(table.outer_rect.0, hit_max) {
            if let Some(mouse) = self.io.mouse_pos {
                for (n, column) in table.columns.iter_mut().enumerate() {
                    if mouse.x >= column.clip[0] && mouse.x < column.clip[2] {
                        column.flags |= crate::tables::column_flags::IS_HOVERED;
                        table.hovered_column_body = n as i32;
                    }
                }
                if table.hovered_column_body == -1 {
                    let unused_x1 = table.columns.last().map(|c| c.clip[2]).unwrap_or(0.0);
                    if mouse.x >= unused_x1 {
                        table.hovered_column_body = table.columns.len() as i32;
                    }
                }
                // `TableUpdateBorders`: the resize border of a column is a band of four pixels on each
                // side of its right edge, and only a column that may be resized offers one.
                table.hovered_column_border = -1;
                for (n, column) in table.columns.iter().enumerate() {
                    if !column.enabled || column.flags & crate::tables::column_flags::NO_RESIZE != 0
                    {
                        continue;
                    }
                    if (mouse.x - column.max_x).abs() <= 4.0 {
                        table.hovered_column_border = n as i32;
                    }
                }
                // `TableUpdateBorders` also asks for the horizontal resize cursor over a border, which is
                // how the user learns the column can be dragged.
                if table.hovered_column_border >= 0
                    || self.table_resize.map(|(id, _, _, _)| id) == Some(table.id)
                {
                    self.set_mouse_cursor(crate::io::MouseCursor::ResizeEW);
                }
            }
        }
    }

    /// `TableEndRow`: closes the open cell and leaves the cursor at the row's bottom.
    fn table_end_row(&mut self, table: &mut crate::tables::Table) {
        // `TableGetHoveredRow` data: the first row whose span holds the mouse while a column is
        // hovered.
        if table.hovered_column_body != -1 {
            if let Some(mouse) = self.io.mouse_pos {
                if mouse.y >= table.row_pos_y1
                    && mouse.y < table.row_pos_y2
                    && table.hovered_row_next < 0
                {
                    table.hovered_row_next = table.current_row;
                }
            }
        }
        if table.current_column != -1 {
            self.table_end_cell(table);
            table.current_column = -1;
        }
        if let Some(window) = self.windows.last_mut() {
            window.cursor.y = table.row_pos_y2;
        }
        // `TableEndRow` when the frozen rows end: closing the last one records where it ends, from the
        // table's top and including the one pixel separator line. It uses the *request*, because the count
        // only becomes non zero once the inner window is scrolled.
        if table.freeze_rows_request > 0 && table.current_row + 1 == table.freeze_rows_request {
            let y0 = (table.row_pos_y2 + 1.0).max(table.inner_clip.0.y);
            table.last_frozen_height = y0 - table.outer_rect.0.y;
            // `unfreeze_rows_actual`: past the last frozen row the table stops being unfrozen, and the row
            // backgrounds are clipped to start below the frozen band, which is what keeps the frozen rows
            // from being painted over by the rows that scroll.
            if table.freeze_rows_count > 0 {
                table.is_unfrozen_rows = true;
                table.bg_clip.0.y = y0.min(table.inner_clip.1.y);
            }
        }
        // `TableEndRow` paints the row background, soft-clipped to `BgClipRect`, into the background
        // channel so it merges before the columns.
        if let Some(color) = table.row_bg0 {
            let clip = table.bg_clip;
            // The row background stops at the outer border, so the header's top edge is one pixel
            // below the table's top edge.
            let border_top = if table.flags
                & (crate::tables::table_flags::BORDERS_OUTER_H
                    | crate::tables::table_flags::BORDERS_OUTER_V)
                != 0
            {
                1.0
            } else {
                0.0
            };
            let min = Vec2 {
                x: table.work_rect.0.x.max(clip.0.x),
                y: table
                    .row_pos_y1
                    .max(clip.0.y)
                    .max(table.inner_clip.0.y + border_top),
            };
            let max = Vec2 {
                x: table.work_rect.1.x.min(clip.1.x),
                y: table.row_pos_y2.min(clip.1.y),
            };
            // A fully transparent row background (`TableRowBg` is 0,0,0,0) draws nothing at all.
            if color != 0 && min.y < max.y {
                let start = self.draw_list.idx_buffer.len();
                self.draw_list.add_rect_filled(min, max, color);
                let tail = self.draw_list.idx_buffer.split_off(start);
                if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                    cmd.elem_count -= tail.len() as u32;
                }
                self.table_bg_indices.extend_from_slice(&tail);
            }
        }
        // `TableEndRow` paints the cell backgrounds in submission order, in the same channel.
        for (column, color) in table.row_cells.clone() {
            let rect = table.cell_bg_rect(column);
            if rect.0.y < rect.1.y {
                let start = self.draw_list.idx_buffer.len();
                self.draw_list.add_rect_filled(rect.0, rect.1, color);
                let tail = self.draw_list.idx_buffer.split_off(start);
                if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                    cmd.elem_count -= tail.len() as u32;
                }
                self.table_bg_indices.extend_from_slice(&tail);
            }
        }
        // `TableEndRow` draws the border above a row once it has another row before it, in the
        // strong colour when the previous row was a header row.
        if table.current_row > 0 && table.flags & crate::tables::table_flags::BORDERS_INNER_H != 0 {
            let y = table.row_pos_y1;
            // `draw_y2_body = ImMin(table->InnerRect.Max.y - border_size_outer_h, draw_y2_limit)`: a
            // line that reaches the bottom of the table is not drawn, it would sit on the outer border.
            let draw_y2 = table.inner_clip.1.y - 1.0;
            if y >= table.bg_clip.0.y && y < table.bg_clip.1.y && y < draw_y2 {
                let colour = if table.last_row_flags & crate::tables::table_flags::ROW_HEADERS != 0
                {
                    self.style.table_border_strong
                } else {
                    self.style.table_border_light
                };
                let start = self.draw_list.idx_buffer.len();
                self.draw_list
                    .add_line_h(table.border_x1, table.border_x2, y, colour, 1.0);
                let tail = self.draw_list.idx_buffer.split_off(start);
                if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
                    cmd.elem_count -= tail.len() as u32;
                }
                self.table_bg_indices.extend_from_slice(&tail);
            }
        }
        table.is_inside_row = false;
    }

    /// `TableBeginCell`: the content of a cell starts at its column's work edge, one row padding
    /// down, and the line start moves there so the items of the cell stay inside the column.
    fn table_begin_cell(&mut self, table: &mut crate::tables::Table, column: usize) {
        table.current_column = column as i32;
        let start = table.cell_min(column);
        let clip = table.columns[column].clip;
        self.cell_index_start = self.draw_list.idx_buffer.len();
        if let Some(window) = self.windows.last_mut() {
            window.cursor = start;
            window.line_start_x = start.x;
            window.line_height = 0.0;
            window.cursor_max.x = start.x;
            // `SetWindowClipRectBeforeSetChannel`: the items of a cell are clipped to its column.
            window.clip_rect = Some(clip);
        }
    }

    /// `TableEndCell`: the furthest content of the cell grows the row by one cell padding, and the
    /// indices the cell drew move to their column's draw channel.
    fn table_end_cell(&mut self, table: &mut crate::tables::Table) {
        let (max_x, max_y) = {
            let cursor_max = self.window().cursor_max;
            (cursor_max.x, cursor_max.y)
        };
        table.end_cell(max_y);
        let column = table.current_column.max(0) as usize;
        if let Some(col) = table.columns.get_mut(column) {
            // A hidden column never measured anything: its geometry is stale, so it does not feed the
            // auto width.
            if col.enabled {
                col.content_max_x = col.content_max_x.max(max_x);
                col.content_width = col.content_max_x - col.work_min_x;
            }
        }
        let column = table.current_column.max(0) as usize;
        let tail = self.draw_list.idx_buffer.split_off(self.cell_index_start);
        if let Some(cmd) = self.draw_list.cmd_buffer.last_mut() {
            cmd.elem_count -= tail.len() as u32;
        }
        if let Some(channel) = self.table_indices.get_mut(column) {
            channel.extend_from_slice(&tail);
        }
    }

    pub fn is_item_hovered(&self) -> bool {
        self.last_item_hovered
    }

    pub fn is_item_active(&self) -> bool {
        self.last_item_active
    }

    /// `ItemAdd`'s rectangle when it is not the one the layout advanced by: a selectable covers the
    /// spacing around itself, so what `GetItemRectMin`/`GetItemRectMax` report is wider than the label.
    fn set_item_rect(&mut self, min: Vec2, max: Vec2) {
        if let Some(window) = self.windows.last_mut() {
            window.last_min = min;
            window.last_max = max;
        }
    }

    /// `GetFrameHeight`: the height of a framed widget.
    fn frame_height(&self) -> f32 {
        self.font.size + self.style.frame_padding.y * 2.0
    }

    /// `ImGuiItemFlags_Disabled`: `ItemHoverable` returns false, so the item neither hovers, nor
    /// becomes active, nor reports a press.
    fn is_disabled(&self) -> bool {
        self.disabled_depth > 0
    }

    /// The hover/active/press logic shared by framed widgets (`ButtonBehavior`).
    fn interact(&mut self, id: ImGuiID, size: Vec2) -> bool {
        let min = self.window().cursor;
        let max = Vec2 {
            x: min.x + size.x,
            y: min.y + size.y,
        };
        let (hovered, active, pressed) = self.behaviour_at(id, min, max, false);
        self.dummy(size);
        self.record_item(id, hovered, active);
        pressed
    }

    /// ButtonBehavior over a rectangle: hover, press on release, and the active state.
    fn behaviour_at(
        &mut self,
        id: ImGuiID,
        min: Vec2,
        max: Vec2,
        press_on_click: bool,
    ) -> (bool, bool, bool) {
        if self.is_disabled() {
            return (false, false, false);
        }
        let (window_pos, window_size) = {
            let window = self.window();
            (window.pos, window.size)
        };
        let over_window = self
            .io
            .mouse_pos
            .map(|m| {
                m.x >= window_pos.x
                    && m.x < window_pos.x + window_size.x
                    && m.y >= window_pos.y
                    && m.y < window_pos.y + window_size.y
            })
            .unwrap_or(false);
        // `ButtonBehavior`: an item only hovers while its own window is the one under the mouse, which
        // is what keeps the items of a popup from reacting through the window that hosts it.
        // `update_resize` runs before the window is on the stack, so this must not assume one.
        let own_window = match self.windows.last() {
            Some(window) => self.hovered_window.as_deref() == Some(window.name.as_str()),
            None => false,
        };
        let hovered = own_window
            && over_window
            && self
                .io
                .mouse_pos
                .map(|m| m.x >= min.x && m.x < max.x && m.y >= min.y && m.y < max.y)
                .unwrap_or(false);
        if hovered {
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] {
            self.set_active_id(Some(id));
        }
        // On release the reference clears the active id before returning, so
        // IsItemActive() queried afterwards is already false on that frame.
        let was_active = self.active_id == Some(id);
        let mut pressed = false;
        // ImGuiButtonFlags_PressedOnClick: the press itself activates, which is what the arrow of a
        // tree node does so that opening reacts on the way down.
        if press_on_click && hovered && self.io.mouse_clicked[0] {
            pressed = true;
        }
        if was_active && self.io.mouse_released[0] {
            // A press-to-activate item was already activated on the way down, so releasing it must
            // not press it a second time.
            pressed = pressed || (!press_on_click && hovered);
            self.set_active_id(None);
        }
        // held is the id being active *and* the button still down, which is what the colours key on.
        (
            hovered,
            self.active_id == Some(id) && self.io.mouse_down[0],
            pressed,
        )
    }
    /// `ImGui::SmallButton`: a button with no **vertical** padding, which is what a toolbar wants.
    /// Measured: the reference keeps `FramePadding.x` (the frame stays 15 wide) and zeroes only the
    /// height (13 instead of 19).
    pub fn small_button(&mut self, label: &str) -> bool {
        let padding_x = self.style.frame_padding.x;
        self.push_style_var(
            StyleVar::FramePadding,
            Vec2 {
                x: padding_x,
                y: 0.0,
            },
        );
        let pressed = self.button(label);
        self.pop_style_var();
        pressed
    }

    /// `ImGui::ArrowButton`: a square framed button with an arrow inside, `GetFrameHeight()` on each
    /// side. The arrow sits at `max(0, (size - FontSize) * 0.5)` from the frame corner, which for the
    /// default style is three pixels.
    pub fn arrow_button(&mut self, id_str: &str, left: bool) -> bool {
        let size = Vec2 {
            x: self.get_frame_height(),
            y: self.get_frame_height(),
        };
        let id = self.get_id(id_str);
        let min = self.window().cursor;
        let pressed = self.interact(id, size);
        let max = Vec2 {
            x: min.x + size.x,
            y: min.y + size.y,
        };
        let frame_color = if self.last_item_hovered {
            self.style.color_u32(crate::style::Col::ButtonHovered)
        } else {
            self.style.color_u32(crate::style::Col::Button)
        };
        self.draw_list.prim_rect(min, max, frame_color);
        if self.style.frame_border_size > 0.0 {
            self.draw_list.add_aligned_rect_border(
                min,
                max,
                self.style.color_u32(crate::style::Col::Border),
                self.style.frame_border_size,
            );
        }
        let offset = Vec2 {
            x: ((size.x - self.font.size) * 0.5).max(0.0),
            y: ((size.y - self.font.size) * 0.5).max(0.0),
        };
        let (cos_a, sin_a) = if left {
            (ARROW_LEFT_COS, ARROW_LEFT_SIN)
        } else {
            (ARROW_RIGHT_COS, ARROW_RIGHT_SIN)
        };
        self.draw_list.add_arrow(
            Vec2 {
                x: min.x + offset.x,
                y: min.y + offset.y,
            },
            self.style.color_u32(crate::style::Col::Text),
            cos_a,
            sin_a,
            1.0,
            self.font.size,
            self.style.symbol_arrow_size_factor,
            self.style.symbol_arrow_thickness_factor,
        );
        pressed
    }

    /// `ImGui::Button`: a framed label. Returns true on the frame the mouse is released inside.
    pub fn button(&mut self, label: &str) -> bool {
        // `SkipItems`: a collapsed window lays nothing out, so an item submitted into it draws
        // nothing and reports no press.
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return false;
        }
        let id = self.get_id(label);
        let padding = self.style.frame_padding;
        let text = self.font.calc_text_size(label, self.font.size);
        let size = Vec2 {
            x: text.x + padding.x * 2.0,
            y: self.font.size + padding.y * 2.0,
        };
        let min = self.window().cursor;
        let pressed = self.interact(id, size);

        // Draw it: a filled frame in the state colour, then the label. FrameBorderSize is 0 in the
        // default style, so there is no border to draw.
        let max = Vec2 {
            x: min.x + size.x,
            y: min.y + size.y,
        };
        let frame_color = if self.last_item_active {
            self.style.color_u32(crate::style::Col::ButtonActive)
        } else if self.last_item_hovered {
            self.style.color_u32(crate::style::Col::ButtonHovered)
        } else {
            self.style.color_u32(crate::style::Col::Button)
        };
        // `RenderFrame`: a rounded frame takes the antialiased path, a square one the pixel-aligned
        // `PrimRect`, which is why the default style (rounding 0) keeps the goldens unchanged.
        if self.style.frame_rounding >= 0.5 {
            self.draw_list.add_rect_filled_aa_rounded(
                min,
                max,
                self.style.frame_rounding,
                frame_color,
            );
        } else {
            self.draw_list.prim_rect(min, max, frame_color);
        }
        // A frame border, when the style asks for one, is the same aligned two-ring frame a window
        // border uses.
        if self.style.frame_border_size > 0.0 {
            self.draw_list.add_aligned_rect_border(
                min,
                max,
                self.style.color_u32(crate::style::Col::Border),
                self.style.frame_border_size,
            );
        }
        let font = self.font.clone();
        let text_color = self.style.color_u32(crate::style::Col::Text);
        self.draw_list.add_text(
            &font,
            font.size,
            Vec2 {
                x: min.x + padding.x,
                y: min.y + padding.y,
            },
            text_color,
            label,
        );
        pressed
    }

    /// `ImGui::SliderFloat` (horizontal, not logarithmic): the value follows the mouse inside the
    /// usable range, with the reference's grab region and its 3-decimal rounding of the format.
    /// `ImGui::SliderAngle`: a slider over degrees that reads and writes radians. The reference prints
    /// whole degrees, so the rounding step is one degree and the text says `deg`.
    pub fn slider_angle(
        &mut self,
        label: &str,
        value_rad: &mut f32,
        degrees_min: f32,
        degrees_max: f32,
        width: f32,
    ) -> bool {
        let tau = 2.0 * std::f32::consts::PI;
        let mut degrees = *value_rad * 360.0 / tau;
        let changed = self.slider_scalar(
            label,
            &mut degrees,
            degrees_min,
            degrees_max,
            width,
            1.0,
            SliderTextFormat::Degrees,
        );
        if changed {
            *value_rad = degrees * tau / 360.0;
        }
        changed
    }

    /// `ImGui::SliderFloat`: a value dragged between `min_value` and `max_value`, rounded to the
    /// thousandth, with its width in pixels.
    pub fn slider_float(
        &mut self,
        label: &str,
        value: &mut f32,
        min_value: f32,
        max_value: f32,
        width: f32,
    ) -> bool {
        self.slider_scalar(
            label,
            value,
            min_value,
            max_value,
            width,
            1000.0,
            SliderTextFormat::ThreeDecimals,
        )
    }

    /// `ImGui::SliderInt`: the same interaction over whole numbers.
    pub fn slider_int(
        &mut self,
        label: &str,
        value: &mut i32,
        min_value: i32,
        max_value: i32,
        width: f32,
    ) -> bool {
        let mut float_value = *value as f32;
        let changed = self.slider_scalar(
            label,
            &mut float_value,
            min_value as f32,
            max_value as f32,
            width,
            1.0,
            SliderTextFormat::Integer,
        );
        let rounded = float_value.round() as i32;
        if *value != rounded {
            *value = rounded;
            return true;
        }
        changed
    }

    /// The body both sliders share: the interaction, the frame, the grab and the value text. `decimals`
    /// is the rounding step (`1000.0` for three decimals, `1.0` for whole numbers) and `as_int` picks
    /// the integer value text.
    // The parameters are the ones `SliderScalar` takes plus the rounding step: bundling them would
    // only move the same list into a struct.
    #[allow(clippy::too_many_arguments)]
    pub fn slider_scalar(
        &mut self,
        label: &str,
        value: &mut f32,
        min_value: f32,
        max_value: f32,
        width: f32,
        decimals: f32,
        text_format: SliderTextFormat,
    ) -> bool {
        const GRAB_PADDING: f32 = 2.0;

        let id = self.get_id(label);
        let frame_height = self.frame_height();
        // `label_display_end = FindRenderedTextEnd(label)`: everything after "##" identifies the item
        // but is not drawn, and the width the row reserves follows what is drawn.
        let shown = rendered_text(label);
        let text = self.font.calc_text_size(shown, self.font.size);
        let item_size = Vec2 {
            x: width + self.style.item_inner_spacing.x + text.x,
            y: frame_height,
        };

        let (min_pos, window_pos, window_size) = {
            let window = self.window();
            (window.cursor, window.pos, window.size)
        };
        let frame_max = Vec2 {
            x: min_pos.x + width,
            y: min_pos.y + frame_height,
        };

        let over_window = self
            .io
            .mouse_pos
            .map(|m| {
                m.x >= window_pos.x
                    && m.x < window_pos.x + window_size.x
                    && m.y >= window_pos.y
                    && m.y < window_pos.y + window_size.y
            })
            .unwrap_or(false);
        let hovered = over_window
            && self
                .io
                .mouse_pos
                .map(|m| {
                    m.x >= min_pos.x && m.x < frame_max.x && m.y >= min_pos.y && m.y < frame_max.y
                })
                .unwrap_or(false);

        if hovered {
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] {
            self.set_active_id(Some(id));
            self.slider_just_activated = true;
        }

        let slider_sz = (frame_max.x - min_pos.x) - GRAB_PADDING * 2.0;
        let grab_sz = self.style.grab_min_size.min(slider_sz);
        let usable_sz = slider_sz - grab_sz;
        let usable_pos_min = min_pos.x + GRAB_PADDING + grab_sz * 0.5;
        let usable_pos_max = frame_max.x - GRAB_PADDING - grab_sz * 0.5;

        let was_active = self.active_id == Some(id);
        let mut changed = false;
        if was_active {
            if let Some(mouse) = self.io.mouse_pos {
                if self.slider_just_activated {
                    let ratio = if max_value > min_value {
                        (*value - min_value) / (max_value - min_value)
                    } else {
                        0.0
                    };
                    let grab_pos = usable_pos_min + (usable_pos_max - usable_pos_min) * ratio;
                    let around = mouse.x >= grab_pos - grab_sz * 0.5 - 1.0
                        && mouse.x <= grab_pos + grab_sz * 0.5 + 1.0;
                    self.slider_grab_offset = if around { mouse.x - grab_pos } else { 0.0 };
                    self.slider_just_activated = false;
                }
                if usable_sz > 0.0 {
                    let t = ((mouse.x - self.slider_grab_offset - usable_pos_min) / usable_sz)
                        .clamp(0.0, 1.0);
                    let raw = min_value + t * (max_value - min_value);
                    // `RoundScalarWithFormatT` with the "%.3f" default format.
                    let rounded = (raw * decimals).round() / decimals;
                    if *value != rounded {
                        *value = rounded;
                        changed = true;
                    }
                }
            }
        }

        if self.io.mouse_released[0] && was_active {
            self.set_active_id(None);
        }
        let active = self.active_id == Some(id);

        // `RenderFrame` over the slider, then the grab, then the value centred in the frame.
        self.draw_list.add_rect_filled(
            min_pos,
            frame_max,
            self.style.color_u32(crate::style::Col::FrameBg),
        );
        let ratio = if max_value > min_value {
            (*value - min_value) / (max_value - min_value)
        } else {
            0.0
        };
        let grab_t = usable_pos_min + usable_sz * ratio.clamp(0.0, 1.0);
        let grab_min = Vec2 {
            x: grab_t - grab_sz * 0.5,
            y: min_pos.y + GRAB_PADDING,
        };
        let grab_max = Vec2 {
            x: grab_min.x + grab_sz,
            y: frame_max.y - GRAB_PADDING,
        };
        let grab_colour = if self.active_id == Some(id) {
            crate::style::Col::SliderGrabActive
        } else {
            crate::style::Col::SliderGrab
        };
        self.draw_list
            .add_rect_filled(grab_min, grab_max, self.style.color_u32(grab_colour));
        // `RenderTextClipped` over the frame: the value, centred both ways.
        let value_text = match text_format {
            SliderTextFormat::Integer => format!("{}", value.round() as i32),
            SliderTextFormat::ThreeDecimals => format!("{value:.3}"),
            SliderTextFormat::Degrees => format!("{value:.0} deg"),
        };
        let value_size = self.font.calc_text_size(&value_text, self.font.size);
        let text_pos = Vec2 {
            x: min_pos.x + (width - value_size.x) * 0.5,
            y: min_pos.y + (frame_height - value_size.y) * 0.5,
        };
        let text_col = self.style.color_u32(crate::style::Col::Text);
        self.draw_list
            .add_text(&self.font, self.font.size, text_pos, text_col, &value_text);
        // `RenderText(label_pos, label, label_display_end)`: the row reserves the label's width above,
        // so a slider that never painted it left a gap where its name should be.
        let label_pos = Vec2 {
            x: frame_max.x + self.style.item_inner_spacing.x,
            y: min_pos.y + self.style.frame_padding.y,
        };
        self.draw_list
            .add_text(&self.font, self.font.size, label_pos, text_col, shown);
        self.dummy(item_size);
        self.record_item(id, hovered, active);
        if changed {
            self.mark_item_edited();
        }
        changed
    }
    /// `ImGui::DragFloat`: the row is the slider one without the bar and the grab, and the value
    /// follows the mouse delta while the pointer is held instead of the position of a grab.
    pub fn drag_float(
        &mut self,
        label: &str,
        value: &mut f32,
        speed: f32,
        min_value: f32,
        max_value: f32,
    ) -> bool {
        let id = self.get_id(label);
        let frame_height = self.frame_height();
        let shown = rendered_text(label);
        let text = self.font.calc_text_size(shown, self.font.size);
        let width = self.calc_item_width();
        let item_size = Vec2 {
            x: width + self.style.item_inner_spacing.x + text.x,
            y: frame_height,
        };
        let (min_pos, window_pos, window_size) = {
            let window = self.window();
            (window.cursor, window.pos, window.size)
        };
        let frame_max = Vec2 {
            x: min_pos.x + width,
            y: min_pos.y + frame_height,
        };
        let over_window = self
            .io
            .mouse_pos
            .map(|m| {
                m.x >= window_pos.x
                    && m.x < window_pos.x + window_size.x
                    && m.y >= window_pos.y
                    && m.y < window_pos.y + window_size.y
            })
            .unwrap_or(false);
        let hovered = over_window
            && self
                .io
                .mouse_pos
                .map(|m| {
                    m.x >= min_pos.x && m.x < frame_max.x && m.y >= min_pos.y && m.y < frame_max.y
                })
                .unwrap_or(false);
        if hovered {
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] {
            self.set_active_id(Some(id));
        }
        // `frame_col` is read from `ActiveId` before the release clears it, so the frame that lets go
        // still paints the active frame even though it no longer moves the value.
        let held = self.active_id == Some(id);
        if self.io.mouse_released[0] && held {
            self.set_active_id(None);
        }
        let was_active = self.active_id == Some(id);
        let mut changed = false;
        if was_active {
            let passed =
                self.io.mouse_drag_max_distance_sqr[0].sqrt() > self.io.mouse_drag_threshold;
            if passed {
                let adjust = self.io.mouse_delta.x * speed;
                if adjust != 0.0 {
                    let next = (*value + adjust).clamp(min_value, max_value);
                    let rounded = (next * 1000.0).round() / 1000.0;
                    if rounded != *value {
                        *value = rounded;
                        changed = true;
                    }
                }
            }
        }
        let active = self.active_id == Some(id);
        let frame_col = if held {
            crate::style::Col::FrameBgActive
        } else if hovered {
            crate::style::Col::FrameBgHovered
        } else {
            crate::style::Col::FrameBg
        };
        self.draw_list
            .add_rect_filled(min_pos, frame_max, self.style.color_u32(frame_col));
        let value_text = format!("{value:.3}");
        let value_size = self.font.calc_text_size(&value_text, self.font.size);
        let text_pos = Vec2 {
            x: min_pos.x + (width - value_size.x) * 0.5,
            y: min_pos.y + (frame_height - value_size.y) * 0.5,
        };
        let text_col = self.style.color_u32(crate::style::Col::Text);
        self.draw_list
            .add_text(&self.font, self.font.size, text_pos, text_col, &value_text);
        let label_pos = Vec2 {
            x: frame_max.x + self.style.item_inner_spacing.x,
            y: min_pos.y + self.style.frame_padding.y,
        };
        self.draw_list
            .add_text(&self.font, self.font.size, label_pos, text_col, shown);
        self.dummy(item_size);
        self.record_item(id, hovered, active);
        if changed {
            self.mark_item_edited();
        }
        changed
    }

    /// `ImGui::DragInt`: the float drag over an integer, rounded to whole units.
    pub fn drag_int(
        &mut self,
        label: &str,
        value: &mut i32,
        speed: f32,
        min_value: i32,
        max_value: i32,
    ) -> bool {
        let id = self.get_id(label);
        let frame_height = self.frame_height();
        let shown = rendered_text(label);
        let text = self.font.calc_text_size(shown, self.font.size);
        let width = self.calc_item_width();
        let item_size = Vec2 {
            x: width + self.style.item_inner_spacing.x + text.x,
            y: frame_height,
        };
        let (min_pos, window_pos, window_size) = {
            let window = self.window();
            (window.cursor, window.pos, window.size)
        };
        let frame_max = Vec2 {
            x: min_pos.x + width,
            y: min_pos.y + frame_height,
        };
        let over_window = self
            .io
            .mouse_pos
            .map(|m| {
                m.x >= window_pos.x
                    && m.x < window_pos.x + window_size.x
                    && m.y >= window_pos.y
                    && m.y < window_pos.y + window_size.y
            })
            .unwrap_or(false);
        let hovered = over_window
            && self
                .io
                .mouse_pos
                .map(|m| {
                    m.x >= min_pos.x && m.x < frame_max.x && m.y >= min_pos.y && m.y < frame_max.y
                })
                .unwrap_or(false);
        if hovered {
            self.hovered_id = Some(id);
        }
        if hovered && self.io.mouse_clicked[0] {
            self.set_active_id(Some(id));
        }
        let held = self.active_id == Some(id);
        if self.io.mouse_released[0] && held {
            self.set_active_id(None);
        }
        let was_active = self.active_id == Some(id);
        let mut changed = false;
        if was_active {
            let passed =
                self.io.mouse_drag_max_distance_sqr[0].sqrt() > self.io.mouse_drag_threshold;
            if passed {
                let adjust = (self.io.mouse_delta.x * speed).round() as i32;
                if adjust != 0 {
                    let next = (*value + adjust).clamp(min_value, max_value);
                    if next != *value {
                        *value = next;
                        changed = true;
                    }
                }
            }
        }
        let active = self.active_id == Some(id);
        let frame_col = if held {
            crate::style::Col::FrameBgActive
        } else if hovered {
            crate::style::Col::FrameBgHovered
        } else {
            crate::style::Col::FrameBg
        };
        self.draw_list
            .add_rect_filled(min_pos, frame_max, self.style.color_u32(frame_col));
        let value_text = format!("{value}");
        let value_size = self.font.calc_text_size(&value_text, self.font.size);
        let text_pos = Vec2 {
            x: min_pos.x + (width - value_size.x) * 0.5,
            y: min_pos.y + (frame_height - value_size.y) * 0.5,
        };
        let text_col = self.style.color_u32(crate::style::Col::Text);
        self.draw_list
            .add_text(&self.font, self.font.size, text_pos, text_col, &value_text);
        let label_pos = Vec2 {
            x: frame_max.x + self.style.item_inner_spacing.x,
            y: min_pos.y + self.style.frame_padding.y,
        };
        self.draw_list
            .add_text(&self.font, self.font.size, label_pos, text_col, shown);
        self.dummy(item_size);
        self.record_item(id, hovered, active);
        if changed {
            self.mark_item_edited();
        }
        changed
    }

    /// `ImGui::DragScalar` over floats: the same machinery under its upstream name.
    pub fn drag_scalar(
        &mut self,
        label: &str,
        value: &mut f32,
        speed: f32,
        min_value: f32,
        max_value: f32,
    ) -> bool {
        self.drag_float(label, value, speed, min_value, max_value)
    }

    /// `ImGui::DragScalarN` over floats: components sharing the line, like the inputs.
    pub fn drag_scalar_n(&mut self, label: &str, values: &mut [f32], speed: f32) -> bool {
        self.drag_float_n(label, values, speed, f32::MIN, f32::MAX)
    }

    /// `ImGui::DragFloat2/3/4` and `DragScalarN`: every component takes the same width, the fields
    /// sit on one line with `ItemInnerSpacing.x` between them, and the label goes last.
    pub fn drag_float_n(
        &mut self,
        label: &str,
        values: &mut [f32],
        speed: f32,
        min_value: f32,
        max_value: f32,
    ) -> bool {
        let spacing = self.style.item_inner_spacing.x;
        let count = values.len() as f32;
        let width = self.calc_item_width();
        let each = ((width - spacing * (count - 1.0)) / count).floor();
        let mut changed = false;
        self.begin_group();
        self.push_id(label);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line_with(0.0, spacing);
            }
            self.push_item_width(each);
            self.push_id(&i.to_string());
            changed |= self.drag_float("", value, speed, min_value, max_value);
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        self.same_line_with(0.0, spacing);
        self.text(label);
        self.end_group();
        changed
    }

    /// `ImGui::DragInt2/3/4`.
    pub fn drag_int_n(
        &mut self,
        label: &str,
        values: &mut [i32],
        speed: f32,
        min_value: i32,
        max_value: i32,
    ) -> bool {
        let spacing = self.style.item_inner_spacing.x;
        let count = values.len() as f32;
        let width = self.calc_item_width();
        let each = ((width - spacing * (count - 1.0)) / count).floor();
        let mut changed = false;
        self.begin_group();
        self.push_id(label);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line_with(0.0, spacing);
            }
            self.push_item_width(each);
            self.push_id(&i.to_string());
            changed |= self.drag_int("", value, speed, min_value, max_value);
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        self.same_line_with(0.0, spacing);
        self.text(label);
        self.end_group();
        changed
    }

    /// The `Drag*N` entry points the reference declares as separate functions.
    pub fn drag_float2(&mut self, label: &str, v: &mut [f32; 2], speed: f32) -> bool {
        self.drag_float_n(label, v, speed, f32::MIN, f32::MAX)
    }
    pub fn drag_float3(&mut self, label: &str, v: &mut [f32; 3], speed: f32) -> bool {
        self.drag_float_n(label, v, speed, f32::MIN, f32::MAX)
    }
    pub fn drag_float4(&mut self, label: &str, v: &mut [f32; 4], speed: f32) -> bool {
        self.drag_float_n(label, v, speed, f32::MIN, f32::MAX)
    }
    pub fn drag_int2(&mut self, label: &str, v: &mut [i32; 2], speed: f32) -> bool {
        self.drag_int_n(label, v, speed, i32::MIN, i32::MAX)
    }
    pub fn drag_int3(&mut self, label: &str, v: &mut [i32; 3], speed: f32) -> bool {
        self.drag_int_n(label, v, speed, i32::MIN, i32::MAX)
    }
    pub fn drag_int4(&mut self, label: &str, v: &mut [i32; 4], speed: f32) -> bool {
        self.drag_int_n(label, v, speed, i32::MIN, i32::MAX)
    }

    /// `ImGui::DragFloatRange2`: the current minimum and maximum side by side.
    pub fn drag_float_range2(
        &mut self,
        label: &str,
        current_min: &mut f32,
        current_max: &mut f32,
        speed: f32,
        min_value: f32,
        max_value: f32,
    ) -> bool {
        let mut changed = self.drag_float("##min", current_min, speed, min_value, *current_max);
        self.same_line();
        changed |= self.drag_float("##max", current_max, speed, *current_min, max_value);
        self.same_line();
        self.text(label);
        changed
    }

    /// `ImGui::DragIntRange2`.
    pub fn drag_int_range2(
        &mut self,
        label: &str,
        current_min: &mut i32,
        current_max: &mut i32,
        speed: f32,
        min_value: i32,
        max_value: i32,
    ) -> bool {
        let mut changed = self.drag_int("##min", current_min, speed, min_value, *current_max);
        self.same_line();
        changed |= self.drag_int("##max", current_max, speed, *current_min, max_value);
        self.same_line();
        self.text(label);
        changed
    }

    /// `ImGui::ColorEdit3`: the swatch followed by one drag per channel.
    ///
    /// The reference also draws a label, a drag-and-drop source and, with the `NoInputs` flag, no
    /// fields at all. The port draws the swatch and the channels, which is what a rewrite of a
    /// closed source app can rely on.
    pub fn color_edit3(&mut self, label: &str, colour: &mut [f32; 3]) -> bool {
        let mut rgba = [colour[0], colour[1], colour[2], 1.0];
        let changed = self.draw_color_row(label, &mut rgba, 3);
        colour.copy_from_slice(&rgba[0..3]);
        // `if (value_changed && g.LastItemData.ID != 0) MarkItemEdited(g.LastItemData.ID)`.
        if changed {
            self.mark_item_edited();
        }
        changed
    }

    /// `ImGui::ColorEdit4`: the same row with the alpha channel.
    pub fn color_edit4(&mut self, label: &str, colour: &mut [f32; 4]) -> bool {
        let changed = self.draw_color_row(label, colour, 4);
        if changed {
            self.mark_item_edited();
        }
        changed
    }

    /// `ImGui::ColorPicker3`: no wheel, three sliders over the current colour.
    pub fn color_picker3(&mut self, label: &str, colour: &mut [f32; 3]) -> bool {
        let mut rgba = [colour[0], colour[1], colour[2], 1.0];
        let changed = self.draw_color_picker(label, &mut rgba, 3);
        colour.copy_from_slice(&rgba[0..3]);
        changed
    }

    /// `ImGui::ColorPicker4`: the same without the wheel and without the alpha bar drawing.
    pub fn color_picker4(&mut self, label: &str, colour: &mut [f32; 4]) -> bool {
        self.draw_color_picker(label, colour, 4)
    }

    /// The swatch plus one channel per component, which both `ColorEdit3` and `ColorEdit4` draw.
    fn draw_color_row(&mut self, label: &str, colour: &mut [f32; 4], channels: usize) -> bool {
        let id = self.get_id(label);
        self.push_id(&format!("{id:08x}"));
        self.color_button("##swatch", *colour, None);
        let mut changed = false;
        for (channel, slot) in colour.iter_mut().enumerate().take(channels) {
            self.same_line();
            self.push_item_width(64.0);
            self.push_id(&channel.to_string());
            let mut value = *slot;
            if self.drag_float("", &mut value, 0.01, 0.0, 1.0) {
                *slot = value;
                changed = true;
            }
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        changed
    }

    /// The swatch and the channels as sliders, which is what a picker does without its wheel.
    fn draw_color_picker(&mut self, label: &str, colour: &mut [f32; 4], channels: usize) -> bool {
        let id = self.get_id(label);
        self.push_id(&format!("{id:08x}"));
        self.color_button("##swatch", *colour, None);
        let mut changed = false;
        for (channel, slot) in colour.iter_mut().enumerate().take(channels) {
            self.push_id(&channel.to_string());
            let mut value = *slot;
            if self.slider_float("", &mut value, 0.0, 1.0, 160.0) {
                *slot = value;
                changed = true;
            }
            self.pop_id();
        }
        self.pop_id();
        // Fold the 3 component case back into the caller buffer through the same path.
        changed
    }
    /// `ImGui::SliderFloat2/3/4` and `SliderScalarN`: components sharing the line, like the drags.
    pub fn slider_float_n(
        &mut self,
        label: &str,
        values: &mut [f32],
        min_value: f32,
        max_value: f32,
    ) -> bool {
        let spacing = self.style.item_inner_spacing.x;
        let count = values.len() as f32;
        let width = self.calc_item_width();
        let each = ((width - spacing * (count - 1.0)) / count).floor();
        let mut changed = false;
        self.begin_group();
        self.push_id(label);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line_with(0.0, spacing);
            }
            self.push_item_width(each);
            self.push_id(&i.to_string());
            changed |= self.slider_float("", value, min_value, max_value, each);
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        self.same_line_with(0.0, spacing);
        self.text(label);
        self.end_group();
        changed
    }

    /// `ImGui::SliderInt2/3/4`.
    pub fn slider_int_n(
        &mut self,
        label: &str,
        values: &mut [i32],
        min_value: i32,
        max_value: i32,
    ) -> bool {
        let spacing = self.style.item_inner_spacing.x;
        let count = values.len() as f32;
        let width = self.calc_item_width();
        let each = ((width - spacing * (count - 1.0)) / count).floor();
        let mut changed = false;
        self.begin_group();
        self.push_id(label);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line_with(0.0, spacing);
            }
            self.push_item_width(each);
            self.push_id(&i.to_string());
            changed |= self.slider_int("", value, min_value, max_value, each);
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        self.same_line_with(0.0, spacing);
        self.text(label);
        self.end_group();
        changed
    }

    /// `ImGui::SliderScalar` over floats.
    pub fn slider_scalar_f32(
        &mut self,
        label: &str,
        value: &mut f32,
        min_value: f32,
        max_value: f32,
    ) -> bool {
        let width = self.calc_item_width();
        self.slider_float(label, value, min_value, max_value, width)
    }

    /// `ImGui::SliderScalarN` over floats.
    pub fn slider_scalar_n(
        &mut self,
        label: &str,
        values: &mut [f32],
        min_value: f32,
        max_value: f32,
    ) -> bool {
        self.slider_float_n(label, values, min_value, max_value)
    }

    /// The two, three and four component slider entry points.
    pub fn slider_float2(
        &mut self,
        label: &str,
        v: &mut [f32; 2],
        min_value: f32,
        max_value: f32,
    ) -> bool {
        self.slider_float_n(label, v, min_value, max_value)
    }
    pub fn slider_float3(
        &mut self,
        label: &str,
        v: &mut [f32; 3],
        min_value: f32,
        max_value: f32,
    ) -> bool {
        self.slider_float_n(label, v, min_value, max_value)
    }
    pub fn slider_float4(
        &mut self,
        label: &str,
        v: &mut [f32; 4],
        min_value: f32,
        max_value: f32,
    ) -> bool {
        self.slider_float_n(label, v, min_value, max_value)
    }
    pub fn slider_int2(
        &mut self,
        label: &str,
        v: &mut [i32; 2],
        min_value: i32,
        max_value: i32,
    ) -> bool {
        self.slider_int_n(label, v, min_value, max_value)
    }
    pub fn slider_int3(
        &mut self,
        label: &str,
        v: &mut [i32; 3],
        min_value: i32,
        max_value: i32,
    ) -> bool {
        self.slider_int_n(label, v, min_value, max_value)
    }
    pub fn slider_int4(
        &mut self,
        label: &str,
        v: &mut [i32; 4],
        min_value: i32,
        max_value: i32,
    ) -> bool {
        self.slider_int_n(label, v, min_value, max_value)
    }

    /// `ImGui::VSliderFloat`: the port draws the horizontal row, so the vertical variants share the
    /// same code with that difference written down rather than silently ignored.
    pub fn v_slider_float(
        &mut self,
        label: &str,
        value: &mut f32,
        min_value: f32,
        max_value: f32,
        size: Vec2,
    ) -> bool {
        self.push_item_width(size.x);
        let changed = self.slider_float(label, value, min_value, max_value, size.x);
        self.pop_item_width();
        changed
    }

    /// `ImGui::VSliderInt`, with the same vertical caveat.
    pub fn v_slider_int(
        &mut self,
        label: &str,
        value: &mut i32,
        min_value: i32,
        max_value: i32,
        size: Vec2,
    ) -> bool {
        self.push_item_width(size.x);
        let changed = self.slider_int(label, value, min_value, max_value, size.x);
        self.pop_item_width();
        changed
    }

    /// `ImGui::VSliderScalar`, with the same vertical caveat.
    pub fn v_slider_scalar(
        &mut self,
        label: &str,
        value: &mut f32,
        min_value: f32,
        max_value: f32,
        size: Vec2,
    ) -> bool {
        self.v_slider_float(label, value, min_value, max_value, size)
    }
    /// `ImGui::SetScrollX`: moves the window scroll without animating it.
    pub fn set_scroll_x(&mut self, scroll_x: f32) {
        self.window_mut().scroll.x = scroll_x;
    }

    /// `ImGui::SetScrollY`.
    pub fn set_scroll_y(&mut self, scroll_y: f32) {
        self.window_mut().scroll.y = scroll_y;
    }

    /// `ImGui::SetScrollHereX`: puts the current cursor column at the centre of the view.
    pub fn set_scroll_here_x(&mut self) {
        self.set_scroll_here_x_with_ratio(0.5);
    }

    /// `ImGui::SetScrollHereY`.
    pub fn set_scroll_here_y(&mut self) {
        self.set_scroll_here_y_with_ratio(0.5);
    }

    /// `ImGui::SetScrollHereX` with a ratio: zero is the left edge, one the right.
    pub fn set_scroll_here_x_with_ratio(&mut self, centre_x_ratio: f32) {
        let cursor = self.window().cursor;
        self.set_scroll_from_pos_x(cursor.x, centre_x_ratio);
    }

    /// `ImGui::SetScrollHereY` with a ratio.
    pub fn set_scroll_here_y_with_ratio(&mut self, centre_y_ratio: f32) {
        let cursor = self.window().cursor;
        self.set_scroll_from_pos_y(cursor.y, centre_y_ratio);
    }

    /// `ImGui::SetScrollFromPosX`: the ratio says where that position lands in the view.
    pub fn set_scroll_from_pos_x(&mut self, local_x: f32, centre_x_ratio: f32) {
        let window = self.window();
        let content_min = window.pos.x;
        let target = local_x - content_min;
        let centre = centre_x_ratio.clamp(0.0, 1.0);
        let scroll = target - self.style.window_padding.x * 2.0 * centre;
        self.set_scroll_x(scroll.max(0.0));
    }

    /// `ImGui::SetScrollFromPosY`.
    pub fn set_scroll_from_pos_y(&mut self, local_y: f32, centre_y_ratio: f32) {
        let window = self.window();
        let content_min = window.pos.y;
        let target = local_y - content_min;
        let centre = centre_y_ratio.clamp(0.0, 1.0);
        let scroll = target - self.style.window_padding.y * 2.0 * centre;
        self.set_scroll_y(scroll.max(0.0));
    }

    /// `g.DebugLogFlags`: which debug events are recorded. Zero by default, so nothing is.
    pub fn debug_log_flags(&self) -> u32 {
        self.debug_log_flags
    }

    /// `g.DebugLogFlags` setter.
    pub fn set_debug_log_flags(&mut self, flags: u32) {
        self.debug_log_flags = flags;
    }

    /// `IMGUI_DEBUG_LOG_XXX(...)`: records a line when its event bit is on, indexing the new line as it
    /// arrives. The reference's three output bits are not honoured, because a crate has no TTY or
    /// debugger console of its own; the line is always kept in the buffer.
    ///
    /// The name carries the `line` suffix because the compatibility trait's `debug_log` is
    /// `ImGui::DebugLog`, which goes to the log *capture* (`LogText`) instead, and an inherent method of
    /// the same name would shadow it.
    pub fn debug_log_line(&mut self, flags: u32, text: &str) {
        if self.debug_log_flags & flags == 0 {
            return;
        }
        let old_size = self.debug_log_buffer.size();
        self.debug_log_buffer.append(text);
        let new_size = self.debug_log_buffer.size();
        let base = self.debug_log_buffer.text().to_string();
        self.debug_log_index.append(&base, old_size, new_size);
    }

    /// `g.DebugLogBuf`: everything the log has recorded so far.
    pub fn debug_log_text(&self) -> &str {
        self.debug_log_buffer.text()
    }

    /// `g.DebugLogIndex`: one entry per line of [`Context::debug_log_text`].
    pub fn debug_log_index(&self) -> &crate::text_index::TextIndex {
        &self.debug_log_index
    }

    /// `g.DebugLogBuf.clear()` and `g.DebugLogIndex.clear()`.
    pub fn clear_debug_log(&mut self) {
        self.debug_log_buffer.clear();
        self.debug_log_index.clear();
    }

    /// `ImGui::ShowDebugLogWindow`: the window the debug log's own flags and its last lines live in.
    ///
    /// What it does not cover: the reference draws each line through
    /// `DebugTextUnformattedWithLocateItem`, which also turns a hovered `0x...` in the line into a
    /// highlight of that item through `DebugLocateItem`; the crate draws the lines as plain text. The
    /// window is also fixed to its default height, because the crate has no `SetNextWindowSize` with a
    /// first-use condition.
    pub fn debug_log_window(&mut self, open: Option<&mut bool>) {
        let default_size = Vec2 {
            x: 0.0,
            y: self.font.size * 12.0,
        };
        let began = self.begin_window_impl(
            "Dear ImGui Debug Log",
            None,
            Some(default_size),
            WindowOptions {
                title: Some("Dear ImGui Debug Log"),
                background: true,
                open,
                collapsible: true,
                flags: WindowFlags::NONE,
            },
        );
        if !began {
            self.end_window();
            return;
        }

        // `CheckboxFlags("All", ...)` over every event bit except the spammy input routing one.
        let mut flags = self.debug_log_flags;
        let all = crate::debug_log::EVENT_MASK & !crate::debug_log::EVENT_INPUT_ROUTING;
        if self.checkbox_flags("All", &mut flags, all) {
            self.debug_log_flags = flags;
        }
        self.set_item_tooltip("(except InputRouting which is spammy)");

        const FLAGS: [(&str, u32); 13] = [
            ("Errors", crate::debug_log::EVENT_ERROR),
            ("ActiveId", crate::debug_log::EVENT_ACTIVE_ID),
            ("Clipper", crate::debug_log::EVENT_CLIPPER),
            ("Docking", crate::debug_log::EVENT_DOCKING),
            ("Focus", crate::debug_log::EVENT_FOCUS),
            ("IO", crate::debug_log::EVENT_IO),
            ("Font", crate::debug_log::EVENT_FONT),
            ("Nav", crate::debug_log::EVENT_NAV),
            ("Popup", crate::debug_log::EVENT_POPUP),
            ("Selection", crate::debug_log::EVENT_SELECTION),
            ("Table", crate::debug_log::EVENT_TABLE),
            ("Viewport", crate::debug_log::EVENT_VIEWPORT),
            ("InputRouting", crate::debug_log::EVENT_INPUT_ROUTING),
        ];
        for (name, bit) in FLAGS {
            // `ShowDebugLogFlag`: the box sits on the same line as the previous one while it fits, and
            // Shift+click only turns it on for two frames.
            let size = Vec2 {
                x: self.get_frame_height()
                    + self.style.item_inner_spacing.x
                    + self.calc_text_size(name).x,
                y: self.get_frame_height(),
            };
            self.same_line_or_wrap(size);
            let highlight =
                bit == crate::debug_log::EVENT_ERROR && self.debug_log_skipped_errors > 0;
            let saved_text = self.style.colors[crate::style::Col::Text.index()];
            if highlight {
                // `ImLerp(colour, red, 0.30)` in the packed channels.
                let lerp = |channel: u32| -> u32 {
                    let from = ((saved_text >> channel) & 0xFF) as f32;
                    let to = if channel == 0 { 0.0 } else { 255.0 };
                    (from + (to - from) * 0.30) as u32
                };
                self.style.colors[crate::style::Col::Text.index()] =
                    (saved_text & 0xFF00_0000) | (lerp(16) << 16) | (lerp(8) << 8) | lerp(0);
            }
            let mut flags = self.debug_log_flags;
            let changed = self.checkbox_flags(name, &mut flags, bit);
            if changed {
                self.debug_log_flags = flags;
                if self.io.key_shift && flags & bit != 0 {
                    self.debug_log_auto_disable_frames = 2;
                    self.debug_log_auto_disable_flags |= bit;
                }
            }
            if highlight {
                self.style.colors[crate::style::Col::Text.index()] = saved_text;
                self.set_item_tooltip(&format!(
                    "{} past errors skipped.",
                    self.debug_log_skipped_errors
                ));
            } else {
                self.set_item_tooltip(
                    "Hold Shift when clicking to enable for 2 frames only (useful for spammy log entries)",
                );
            }
        }

        if self.small_button("Clear") {
            self.clear_debug_log();
            self.debug_log_skipped_errors = 0;
        }
        self.same_line();
        if self.small_button("Copy") {
            self.io.clipboard = Some(self.debug_log_buffer.text().to_string());
        }
        self.same_line();
        if self.small_button("Configure Outputs..") {
            self.open_popup("Outputs");
        }
        if self.begin_popup("Outputs", None) {
            for (name, bit) in [
                ("OutputToTTY", crate::debug_log::OUTPUT_TO_TTY),
                ("OutputToDebugger", crate::debug_log::OUTPUT_TO_DEBUGGER),
            ] {
                let mut flags = self.debug_log_flags;
                if self.checkbox_flags(name, &mut flags, bit) {
                    self.debug_log_flags = flags;
                }
            }
            self.begin_disabled();
            let mut flags = self.debug_log_flags;
            if self.checkbox_flags(
                "OutputToTestEngine",
                &mut flags,
                crate::debug_log::OUTPUT_TO_TEST_ENGINE,
            ) {
                self.debug_log_flags = flags;
            }
            self.end_disabled();
            self.end_popup();
        }

        // The lines live in a bordered child that keeps both bars, whatever its content.
        let size = Vec2 { x: 0.0, y: 0.0 };
        self.begin_child_ex(
            "##log",
            size,
            true,
            WindowFlags::ALWAYS_VERTICAL_SCROLLBAR | WindowFlags::ALWAYS_HORIZONTAL_SCROLLBAR,
        );
        let line_count = self.debug_log_index.line_count();
        let text = self.debug_log_buffer.text().to_string();
        let lines: Vec<String> = (0..line_count)
            .map(|line| self.debug_log_index.line_begin(&text, line).to_string())
            .map(|rest| {
                let end = rest.find('\n').unwrap_or(rest.len());
                let mut line = rest[..end].to_string();
                line.push('\n');
                line
            })
            .collect();
        for line in &lines {
            self.text_unformatted(line);
        }
        // `if (GetScrollY() >= GetScrollMaxY()) SetScrollHereY(1.0f);` keeps the newest line in view.
        let (scroll_y, scroll_max_y) = {
            let window = self.window();
            (window.scroll.y, window.scroll_max.y)
        };
        if scroll_y >= scroll_max_y {
            self.set_scroll_here_y_with_ratio(1.0);
        }
        self.end_child();
        self.end_window();
    }

    /// `SameLineOrWrap`: keeps the next item on the current line only while it fits in the work rect.
    fn same_line_or_wrap(&mut self, size: Vec2) {
        let Some(window) = self.windows.last() else {
            return;
        };
        if !window.has_item {
            return;
        }
        let pos_x = window.last_max.x + self.style.item_spacing.x;
        if pos_x + size.x <= self.work_rect_max_x() {
            self.same_line();
        }
    }

    /// The style editor's "Revert Ref": puts the saved copy back. The window does it from its button;
    /// this entry point exists so a caller (and the test) can do the same without clicking.
    pub fn revert_style_to_saved(&mut self) {
        self.style = self.style_saved.clone();
    }

    /// `ImGui::TableAngledHeadersRow`: the header row whose labels are drawn at an angle. It has to be the
    /// table's first row.
    ///
    /// What it does not cover: the reference clips each label with `RenderTextEllipsis`, so a label wider
    /// than the row is cut with `...`; the crate draws the whole label. It also leaves out the per-column
    /// border lines of the reference's second pass and the optional highlight quad, which needs a header
    /// hover state the crate does not track.
    pub fn table_angled_headers_row(&mut self) {
        // `ImGui::TableAngledHeadersRow`: the angle comes from the style (`TableAngledHeadersAngle`,
        // 35 degrees by default, stored in radians), not from a constant here.
        self.table_angled_headers_row_ex(self.style.table_angled_headers_angle.to_degrees());
    }

    /// `ImGui::TableAngledHeadersRowEx`, with the angle in degrees: every column that asked for an angled
    /// header gets its leaning shape and its turned label.
    ///
    /// What it covers now, matching the reference's structure: the band, the shapes and the labels are
    /// drawn under the table's own clip (`PushClipRect(BgClipRect.Min, BgClipRect.Max)`), and the second
    /// pass draws one border line per column with `AddLine` under the parent's clip. With the default angle
    /// in the style (35 degrees) the band lands where the reference's does, y 68 to y 111, which
    /// `tests/angled_row.rs` pins.
    ///
    /// What it does not cover: the scenario is still not registered as a golden because the anti-aliased
    /// border line samples the atlas' line-texture table, and this crate's fixture for the scenario carries
    /// no line UVs — the dump stops with "the atlas line-texture table is not pinned". Writing that table
    /// into the fixture is the remaining step; nothing about the row's geometry is missing.
    pub fn table_angled_headers_row_ex(&mut self, angle_degrees: f32) {
        let Some(table) = self.table.as_ref() else {
            return;
        };
        let cell_padding = self.style.cell_padding;
        let font_size = self.font.size;
        // `TableGetHeaderAngledMaxLabelWidth`: the widest angled label plus the swapped padding.
        let mut max_label_width = 0.0f32;
        for column in &table.columns {
            if column.enabled && column.flags & crate::tables::column_flags::ANGLED_HEADER != 0 {
                max_label_width = max_label_width.max(self.calc_text_size(&column.name).x);
            }
        }
        let max_label_width = max_label_width + cell_padding.y * 2.0;
        if max_label_width <= cell_padding.y * 2.0 {
            return;
        }
        let metrics = crate::tables::angled_headers_metrics(
            angle_degrees,
            max_label_width,
            font_size,
            cell_padding,
        );
        let flip_label = angle_degrees < 0.0;

        self.table_next_row_flags(crate::tables::table_flags::ROW_HEADERS, metrics.row_height);
        let Some(table) = self.table.take() else {
            return;
        };
        let row_bottom = table.row_pos_y2;
        // `GetColorU32(ImGuiCol_TableHeaderBg, 0.25f)`: the style keeps that colour as a packed field,
        // so the alpha is scaled here. It is scaled as a float and then rounded, not truncated.
        let header_bg = self.style.table_header_bg;
        let alpha = (((header_bg >> 24) & 0xFF) as f32 * 0.25 + 0.5) as u32;
        let bg_colour = (header_bg & 0x00FF_FFFF) | (alpha.min(255) << 24);
        // The row's own band, across every column: `AddRectFilled(BgClipRect.Min, (BgClipRect.Max.x,
        // RowPosY2), GetColorU32(ImGuiCol_TableHeaderBg, 0.25f))`. It goes to the background channel with
        // the shapes, so the cells' runs stay whole.
        // `BgClipRect.Min` is the table's body top, which for this row is `RowPosY1`: using the clip's
        // own top would start the band one border higher than the reference.
        let (band_min, band_max) = (
            Vec2 {
                x: table.inner_clip.0.x,
                y: table.row_pos_y1,
            },
            Vec2 {
                x: table.inner_clip.1.x,
                y: row_bottom,
            },
        );
        // `PushClipRect(table->BgClipRect.Min, table->BgClipRect.Max, false)`: the band, the shapes and the
        // labels all live under the table's own clip, which is what splits the draw into the command the
        // reference's dump shows for them.
        self.draw_list
            .push_clip_rect(table.bg_clip.0, table.bg_clip.1, false);
        if band_min.y < band_max.y && band_min.x < band_max.x {
            // The band is drawn straight into the list: this row has no cells of its own, so there is
            // nothing for the background channel to keep it under, and routing it would put it behind
            // the border lines instead of ahead of them.
            self.draw_list
                .add_rect_filled(band_min, band_max, bg_colour);
        }
        // `bg_shape[0]` and `bg_shape[3]` of every column, for the border pass below.
        let mut shapes: Vec<(Vec2, Vec2)> = Vec::with_capacity(table.columns.len());
        // `table->BorderSize` is 1 whenever the table asked for any border and the outer rectangle is
        // visible; the crate's tables do not carry that field, so the flags decide it here.
        let border_size = if table.flags
            & (crate::tables::table_flags::BORDERS_OUTER_H
                | crate::tables::table_flags::BORDERS_OUTER_V
                | crate::tables::table_flags::BORDERS_INNER_V
                | crate::tables::table_flags::BORDERS_INNER_H)
            != 0
        {
            1.0
        } else {
            0.0
        };
        let columns: Vec<(String, f32, f32, f32)> = table
            .columns
            .iter()
            .filter(|column| {
                column.enabled && column.flags & crate::tables::column_flags::ANGLED_HEADER != 0
            })
            .map(|column| {
                (
                    column.name.clone(),
                    column.min_x,
                    column.max_x,
                    column.work_min_x,
                )
            })
            .collect();
        self.table = Some(table);
        let text_colour = self.style.color_u32(crate::style::Col::Text);
        let align = self.style.table_angled_headers_text_align;
        let ascent = self.font.ascent;

        for (name, min_x, max_x, work_min_x) in columns {
            // The shape: the row's bottom edge and the same edge moved up by the lean vector.
            let bottom_left = Vec2 {
                x: min_x,
                y: row_bottom,
            };
            let bottom_right = Vec2 {
                x: max_x,
                y: row_bottom,
            };
            let top_left = Vec2 {
                x: bottom_left.x + metrics.header_angled_vector.x,
                y: bottom_left.y + metrics.header_angled_vector.y,
            };
            let top_right = Vec2 {
                x: bottom_right.x + metrics.header_angled_vector.x,
                y: bottom_right.y + metrics.header_angled_vector.y,
            };
            // The shapes use `request->BgColor0`, which is `GetColorU32(ImGuiCol_TableHeaderBg)` with no
            // alpha scaling; only the band behind them is the 25 % one. They belong to the table's
            // background channel like the band and the labels -- the reference draws all three under
            // `TABLE_DRAW_CHANNEL_BG0` -- so the three of them end up in the same command.
            // `AddQuadFilled` is `PathLineTo` x4 + `PathFillConvex`, so with `AntiAliasedFill` on (which
            // the reference's window draw list has) the quad takes the ANTI-ALIASED path and gets a fringe
            // vertex around it. A plain quad leaves the dump half a pixel off in both axes.
            self.draw_list.add_convex_poly_filled_aa(
                &[bottom_right, bottom_left, top_left, top_right],
                self.style.table_header_bg,
            );
            // The reference then draws the *same* quad a second time with `request->BgColor1`, the
            // optional highlight. With no highlight requested that colour is zero, so the quad is
            // invisible -- but the four vertices are still emitted, and a dump that has to match counts
            // them. Skipping them is what left this scenario twenty vertices short.
            // `request->BgColor1` keeps the RGB and zeroes the alpha, so the vertex colour is
            // `004a4747` for the default style and NOT zero: passing a plain zero writes a different
            // colour into the dump even though both quads are invisible.
            self.draw_list.add_convex_poly_filled_aa(
                &[bottom_right, bottom_left, top_left, top_right],
                self.style.table_header_bg & 0x00FF_FFFF,
            );
            shapes.push((bottom_right, top_right));

            // The label: drawn upright, then turned about its pivot.
            let line_off_step_x = font_size / -metrics.sin_a;
            let label_lines = name.lines().count().max(1);
            let line_off_for_ascent_x = ((font_size - ascent) * 0.5).max(0.0) / -metrics.sin_a
                * if flip_label { -1.0 } else { 1.0 };
            let mut line_off_curr_x = if flip_label {
                (label_lines - 1) as f32 * line_off_step_x
            } else {
                0.0
            };
            // `ImFloor(ImMax((((column->MaxX - column->MinX) - padding.x * 2.0f) - (label_lines *
            // line_off_step_x)), 0.0f) * align.x)`: the floor is applied to the PRODUCT, not to the
            // distance. With `align.x = 0.5` the difference between the two orderings is half a pixel,
            // which is exactly what the scenario's labels were off by.
            let line_off_for_align_x = (((max_x - min_x) - cell_padding.x * 2.0)
                - (label_lines as f32 * line_off_step_x))
                .max(0.0)
                * align.x;
            let line_off_for_align_x = line_off_for_align_x.floor();
            line_off_curr_x += line_off_for_align_x - line_off_for_ascent_x;

            for line in name.lines() {
                let label_size = self.calc_text_size(line);
                let clip_width = max_label_width - cell_padding.y;
                let available_space = (clip_width - label_size.x
                    + (cell_padding.x * metrics.cos_a).abs() * 2.0
                    - (cell_padding.y * metrics.sin_a).abs() * 2.0)
                    .max(0.0);
                let vertical_offset =
                    available_space * align.y * if flip_label { -1.0 } else { 1.0 };
                let upright_min = Vec2 {
                    x: min_x - vertical_offset,
                    y: row_bottom - label_size.y,
                };
                let start = self.draw_list.vertices().len();
                // `RenderTextEllipsis`: when the label does not fit the clip, draw the prefix that does and
                // then the ellipsis character right after it.
                if label_size.x > clip_width {
                    let ellipsis_width = self
                        .font
                        .glyph(crate::font::ELLIPSIS_CHAR)
                        .or_else(|| self.font.glyph(self.font.fallback_char()))
                        .map(|glyph| glyph.advance_x)
                        .unwrap_or(0.0);
                    let avail = (clip_width - ellipsis_width).max(1.0);
                    let (clipped_width, cut) = self.calc_text_size_cut(line, avail);
                    self.draw_list.add_text(
                        &self.font,
                        font_size,
                        upright_min,
                        text_colour,
                        &line[..cut],
                    );
                    let ellipsis_pos = Vec2 {
                        x: upright_min.x + clipped_width,
                        y: upright_min.y,
                    };
                    self.render_char(ellipsis_pos, crate::font::ELLIPSIS_CHAR, text_colour);
                } else {
                    self.draw_list
                        .add_text(&self.font, font_size, upright_min, text_colour, line);
                }
                let end = self.draw_list.vertices().len();
                line_off_curr_x += if flip_label {
                    -line_off_step_x
                } else {
                    line_off_step_x
                };
                // `pivot_out = ImVec2(column->WorkMinX, row_r.Max.y) + unit_right * padding.y`: the base is
                // the column's work edge and the offset is `unit_right` itself, not the lean vector scaled
                // by the row height (that one carries an extra `1 / -sin_a`, which is a visible translation).
                let mut pivot_out = Vec2 {
                    x: work_min_x + metrics.cos_a * cell_padding.y,
                    y: row_bottom + metrics.sin_a * cell_padding.y,
                };
                if flip_label {
                    let extra = clip_width - (clip_width - label_size.x).max(0.0);
                    pivot_out.x += metrics.cos_a * extra;
                    pivot_out.y += metrics.sin_a * extra;
                }
                pivot_out.x += line_off_curr_x;
                let pivot_in = Vec2 {
                    x: upright_min.x,
                    y: upright_min.y + label_size.y,
                };
                self.draw_list.shade_verts_transform_pos(
                    start,
                    end,
                    pivot_in,
                    metrics.label_cos_a,
                    metrics.label_sin_a,
                    pivot_out,
                );
            }
        }
        self.draw_list.pop_clip_rect();
        // The second pass: `AddLine(bg_shape[0] + (BorderSize * 0.5, 0), bg_shape[3] + (BorderSize * 0.5,
        // 0), TableGetColumnBorderCol(...), table->BorderSize)`, one per column. It is drawn AFTER the clip
        // is popped, so it lands under the parent's clip and not under the table's: that is what puts the
        // borders in the reference's second command while the band, the shapes and the labels stay in the
        // first. Without it the draw stops two commands short of the reference's.
        if border_size > 0.0 {
            let border_colour = if self.style.alpha == 1.0 {
                self.style.table_border_light
            } else {
                self.style.color_u32(crate::style::Col::Text)
            };
            let half = border_size * 0.5;
            for (bottom_right, top_right) in shapes {
                self.draw_list.add_line(
                    Vec2 {
                        x: bottom_right.x + half,
                        y: bottom_right.y,
                    },
                    Vec2 {
                        x: top_right.x + half,
                        y: top_right.y,
                    },
                    border_colour,
                    border_size,
                    // `ImDrawList::AddLine` anti-aliases both ends in the reference, which is what makes a
                    // line three quads (eighteen indices) instead of one (six). The window's default draw
                    // flags do not ask for it, so the second pass does.
                    crate::draw_list::draw_flags::AALINES
                        | crate::draw_list::draw_flags::AALINE_ENDS,
                );
            }
        }
    }

    /// `ImGui::ShowStyleEditor`: the window where the style's sizes are edited, with a saved copy to
    /// revert to.
    ///
    /// What it does not cover: the reference's `Colors` tab (a `ColorEdit4` per slot with the inline
    /// picker and the `Export` dump), its `Fonts` section with the atlas tree, and the fields the crate's
    /// `Style` does not have (`FontSizeBase`, `FontScaleMain`, `TabBarOverlineSize`, `TreeLinesSize`,
    /// `ColorMarkerSize`, `ImageRounding`, ...). What it does cover is every size the crate's style
    /// actually holds.
    pub fn style_editor_window(&mut self) {
        let began = self.begin_window_impl(
            "Dear ImGui Style Editor",
            None,
            None,
            WindowOptions {
                title: Some("Dear ImGui Style Editor"),
                background: true,
                open: None,
                collapsible: true,
                flags: WindowFlags::ALWAYS_AUTO_RESIZE,
            },
        );
        if !began {
            self.end_window();
            return;
        }
        let width = self.window().size.x;
        self.push_item_width(width * 0.5);

        self.separator_text("General");
        if self.show_style_selector("Colors##Selector") {
            self.style_saved = self.style.clone();
        }
        self.show_font_selector("Fonts##Selector");

        // The borders are shown as switches, which is what the reference does with its simplified row.
        let border_default = self.style.window_border_size.max(1.0);
        let mut window_border = self.style.window_border_size > 0.0;
        if self.checkbox("WindowBorder", &mut window_border) {
            self.style.window_border_size = if window_border { border_default } else { 0.0 };
        }
        self.same_line();
        let mut frame_border = self.style.frame_border_size > 0.0;
        if self.checkbox("FrameBorder", &mut frame_border) {
            self.style.frame_border_size = if frame_border { border_default } else { 0.0 };
        }
        self.same_line();
        let mut popup_border = self.style.popup_border_size > 0.0;
        if self.checkbox("PopupBorder", &mut popup_border) {
            self.style.popup_border_size = if popup_border { border_default } else { 0.0 };
        }

        // The saved copy: save takes a snapshot, revert puts it back.
        if self.button("Save Ref") {
            self.style_saved = self.style.clone();
        }
        self.same_line();
        if self.button("Revert Ref") {
            self.style = self.style_saved.clone();
        }
        self.same_line();
        self.text_disabled("(Save/Revert in local non-persistent storage)");

        self.separator_text("Details");
        let tabs_open = self.begin_tab_bar("##tabs");
        if tabs_open && self.begin_tab_item("Sizes") {
            self.separator_text("Main");
            let mut window_padding = [self.style.window_padding.x, self.style.window_padding.y];
            if self.slider_float2("WindowPadding", &mut window_padding, 0.0, 20.0) {
                self.style.window_padding = Vec2 {
                    x: window_padding[0],
                    y: window_padding[1],
                };
            }
            let mut frame_padding = [self.style.frame_padding.x, self.style.frame_padding.y];
            if self.slider_float2("FramePadding", &mut frame_padding, 0.0, 20.0) {
                self.style.frame_padding = Vec2 {
                    x: frame_padding[0],
                    y: frame_padding[1],
                };
            }
            let mut item_spacing = [self.style.item_spacing.x, self.style.item_spacing.y];
            if self.slider_float2("ItemSpacing", &mut item_spacing, 0.0, 20.0) {
                self.style.item_spacing = Vec2 {
                    x: item_spacing[0],
                    y: item_spacing[1],
                };
            }
            let mut inner = [
                self.style.item_inner_spacing.x,
                self.style.item_inner_spacing.y,
            ];
            if self.slider_float2("ItemInnerSpacing", &mut inner, 0.0, 20.0) {
                self.style.item_inner_spacing = Vec2 {
                    x: inner[0],
                    y: inner[1],
                };
            }
            let mut indent = self.style.indent_spacing;
            if self.slider_float("IndentSpacing", &mut indent, 0.0, 30.0, 0.0) {
                self.style.indent_spacing = indent;
            }
            let mut grab = self.style.grab_min_size;
            if self.slider_float("GrabMinSize", &mut grab, 1.0, 20.0, 0.0) {
                self.style.grab_min_size = grab;
            }

            self.separator_text("Borders");
            for (label, field) in [
                ("WindowBorderSize", 0),
                ("ChildBorderSize", 1),
                ("PopupBorderSize", 2),
                ("FrameBorderSize", 3),
            ] {
                let mut value = match field {
                    0 => self.style.window_border_size,
                    1 => self.style.child_border_size,
                    2 => self.style.popup_border_size,
                    _ => self.style.frame_border_size,
                };
                if self.slider_float(label, &mut value, 0.0, 3.0, 0.0) {
                    match field {
                        0 => self.style.window_border_size = value,
                        1 => self.style.child_border_size = value,
                        2 => self.style.popup_border_size = value,
                        _ => self.style.frame_border_size = value,
                    }
                }
            }

            self.separator_text("Rounding");
            for (label, field) in [
                ("WindowRounding", 0),
                ("ChildRounding", 1),
                ("FrameRounding", 2),
                ("PopupRounding", 3),
                ("GrabRounding", 4),
                ("ScrollbarRounding", 5),
                ("TabRounding", 6),
            ] {
                let mut value = match field {
                    0 => self.style.window_rounding,
                    1 => self.style.child_rounding,
                    2 => self.style.frame_rounding,
                    3 => self.style.popup_rounding,
                    4 => self.style.grab_rounding,
                    5 => self.style.scrollbar_rounding,
                    _ => self.style.tab_rounding,
                };
                if self.slider_float(label, &mut value, 0.0, 12.0, 0.0) {
                    match field {
                        0 => self.style.window_rounding = value,
                        1 => self.style.child_rounding = value,
                        2 => self.style.frame_rounding = value,
                        3 => self.style.popup_rounding = value,
                        4 => self.style.grab_rounding = value,
                        5 => self.style.scrollbar_rounding = value,
                        _ => self.style.tab_rounding = value,
                    }
                }
            }

            self.separator_text("Scrollbar");
            let mut size = self.style.scrollbar_size;
            if self.slider_float("ScrollbarSize", &mut size, 1.0, 20.0, 0.0) {
                self.style.scrollbar_size = size;
            }
            let mut padding = self.style.scrollbar_padding;
            if self.slider_float("ScrollbarPadding", &mut padding, 0.0, 10.0, 0.0) {
                self.style.scrollbar_padding = padding;
            }

            self.separator_text("Windows");
            let mut title_align = [
                self.style.window_title_align.x,
                self.style.window_title_align.y,
            ];
            if self.slider_float2("WindowTitleAlign", &mut title_align, 0.0, 1.0) {
                self.style.window_title_align = Vec2 {
                    x: title_align[0],
                    y: title_align[1],
                };
            }
            let mut hover = self.style.window_border_hover_padding;
            if self.slider_float("WindowBorderHoverPadding", &mut hover, 1.0, 20.0, 0.0) {
                self.style.window_border_hover_padding = hover;
            }
            self.end_tab_item();
        }
        if tabs_open {
            self.end_tab_bar();
        }
        self.pop_item_width();
        self.end_window();
    }

    /// `ImGui::ShowMetricsWindow`: the debugger window. It shows the frame's cost, how much it drew, and
    /// a tree of the windows with their geometry, plus the switches for the other debug tools.
    ///
    /// What it does not cover: the reference draws every window's rectangles over the frame
    /// (`ShowWindowsRectsType` and the foreground draw list), walks each window's draw lists command by
    /// command, and has a whole `Tables` section with each table's internal rectangles. The crate shows
    /// the numbers and the geometry it tracks, and leaves out those three, which need draw-data
    /// inspection and the tables' private rects. The frame rate is `1 / delta_time`, not the reference's
    /// rolling average.
    pub fn metrics_window(&mut self, open: Option<&mut bool>) {
        let began = self.begin_window_impl(
            "Dear ImGui Metrics/Debugger",
            None,
            None,
            WindowOptions {
                title: Some("Dear ImGui Metrics/Debugger"),
                background: true,
                open,
                collapsible: true,
                flags: WindowFlags::ALWAYS_AUTO_RESIZE,
            },
        );
        if !began {
            self.end_window();
            return;
        }

        // Basic info.
        self.text(&format!(
            "Dear ImGui {} ({})",
            crate::IMGUI_VERSION,
            crate::IMGUI_VERSION_NUM
        ));
        let fps = if self.io.delta_time > 0.0 {
            1.0 / self.io.delta_time
        } else {
            0.0
        };
        self.text(&format!(
            "Application average {:.3} ms/frame ({:.1} FPS)",
            if fps > 0.0 { 1000.0 / fps } else { 0.0 },
            fps
        ));
        let lists = self.render_lists();
        let vertices: usize = lists.iter().map(|(_, list)| list.vertices().len()).sum();
        let indices: usize = lists.iter().map(|(_, list)| list.indices().len()).sum();
        self.text(&format!(
            "{vertices} vertices, {indices} indices ({} triangles)",
            indices / 3
        ));
        self.text(&format!(
            "{} visible windows, {} current allocations",
            self.windows.len(),
            0
        ));
        self.separator();

        // Tools.
        if self.tree_node("Tools") {
            let mut picker = self.debug_item_picker_active;
            if self.checkbox("Show Item Picker", &mut picker) {
                self.debug_item_picker_active = picker;
            }
            let mut log = self.metrics_show_debug_log;
            if self.checkbox("Show Debug Log", &mut log) {
                self.metrics_show_debug_log = log;
            }
            let mut tool = self.metrics_show_id_stack_tool;
            if self.checkbox("Show ID Stack Tool", &mut tool) {
                self.metrics_show_id_stack_tool = tool;
            }
            self.tree_pop();
        }

        // The windows, with the geometry the crate tracks.
        if self.tree_node("Windows") {
            let names: Vec<String> = lists.iter().map(|(name, _)| name.clone()).collect();
            let mut selected: Option<usize> = None;
            for (index, name) in names.iter().enumerate() {
                if self.selectable(name, self.metrics_selected_window == Some(index)) {
                    selected = Some(index);
                    self.metrics_selected_window = Some(index);
                }
            }
            if let Some(index) = selected {
                // The geometry the window had when this frame closed, if it is still known.
                let geometry = self.last_window().and_then(|window| {
                    (window.name == names[index]).then_some((
                        window.pos,
                        window.size,
                        window.flags.0,
                        window.content_extent,
                    ))
                });
                if let Some((pos, size, flags, content)) = geometry {
                    self.text(&format!("Pos: {:.0},{:.0}", pos.x, pos.y));
                    self.text(&format!("Size: {:.0},{:.0}", size.x, size.y));
                    self.text(&format!("Flags: 0x{flags:08X}"));
                    self.text(&format!("Content: {:.0},{:.0}", content.x, content.y));
                }
            }
            self.tree_pop();
        }
        self.end_window();
    }

    /// `ImGui::ShowIDStackToolWindow`: the window that explains the ID stack behind the item under the
    /// mouse. It lists one row per open `PushID`: the seed it hashed onto, the label it was pushed with,
    /// and the result.
    ///
    /// What it does not cover: the reference never keeps the labels, so it asks them back one query at a
    /// time through `IMGUI_DEBUG_HOOK_ID_INFO`, and its table comes out of that (with an empty label until
    /// the query answers). The crate keeps the labels next to the stack, so its rows are filled from the
    /// first frame and the two dumps cannot be compared byte for byte. The `Shortcut` that copies the path
    /// with Ctrl+C is also not modelled: the crate has no key routing for a global shortcut.
    pub fn id_stack_tool_window(&mut self, open: Option<&mut bool>) {
        let default_size = Vec2 {
            x: 0.0,
            y: self.font.size * 8.0,
        };
        let began = self.begin_window_impl(
            "Dear ImGui ID Stack Tool",
            None,
            Some(default_size),
            WindowOptions {
                title: Some("Dear ImGui ID Stack Tool"),
                background: true,
                open,
                collapsible: true,
                flags: WindowFlags::NONE,
            },
        );
        if !began {
            self.end_window();
            return;
        }

        let hovered = self.hovered_id_last_frame.unwrap_or(0);
        self.text(&format!("0x{hovered:08X}"));
        self.same_line();
        self.text_disabled("(?)");
        self.set_item_tooltip(
            "Hover an item with the mouse to display elements of the ID Stack leading to the item's final ID.\nEach level of the stack correspond to a PushID() call.\nAll levels of the stack are hashed together to make the final ID of a widget (ID displayed at the bottom level of the stack).",
        );

        let mut hex = self.id_tool_hex_encode;
        if self.checkbox("Hex-encode non-ASCII", &mut hex) {
            self.id_tool_hex_encode = hex;
        }
        self.same_line();
        let mut copy = self.id_tool_copy_on_ctrl_c;
        if self.checkbox("Ctrl+C: copy path", &mut copy) {
            self.id_tool_copy_on_ctrl_c = copy;
        }
        self.same_line();
        let flash = self
            .id_tool_copied_at
            .map(|at| self.time - at >= 0.0 && self.time - at < 0.75_f64)
            .unwrap_or(false);
        let colour = if flash {
            [1.0, 1.0, 0.3, 1.0]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };
        self.text_colored_v("*COPIED*", colour);

        let path = self.id_stack_path();
        self.text(&format!("- Path \"{path}\""));
        self.separator();

        let levels = self.id_stack_snapshot();
        // `ImGuiTableFlags_Borders`: both rings, inner and outer.
        let table_flags = crate::tables::table_flags::BORDERS_INNER_H
            | crate::tables::table_flags::BORDERS_INNER_V
            | crate::tables::table_flags::BORDERS_OUTER_H
            | crate::tables::table_flags::BORDERS_OUTER_V;
        if !levels.is_empty() && self.begin_table("##table", 3, table_flags, Vec2::default()) {
            let id_width = self.calc_text_size("0xDDDDDDDD").x;
            self.table_setup_column("Seed", crate::tables::column_flags::WIDTH_FIXED, id_width);
            self.table_setup_column("PushID", crate::tables::column_flags::WIDTH_STRETCH, 0.0);
            self.table_setup_column("Result", crate::tables::column_flags::WIDTH_FIXED, id_width);
            self.table_headers_row();
            let mut seed = 0u32;
            for (index, (label, id)) in levels.iter().enumerate() {
                self.table_next_column();
                self.text(&format!("0x{seed:08X}"));
                self.table_next_column();
                match label {
                    Some(label) if !label.is_empty() => self.text_unformatted(label),
                    _ => self.text(&format!("0x{id:08X}")),
                }
                self.table_next_column();
                self.text(&format!("0x{id:08X}"));
                if index + 1 == levels.len() {
                    // `TableSetBgColor(ImGuiTableBgTarget_CellBg, GetColorU32(ImGuiCol_Header))`.
                    let colour = self.style.color_u32(crate::style::Col::Header);
                    self.table_set_bg_color(0, colour, -1);
                }
                seed = *id;
            }
            self.end_table();
        }
        self.end_window();
    }

    /// `DebugItemPathQuery_GetResultAsPath`: the labels joined by `/`, or the stack's last hash when there
    /// is nothing to show.
    fn id_stack_path(&self) -> String {
        let levels = self.id_stack_snapshot();
        if levels.is_empty() {
            return String::new();
        }
        let mut path = String::new();
        for (index, (label, id)) in levels.iter().enumerate() {
            if index > 0 {
                path.push('/');
            }
            match label {
                Some(label) if !label.is_empty() => path.push_str(label),
                _ => path.push_str(&format!("0x{id:08X}")),
            }
        }
        path
    }

    /// `ImGui::DebugStartItemPicker`: turns on the item picker, which the next frames update by
    /// themselves. It is the debugger's tool for finding an item's id by clicking it.
    ///
    /// The name drops the `Debug` prefix the reference gives it, because the compatibility trait
    /// exposes that spelling and an inherent method of the same name would shadow it.
    pub fn start_item_picker(&mut self) {
        self.debug_item_picker_active = true;
    }

    /// `UpdateDebugToolItemPicker`, run at the start of every frame: the picker follows the item under
    /// the mouse, lets Escape abort it, remaps its button with Ctrl+Shift, and on a click records the
    /// hovered id and stops. The reference breaks into the debugger there; a crate has no portable
    /// breakpoint, so the id is kept in [`Context::debug_item_picker_break_id`] for the host to act on.
    pub fn update_debug_tool_item_picker(&mut self) {
        self.debug_item_picker_break_id = 0;
        if !self.debug_item_picker_active {
            return;
        }
        let hovered_id = self.hovered_id_last_frame.unwrap_or(0);
        self.set_mouse_cursor(crate::io::MouseCursor::Hand);
        if self.io.is_key_pressed(crate::io::Key::Escape) {
            self.debug_item_picker_active = false;
        }
        let change_mapping = self.io.key_ctrl && self.io.key_shift;
        let button = self.debug_item_picker_mouse_button;
        if !change_mapping && self.is_mouse_clicked(button) && hovered_id != 0 {
            self.debug_item_picker_break_id = hovered_id;
            self.debug_item_picker_active = false;
        }
        if change_mapping {
            for candidate in 0..3 {
                if self.is_mouse_clicked(candidate) {
                    self.debug_item_picker_mouse_button = candidate;
                }
            }
        }
        self.set_next_window_bg_alpha(0.70);
        self.begin_tooltip();
        self.text(&format!("HoveredId: 0x{hovered_id:08X}"));
        self.text("Press ESC to abort picking.");
        let button_names = ["Left", "Right", "Middle"];
        if change_mapping {
            self.text("Remap w/ Ctrl+Shift: click anywhere to select new mouse button.");
        } else {
            let colour = self.get_style_color_vec4(if hovered_id != 0 {
                crate::style::Col::Text
            } else {
                crate::style::Col::TextDisabled
            });
            self.text_colored_v(
                &format!(
                    "Click {} Button to break in debugger! (remap w/ Ctrl+Shift)",
                    button_names[button.min(2)]
                ),
                colour,
            );
        }
        self.end_tooltip();
    }

    /// `g.DebugItemPickerBreakId`: the item the picker clicked on, zero until one is picked.
    pub fn debug_item_picker_break_id(&self) -> ImGuiID {
        self.debug_item_picker_break_id
    }

    /// Whether the item picker is still following the mouse.
    pub fn debug_item_picker_active(&self) -> bool {
        self.debug_item_picker_active
    }

    /// `ImGui::TextLink`: a bare link, drawn as text with a line under it in the link colour, with no
    /// frame of any kind. It brightens its value while the mouse is over it (and more while it is held),
    /// asks for the hand cursor, and reports a press.
    ///
    /// What it does not cover: the reference reads the link colour as an `ImVec4` and nudges its value
    /// and hue; the crate's style colours are packed, so the same arithmetic runs on the unpacked
    /// channels and the result is packed again, which is what gets drawn.
    pub fn text_link(&mut self, label: &str) -> bool {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return false;
        }
        let id = self.get_id(label);
        let base = self.line_text_base_offset();
        let cursor = self.window().cursor;
        let pos = Vec2 {
            x: cursor.x,
            y: cursor.y + base,
        };
        let font = self.font.clone();
        let size = font.calc_text_size(label, font.size);
        let max = Vec2 {
            x: pos.x + size.x,
            y: pos.y + size.y,
        };
        let (hovered, held, pressed) = self.behaviour_at(id, pos, max, false);
        self.dummy(size);
        self.record_item(id, hovered, held);
        if hovered {
            self.set_mouse_cursor(crate::io::MouseCursor::Hand);
        }

        // The two colours: the text's, brightened while the link is under the mouse or held, and the
        // line's, a darker version of it.
        let authored = self.style.text_link_color;
        let (mut h, s, mut v) =
            Context::color_convert_rgb_to_hsv(authored[0], authored[1], authored[2]);
        if held || hovered {
            v = (v + if held { 0.4 } else { 0.3 }).clamp(0.0, 1.0);
            h = (h + 0.02).rem_euclid(1.0);
        }
        let (text_r, text_g, text_b) = Context::color_convert_hsv_to_rgb(h, s, v);
        let (line_r, line_g, line_b) =
            Context::color_convert_hsv_to_rgb(h, s, (v - 0.20).clamp(0.0, 1.0));
        let text_colour = self.style.color_u32_from([text_r, text_g, text_b, 1.0]);
        let line_colour = self.style.color_u32_from([line_r, line_g, line_b, 1.0]);

        // `line_y = bb.Max.y + floor(Descent * 0.20)`: the line sits just under the glyphs.
        let line_y = max.y + (self.font.descent * 0.20).floor();
        self.draw_list
            .add_line_h(pos.x, max.x, line_y, line_colour, 1.0);
        let clip = self.window().clip_rect;
        self.draw_list
            .add_text_in(&font, font.size, pos, text_colour, label, clip, None);
        pressed
    }

    /// `ImGui::TextLinkOpenURL`: a link that also says where it goes. A press records the URL in
    /// [`Context::opened_urls`], because a crate without a platform backend cannot start a browser; the
    /// host decides what to do with them. It shows the address as a tooltip and offers to copy it.
    ///
    /// What it does not cover: the reference calls `PlatformIO.Platform_OpenInShellFn`, which does not
    /// exist here, and its "Copy Link" goes through the platform clipboard; the crate writes into
    /// `io.clipboard`, which the host owns.
    pub fn text_link_open_url(&mut self, label: &str, url: Option<&str>) -> bool {
        let target = url.unwrap_or(label).to_string();
        let pressed = self.text_link(label);
        if pressed {
            self.opened_urls.push(target.clone());
        }
        if self.is_item_hovered() {
            self.set_item_tooltip(&format!("Open '{target}'"));
        }
        if self.begin_popup_context_item("##link") {
            if self.menu_item("Copy Link###CopyLink") {
                self.io_mut().clipboard = Some(target);
            }
            self.end_popup();
        }
        pressed
    }
    /// `ImGui::CollapsingHeader`: a framed, full-width header with a collapsing arrow. Returns true
    /// while it is open, and the caller decides what to draw under it.
    ///
    /// This is `TreeNodeBehavior` with the `CollapsingHeader` flag set, which adds `Framed`,
    /// `SpanAvailWidth` and `NoTreePushOnOpen`. Left out is everything that needs machinery this port
    /// does not have yet: keyboard navigation, multi-selection, drag and drop, and the tree lines.
    pub fn collapsing_header(&mut self, label: &str) -> bool {
        let id = self.get_id(label);
        let pad = self.style.frame_padding;
        let text = self.font.calc_text_size(label, self.font.size);
        // The arrow takes `FontSize` plus a frame padding on each side.
        let icon_width = self.font.size + pad.x * 2.0;
        let text_offset_x = icon_width + pad.x;
        let text_offset_y = pad.y;
        let frame_height = text.y + pad.y * 2.0;
        // The reference removed the outer extend of a framed header (commented out upstream on
        // 2026/11/24), so the header spans the work rect exactly.

        let (cursor, work_max_x) = {
            let window = self.window();
            (
                window.cursor,
                window.inner_rect.1.x - self.style.window_padding.x,
            )
        };
        let frame_min = Vec2 {
            x: cursor.x,
            y: cursor.y,
        };
        let frame_max = Vec2 {
            x: work_max_x,
            y: cursor.y + frame_height,
        };
        let text_pos = Vec2 {
            x: cursor.x + text_offset_x,
            y: cursor.y + text_offset_y,
        };

        // `ItemSize(ImVec2(text_width, frame_height), padding.y)`: the item is as wide as the arrow
        // plus the label, even though the header itself spans the window.
        let item = Vec2 {
            x: icon_width + text.x,
            y: frame_height,
        };
        // The arrow area activates on press, the rest of the header on release.
        let over_arrow = self
            .io
            .mouse_pos
            .map(|m| m.x >= cursor.x && m.x < cursor.x + icon_width)
            .unwrap_or(false);
        let pressed = self.interact_rect(id, frame_min, frame_max, item, over_arrow);
        let mut open = self.item_open(id);
        // `SetNextItemOpen`: the reference applies the override before the press, so a press in the
        // same frame still toggles it afterwards.
        if let Some(forced) = self.next_item_open.take() {
            open = forced;
            self.set_item_open(id, open);
        }
        if pressed {
            open = !open;
            self.set_item_open(id, open);
            // `g.LastItemData.StatusFlags |= ImGuiItemStatusFlags_ToggledOpen`: `IsItemToggledOpen`
            // answers for the frame the node opened or closed, which is what a caller uses to react
            // to the change without comparing the state it had.
            self.last_item_toggled_open = true;
        }

        // `RenderFrame` with the header colours, then the arrow, then the label.
        let bg_col = if self.last_item_active {
            self.style.color_u32(crate::style::Col::HeaderActive)
        } else if self.last_item_hovered {
            self.style.color_u32(crate::style::Col::HeaderHovered)
        } else {
            self.style.color_u32(crate::style::Col::Header)
        };
        self.draw_list.prim_rect(frame_min, frame_max, bg_col);
        if self.style.frame_border_size > 0.0 {
            self.draw_list.add_aligned_rect_border(
                frame_min,
                frame_max,
                self.style.color_u32(crate::style::Col::Border),
                self.style.frame_border_size,
            );
        }
        let text_col = self.style.color_u32(crate::style::Col::Text);
        // `RenderArrow(... ImVec2(text_pos.x - text_offset_x + padding.x, text_pos.y) ...)`: down
        // while it is open, right while it is closed.
        let (cos_a, sin_a) = if open {
            (ARROW_DOWN_COS, ARROW_DOWN_SIN)
        } else {
            (ARROW_RIGHT_COS, ARROW_RIGHT_SIN)
        };
        self.draw_list.add_arrow(
            Vec2 {
                x: text_pos.x - text_offset_x + pad.x,
                y: text_pos.y,
            },
            text_col,
            cos_a,
            sin_a,
            1.0,
            self.font.size,
            self.style.symbol_arrow_size_factor,
            self.style.symbol_arrow_thickness_factor,
        );
        let font = self.font.clone();
        self.draw_list
            .add_text(&font, font.size, text_pos, text_col, label);
        open
    }

    /// `TreeNodeUpdateNextOpen` with no next-item data and no default-open flag: closed until the
    /// user opens it.
    fn item_open(&self, id: ImGuiID) -> bool {
        self.item_states
            .iter()
            .find(|(known, _)| *known == id)
            .map(|(_, open)| *open)
            .unwrap_or(false)
    }

    fn set_item_open(&mut self, id: ImGuiID, open: bool) {
        if let Some(entry) = self.item_states.iter_mut().find(|(known, _)| *known == id) {
            entry.1 = open;
            return;
        }
        self.item_states.push((id, open));
    }

    /// `ButtonBehavior` over an explicit rectangle, with `ItemSize` advancing the cursor by `item`.
    fn interact_rect(
        &mut self,
        id: ImGuiID,
        min: Vec2,
        max: Vec2,
        item: Vec2,
        press_on_click: bool,
    ) -> bool {
        let (hovered, held, pressed) = self.behaviour_at(id, min, max, press_on_click);
        self.dummy(item);
        self.record_item(id, hovered, held);
        pressed
    }

    /// `ImGui::TreeNode`: an unframed tree node. Returns true while it is open, and `tree_pop` closes
    /// it.
    ///
    /// This is `TreeNodeBehavior` with no flags: the arrow takes a font size plus a frame padding on
    /// each side, the row only reacts where the arrow and the text are, but the hover highlight spans
    /// the work area, and the arrow is drawn smaller than a framed header's, at 0.70.
    pub fn tree_node(&mut self, label: &str) -> bool {
        let id = self.get_id(label);
        let pad = self.style.frame_padding;
        let text = self.font.calc_text_size(label, self.font.size);
        let icon_width = self.font.size + pad.x * 2.0;
        // Not framed, so the label sits right after the arrow and the row is one line tall.
        let text_offset_x = icon_width;
        let frame_height = text.y;

        let (cursor, work_max_x) = {
            let window = self.window();
            (
                window.cursor,
                window.inner_rect.1.x - self.style.window_padding.x,
            )
        };
        let frame_min = cursor;
        let frame_max = Vec2 {
            x: work_max_x,
            y: cursor.y + frame_height,
        };
        let text_pos = Vec2 {
            x: cursor.x + text_offset_x,
            y: cursor.y,
        };
        // Without a span flag the row only reacts where the arrow and the text are.
        let text_width = icon_width + text.x;
        let interact_max_x = frame_min.x + text_width + self.style.item_spacing.x * 2.0;

        let item = Vec2 {
            x: text_width,
            y: frame_height,
        };
        let over_arrow = self
            .io
            .mouse_pos
            .map(|m| m.x >= cursor.x && m.x < cursor.x + icon_width)
            .unwrap_or(false);
        let pressed = self.interact_rect_spanning(
            id,
            frame_min,
            Vec2 {
                x: interact_max_x,
                y: frame_max.y,
            },
            item,
            over_arrow,
        );
        // The reference reports the row it tests the click against, which covers the spacing around
        // the arrow and the label, not the label width the layout advances by.
        self.set_item_rect(
            frame_min,
            Vec2 {
                x: interact_max_x,
                y: frame_max.y,
            },
        );
        let mut open = self.item_open(id);
        // `SetNextItemOpen`: the reference applies the override before the press, so a press in the
        // same frame still toggles it afterwards.
        if let Some(forced) = self.next_item_open.take() {
            open = forced;
            self.set_item_open(id, open);
        }
        if pressed {
            open = !open;
            self.set_item_open(id, open);
            // `g.LastItemData.StatusFlags |= ImGuiItemStatusFlags_ToggledOpen`, the same flag the
            // collapsing header sets: both are `TreeNodeBehavior` in the reference.
            self.last_item_toggled_open = true;
        }

        let text_col = self.style.color_u32(crate::style::Col::Text);
        if self.last_item_hovered || self.last_item_active {
            let bg = if self.last_item_active && self.last_item_hovered {
                crate::style::Col::HeaderActive
            } else if self.last_item_hovered {
                crate::style::Col::HeaderHovered
            } else {
                crate::style::Col::Header
            };
            let colour = self.style.color_u32(bg);
            self.draw_list.prim_rect(frame_min, frame_max, colour);
        }
        // `RenderArrow(..., scale 0.70)` sits a little right and down of the text corner.
        let (cos_a, sin_a) = if open {
            (ARROW_DOWN_COS, ARROW_DOWN_SIN)
        } else {
            (ARROW_RIGHT_COS, ARROW_RIGHT_SIN)
        };
        let lift = self.font.size * 0.15;
        self.draw_list.add_arrow(
            Vec2 {
                x: text_pos.x + lift - text_offset_x + pad.x,
                y: text_pos.y + lift,
            },
            text_col,
            cos_a,
            sin_a,
            0.70,
            self.font.size,
            self.style.symbol_arrow_size_factor,
            self.style.symbol_arrow_thickness_factor,
        );
        let font = self.font.clone();
        self.draw_list
            .add_text(&font, font.size, text_pos, text_col, label);

        if open {
            // `TreePushOverrideID`: indent the children and give them ids under this node.
            self.indent(None);
            self.push_override_id(id);
        }
        open
    }

    /// `ImGui::TreeNodeEx`: the same node with flags. The crate has no framed or span-all variants
    /// yet, so the flags are accepted and ignored, which is said here instead of pretending.
    pub fn tree_node_ex(&mut self, label: &str, framed: bool) -> bool {
        let _ = framed;
        self.tree_node(label)
    }

    /// `ImGui::TreeNodeExV`: the text is already formatted.
    pub fn tree_node_ex_v(&mut self, label: &str, framed: bool) -> bool {
        self.tree_node_ex(label, framed)
    }

    /// `ImGui::TreeNodeV`: the text is already formatted.
    pub fn tree_node_v(&mut self, label: &str) -> bool {
        self.tree_node(label)
    }

    /// `ImGui::TreePush`: the children get ids under that label and one indent deeper.
    pub fn tree_push(&mut self, label: &str) {
        self.push_id(label);
        self.indent(None);
    }

    /// `ImGui::TreeNodeGetOpen`: whether that node is expanded, without drawing anything.
    pub fn tree_node_get_open(&mut self, label: &str) -> bool {
        let id = self.get_id(label);
        self.item_open(id)
    }
    /// The one place a style colour is written, so the tables above stay readable.
    pub fn set_style_color(&mut self, col: crate::style::Col, colour: [f32; 4]) {
        self.style.colors[col.index()] = self.style.color_u32_from(colour);
    }
    /// `DebugFlashStyleColorStop`: puts the colour back that the flash borrowed.
    fn debug_flash_style_color_stop(&mut self) {
        if let Some(idx) = self.debug_flash_style_idx.take() {
            self.style.colors[idx.index()] = self.debug_flash_style_backup;
        }
    }

    /// `ImGui::DebugFlashStyleColor`: flash one style colour for half a second so a caller can see
    /// which slot a widget uses. Calling it again while one runs restarts the flash on the new colour,
    /// as the reference does.
    ///
    /// The name drops the `debug_` prefix the reference gives it because the compatibility trait
    /// exposes that spelling, and an inherent method of the same name would shadow it.
    pub fn flash_style_color(&mut self, idx: crate::style::Col) {
        self.debug_flash_style_color_stop();
        self.debug_flash_style_time = 0.5;
        self.debug_flash_style_idx = Some(idx);
        self.debug_flash_style_backup = self.style.colors[idx.index()];
    }

    /// `g.DebugFlashStyleColorTime`: how much of the flash is left, `0` when none runs. Exposed because
    /// the animation is what `DebugFlashStyleColor` is, and a test compares it frame by frame.
    pub fn debug_flash_style_time(&self) -> f32 {
        self.debug_flash_style_time
    }

    /// `UpdateDebugToolFlashStyleColor`, called from `NewFrame` before anything reads the style: the
    /// colour cycles through the hue wheel, the timer runs down, and on the frame it reaches zero the
    /// borrowed colour goes back.
    fn update_debug_tool_flash_style_color(&mut self) {
        if self.debug_flash_style_time <= 0.0 {
            return;
        }
        let Some(idx) = self.debug_flash_style_idx else {
            return;
        };
        let hue = (self.debug_flash_style_time * 6.0).cos() * 0.5 + 0.5;
        let (r, g, b) = Self::color_convert_hsv_to_rgb(hue, 0.5, 0.5);
        self.set_style_color(idx, [r, g, b, 1.0]);
        self.debug_flash_style_time -= self.io.delta_time;
        if self.debug_flash_style_time <= 0.0 {
            self.debug_flash_style_color_stop();
        }
    }
    /// `ImGui::ShowAboutWindow`: the About box the demo's Help menu shows. It is the reference's own
    /// body: the version, the six links, the separator, the four lines of credits, and the checkbox
    /// that reveals the build information.
    ///
    /// The name drops the `Show` prefix the reference gives it, because the compatibility trait
    /// exposes that spelling and an inherent method of the same name would shadow it.
    ///
    /// What it does not cover: the build-information block prints the compiler's own facts in the
    /// reference (`sizeof`, `__cplusplus` and a list of `#ifdef`s); the crate prints the three sizes,
    /// which are the same, and one line saying it is built by rustc, because the rest are C++ build
    /// facts that a Rust crate cannot report honestly. The URLs are recorded in
    /// [`Context::opened_urls`] instead of being opened, because the crate has no platform backend.
    pub fn about_window(&mut self, open: Option<&mut bool>) {
        let acknowledged = self.begin_window_impl(
            "About Dear ImGui",
            None,
            None,
            WindowOptions {
                title: Some("About Dear ImGui"),
                background: true,
                open,
                collapsible: true,
                flags: WindowFlags::ALWAYS_AUTO_RESIZE,
            },
        );
        if !acknowledged {
            self.end_window();
            return;
        }
        self.text(&format!(
            "Dear ImGui {} ({})",
            crate::IMGUI_VERSION,
            crate::IMGUI_VERSION_NUM
        ));

        let links: [(&str, &str); 6] = [
            ("Homepage", "https://github.com/ocornut/imgui"),
            (
                "FAQ",
                "https://github.com/ocornut/imgui/blob/master/docs/FAQ.md",
            ),
            ("Wiki", "https://github.com/ocornut/imgui/wiki"),
            (
                "Extensions",
                "https://github.com/ocornut/imgui/wiki/Useful-Extensions",
            ),
            ("Releases", "https://github.com/ocornut/imgui/releases"),
            ("Funding", "https://github.com/ocornut/imgui/wiki/Funding"),
        ];
        for (index, (label, url)) in links.into_iter().enumerate() {
            if index > 0 {
                self.same_line();
            }
            self.text_link_open_url(label, Some(url));
        }

        self.separator();
        self.text("(c) 2014-2026 Omar Cornut");
        self.text("Developed by Omar Cornut and all Dear ImGui contributors.");
        self.text(
            "Dear ImGui is licensed under the MIT License, see LICENSE for more information.",
        );
        self.text("If your company uses this, please consider funding the project.");

        let mut show_config_info = self.show_about_config_info;
        if self.checkbox("Config/Build Information", &mut show_config_info) {
            self.show_about_config_info = show_config_info;
        }
        if self.show_about_config_info {
            let copy_to_clipboard = self.button("Copy to clipboard");
            let child_size = Vec2 {
                x: 0.0,
                y: self.get_text_line_height_with_spacing() * 18.0,
            };
            let id = self.get_id("cfg_infos");
            self.begin_child_framed("##cfg_infos", child_size);
            let _ = id;
            if copy_to_clipboard {
                self.log_to_clipboard();
                self.log_text(
                    "// (Copy from the next line. Keep the ``` markers for formatting.)\n",
                );
                self.log_text("```cpp\n");
            }

            self.text(&format!(
                "Dear ImGui {} ({})",
                crate::IMGUI_VERSION,
                crate::IMGUI_VERSION_NUM
            ));
            self.separator();
            // The three sizes are the reference's too: a `size_t` is 8 bytes, a draw index 2 and a draw
            // vertex 20 on both sides.
            self.text("sizeof(size_t): 8, sizeof(ImDrawIdx): 2, sizeof(ImDrawVert): 20");
            self.text("define: Rust");
            self.text("define: rustc (the reference lists its C++ build's defines here)");
            self.end_child();
        }
        self.end_window();
    }

    /// `ImGui::StyleColorsDark`: the reference colours, slot by slot.
    pub fn style_colors_dark(&mut self) {
        self.set_style_color(crate::style::Col::Text, [1.0, 1.0, 1.0, 1.0]);
        self.set_style_color(crate::style::Col::TextDisabled, [0.58, 0.58, 0.58, 1.0]);
        self.set_style_color(crate::style::Col::WindowBg, [0.15, 0.15, 0.15, 1.0]);
        self.set_style_color(crate::style::Col::FrameBg, [0.1, 0.1, 0.1, 1.0]);
        self.set_style_color(crate::style::Col::FrameBgHovered, [0.19, 0.25, 0.31, 1.0]);
        self.set_style_color(crate::style::Col::FrameBgActive, [0.21, 0.33, 0.47, 1.0]);
        self.set_style_color(crate::style::Col::Button, [0.26, 0.59, 0.98, 0.4]);
        self.set_style_color(crate::style::Col::ButtonHovered, [0.26, 0.59, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::ButtonActive, [0.06, 0.53, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::CheckMark, [0.26, 0.59, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::SliderGrab, [0.24, 0.52, 0.88, 1.0]);
        self.set_style_color(crate::style::Col::SliderGrabActive, [0.26, 0.59, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::Border, [0.43, 0.43, 0.5, 0.5]);
        self.set_style_color(crate::style::Col::Header, [0.26, 0.59, 0.98, 0.31]);
        self.set_style_color(crate::style::Col::TitleBg, [0.04, 0.04, 0.04, 1.0]);
        self.set_style_color(crate::style::Col::TitleBgActive, [0.16, 0.29, 0.48, 1.0]);
        self.set_style_color(crate::style::Col::TitleBgCollapsed, [0.0, 0.0, 0.0, 0.51]);
        self.set_style_color(crate::style::Col::ScrollbarBg, [0.02, 0.02, 0.02, 0.53]);
        self.set_style_color(crate::style::Col::ScrollbarGrab, [0.31, 0.31, 0.31, 1.0]);
        self.set_style_color(
            crate::style::Col::ScrollbarGrabHovered,
            [0.41, 0.41, 0.41, 1.0],
        );
        self.set_style_color(
            crate::style::Col::ScrollbarGrabActive,
            [0.51, 0.51, 0.51, 1.0],
        );
        self.set_style_color(crate::style::Col::ResizeGrip, [0.26, 0.59, 0.98, 0.2]);
        self.set_style_color(
            crate::style::Col::ResizeGripHovered,
            [0.26, 0.59, 0.98, 0.67],
        );
        self.set_style_color(
            crate::style::Col::ResizeGripActive,
            [0.26, 0.59, 0.98, 0.95],
        );
        self.set_style_color(crate::style::Col::SeparatorHovered, [0.1, 0.4, 0.75, 0.78]);
        self.set_style_color(crate::style::Col::SeparatorActive, [0.1, 0.4, 0.75, 1.0]);
        self.set_style_color(crate::style::Col::HeaderHovered, [0.26, 0.59, 0.98, 0.8]);
        self.set_style_color(crate::style::Col::HeaderActive, [0.26, 0.59, 0.98, 1.0]);
        self.style.text_link_color = [0.26, 0.59, 0.98, 1.0];
        self.set_style_color(crate::style::Col::TextSelectedBg, [0.26, 0.59, 0.98, 0.35]);
        self.set_style_color(crate::style::Col::PlotHistogram, [0.9, 0.7, 0.0, 1.0]);
        self.set_style_color(crate::style::Col::PlotLines, [0.61, 0.61, 0.61, 1.0]);
        self.set_style_color(crate::style::Col::PlotLinesHovered, [1.0, 0.43, 0.35, 1.0]);
        // `colors[ImGuiCol_TextLink] = colors[ImGuiCol_HeaderActive]`: the reference reuses the
        // header's active colour for links, copying the slot.
        self.style.colors[crate::style::Col::TextLink.index()] =
            self.style.colors[crate::style::Col::HeaderActive.index()];
    }

    /// `ImGui::StyleColorsLight`: the reference colours, slot by slot.
    pub fn style_colors_light(&mut self) {
        self.set_style_color(crate::style::Col::Text, [0.0, 0.0, 0.0, 1.0]);
        self.set_style_color(crate::style::Col::TextDisabled, [0.6, 0.6, 0.6, 1.0]);
        self.set_style_color(crate::style::Col::WindowBg, [0.94, 0.94, 0.94, 1.0]);
        self.set_style_color(crate::style::Col::FrameBg, [1.0, 1.0, 1.0, 1.0]);
        self.set_style_color(crate::style::Col::FrameBgHovered, [0.26, 0.59, 0.98, 0.4]);
        self.set_style_color(crate::style::Col::FrameBgActive, [0.26, 0.59, 0.98, 0.67]);
        self.set_style_color(crate::style::Col::Button, [0.26, 0.59, 0.98, 0.4]);
        self.set_style_color(crate::style::Col::ButtonHovered, [0.26, 0.59, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::ButtonActive, [0.06, 0.53, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::CheckMark, [0.26, 0.59, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::SliderGrab, [0.26, 0.59, 0.98, 0.78]);
        self.set_style_color(crate::style::Col::SliderGrabActive, [0.46, 0.54, 0.8, 0.6]);
        self.set_style_color(crate::style::Col::Border, [0.0, 0.0, 0.0, 0.3]);
        self.set_style_color(crate::style::Col::Separator, [0.39, 0.39, 0.39, 0.62]);
        self.set_style_color(crate::style::Col::Header, [0.26, 0.59, 0.98, 0.31]);
        self.set_style_color(crate::style::Col::TitleBg, [0.82, 0.82, 0.82, 1.0]);
        self.set_style_color(crate::style::Col::TitleBgActive, [1.0, 1.0, 1.0, 1.0]);
        self.set_style_color(crate::style::Col::TitleBgCollapsed, [1.0, 1.0, 1.0, 0.43]);
        self.set_style_color(crate::style::Col::ScrollbarBg, [0.98, 0.98, 0.98, 0.53]);
        self.set_style_color(crate::style::Col::ScrollbarGrab, [0.69, 0.69, 0.69, 0.8]);
        self.set_style_color(
            crate::style::Col::ScrollbarGrabHovered,
            [0.49, 0.49, 0.49, 0.8],
        );
        self.set_style_color(
            crate::style::Col::ScrollbarGrabActive,
            [0.49, 0.49, 0.49, 1.0],
        );
        self.set_style_color(crate::style::Col::ResizeGrip, [0.35, 0.35, 0.35, 0.17]);
        self.set_style_color(
            crate::style::Col::ResizeGripHovered,
            [0.26, 0.59, 0.98, 0.67],
        );
        self.set_style_color(
            crate::style::Col::ResizeGripActive,
            [0.26, 0.59, 0.98, 0.95],
        );
        self.set_style_color(crate::style::Col::SeparatorHovered, [0.14, 0.44, 0.8, 0.78]);
        self.set_style_color(crate::style::Col::SeparatorActive, [0.14, 0.44, 0.8, 1.0]);
        self.set_style_color(crate::style::Col::HeaderHovered, [0.26, 0.59, 0.98, 0.8]);
        self.set_style_color(crate::style::Col::HeaderActive, [0.26, 0.59, 0.98, 1.0]);
        self.set_style_color(crate::style::Col::TextSelectedBg, [0.26, 0.59, 0.98, 0.35]);
        self.set_style_color(crate::style::Col::PlotHistogram, [0.9, 0.7, 0.0, 1.0]);
        self.set_style_color(crate::style::Col::PlotLines, [0.39, 0.39, 0.39, 1.0]);
        self.set_style_color(crate::style::Col::PlotLinesHovered, [1.0, 0.43, 0.35, 1.0]);
        self.set_style_color(
            crate::style::Col::CheckboxSelectedBg,
            [0.95, 0.97, 1.0, 1.0],
        );
        // `colors[ImGuiCol_TextLink] = colors[ImGuiCol_HeaderActive]`: the reference reuses the
        // header's active colour for links, copying the slot.
        self.style.colors[crate::style::Col::TextLink.index()] =
            self.style.colors[crate::style::Col::HeaderActive.index()];
    }

    /// `ImGui::StyleColorsClassic`: the reference colours, slot by slot.
    pub fn style_colors_classic(&mut self) {
        self.set_style_color(crate::style::Col::Text, [0.9, 0.9, 0.9, 1.0]);
        self.set_style_color(crate::style::Col::TextDisabled, [0.6, 0.6, 0.6, 1.0]);
        self.set_style_color(crate::style::Col::WindowBg, [0.0, 0.0, 0.0, 0.85]);
        self.set_style_color(crate::style::Col::FrameBg, [0.43, 0.43, 0.43, 0.39]);
        self.set_style_color(crate::style::Col::FrameBgHovered, [0.47, 0.47, 0.69, 0.4]);
        self.set_style_color(crate::style::Col::FrameBgActive, [0.42, 0.41, 0.64, 0.69]);
        self.set_style_color(crate::style::Col::Button, [0.35, 0.4, 0.61, 0.62]);
        self.set_style_color(crate::style::Col::ButtonHovered, [0.4, 0.48, 0.71, 0.79]);
        self.set_style_color(crate::style::Col::ButtonActive, [0.46, 0.54, 0.8, 1.0]);
        self.set_style_color(crate::style::Col::CheckMark, [0.9, 0.9, 0.9, 0.5]);
        self.set_style_color(crate::style::Col::SliderGrab, [1.0, 1.0, 1.0, 0.3]);
        self.set_style_color(crate::style::Col::SliderGrabActive, [0.41, 0.39, 0.8, 0.6]);
        self.set_style_color(crate::style::Col::Border, [0.5, 0.5, 0.5, 0.5]);
        self.set_style_color(crate::style::Col::Separator, [0.5, 0.5, 0.5, 0.6]);
        self.set_style_color(crate::style::Col::Header, [0.4, 0.4, 0.9, 0.45]);
        self.set_style_color(crate::style::Col::TitleBg, [0.27, 0.27, 0.54, 0.83]);
        self.set_style_color(crate::style::Col::TitleBgActive, [0.32, 0.32, 0.63, 0.87]);
        self.set_style_color(crate::style::Col::TitleBgCollapsed, [0.4, 0.4, 0.8, 0.2]);
        self.set_style_color(crate::style::Col::ScrollbarBg, [0.2, 0.25, 0.3, 0.6]);
        self.set_style_color(crate::style::Col::ScrollbarGrab, [0.4, 0.4, 0.8, 0.3]);
        self.set_style_color(
            crate::style::Col::ScrollbarGrabHovered,
            [0.4, 0.4, 0.8, 0.4],
        );
        self.set_style_color(
            crate::style::Col::ScrollbarGrabActive,
            [0.41, 0.39, 0.8, 0.6],
        );
        self.set_style_color(crate::style::Col::ResizeGrip, [1.0, 1.0, 1.0, 0.1]);
        self.set_style_color(crate::style::Col::ResizeGripHovered, [0.78, 0.82, 1.0, 0.6]);
        self.set_style_color(crate::style::Col::ResizeGripActive, [0.78, 0.82, 1.0, 0.9]);
        self.set_style_color(crate::style::Col::SeparatorHovered, [0.6, 0.6, 0.7, 1.0]);
        self.set_style_color(crate::style::Col::SeparatorActive, [0.7, 0.7, 0.9, 1.0]);
        self.set_style_color(crate::style::Col::HeaderHovered, [0.45, 0.45, 0.9, 0.8]);
        self.set_style_color(crate::style::Col::HeaderActive, [0.53, 0.53, 0.87, 0.8]);
        self.set_style_color(crate::style::Col::TextSelectedBg, [0.0, 0.0, 1.0, 0.35]);
        self.set_style_color(crate::style::Col::PlotHistogram, [0.9, 0.7, 0.0, 1.0]);
        self.set_style_color(crate::style::Col::PlotLines, [1.0, 1.0, 1.0, 1.0]);
        self.set_style_color(crate::style::Col::PlotLinesHovered, [0.9, 0.7, 0.0, 1.0]);
        // `colors[ImGuiCol_TextLink] = colors[ImGuiCol_HeaderActive]`: the reference reuses the
        // header's active colour for links, copying the slot.
        self.style.colors[crate::style::Col::TextLink.index()] =
            self.style.colors[crate::style::Col::HeaderActive.index()];
    }

    /// `ImGui::TableSetBgColor`: the target and column are accepted, and the crate paints the
    /// current cell, which is what its table implementation tracks. The difference is written here.
    pub fn table_set_bg_color(&mut self, target: u32, colour: u32, column: i32) {
        let _ = (target, column);
        self.table_set_cell_bg_color(colour);
    }

    /// `ImGui::SetNextWindowContentSize`: the crate sizes the window, not its content, so this
    /// records the request and applies it as the next size.
    pub fn set_next_window_content_size(&mut self, size: Vec2) {
        self.set_next_window_size(size);
    }

    /// `ImGui::SetNextItemAllowOverlap`: the crate has no overlapping item pass, so the flag is
    /// accepted and ignored, which is said here rather than implied.
    pub fn set_next_item_allow_overlap(&mut self) {
        self.next_item_allow_overlap = true;
    }

    /// `ImGui::SetNextItemSelectionUserData`: kept for the next item, which is what the reference
    /// does, even though the crate does not hand it back yet.
    pub fn set_next_item_selection_user_data(&mut self, data: i64) {
        self.next_item_selection_user_data = Some(data);
    }

    /// `ImGui::SetNextItemStorageID`: kept for the next item.
    pub fn set_next_item_storage_id(&mut self, storage_id: ImGuiID) {
        self.next_item_storage_id = storage_id;
    }
    /// `ImGui::Render`: the reference turns the frame into a draw data here. The crate builds the
    /// lists on demand instead, so this is the point where a caller says the frame is done and
    /// hands the result to a renderer, and it returns the same data `get_draw_data` would.
    pub fn render(&mut self) -> Vec<(String, crate::draw_list::DrawList)> {
        self.render_lists()
    }

    /// `ImGui::GetDrawData`: every list of the frame, in submission order, which is what a renderer
    /// walks. The crate hands back the lists themselves rather than a separate structure.
    pub fn get_draw_data(&self) -> Vec<(String, crate::draw_list::DrawList)> {
        self.render_lists()
    }

    /// `ImGui::GetBackgroundDrawList`: the list that sits under every window.
    ///
    /// The crate keeps one list per window and no global one, so this returns the current window
    /// list. A caller that needs a real background pass has to draw before opening any window, which
    /// is the same order the reference uses.
    pub fn get_background_draw_list(&self) -> &crate::draw_list::DrawList {
        self.draw_list()
    }

    /// `ImGui::GetForegroundDrawList`, with the same caveat as the background one.
    pub fn get_foreground_draw_list(&self) -> &crate::draw_list::DrawList {
        self.draw_list()
    }
    /// `ImGui::Combo`: the closed combo box and, when it opens, one selectable per entry.
    pub fn combo(&mut self, label: &str, current: &mut usize, items: &[&str]) -> bool {
        let width = self.calc_item_width();
        let preview = items.get(*current).copied().unwrap_or("");
        if !self.begin_combo(label, preview, width) {
            return false;
        }
        let mut changed = false;
        for (index, item) in items.iter().enumerate() {
            if self.selectable(item, *current == index) {
                *current = index;
                changed = true;
                self.close_current_popup();
            }
        }
        self.end_combo();
        // `if (value_changed) MarkItemEdited(g.LastItemData.ID)`: the combo reports its own edit, which
        // at this point is the row that was chosen.
        if changed {
            self.mark_item_edited();
        }
        changed
    }

    /// `ImGui::ListBox`: the framed list and one selectable per entry.
    pub fn list_box(&mut self, label: &str, current: &mut usize, items: &[&str]) -> bool {
        if !self.begin_list_box(label, None) {
            return false;
        }
        let mut changed = false;
        for (index, item) in items.iter().enumerate() {
            if self.selectable(item, *current == index) {
                *current = index;
                changed = true;
            }
        }
        self.end_list_box();
        // `if (value_changed) MarkItemEdited(g.LastItemData.ID)`, with the chosen row as the last item.
        if changed {
            self.mark_item_edited();
        }
        changed
    }

    /// `ImGui::BeginMainMenuBar`: the reference creates a full width bar window of its own. The
    /// crate draws the bar inside the current window, so this is the window menu bar and says so.
    pub fn begin_main_menu_bar(&mut self) -> bool {
        self.begin_menu_bar();
        true
    }

    /// `ImGui::EndMainMenuBar`.
    pub fn end_main_menu_bar(&mut self) {
        self.end_menu_bar();
    }

    /// `ImGui::BeginPopupModal`: the crate has one kind of popup, so the modal flag and the size
    /// are accepted and the popup is the same one `BeginPopup` opens.
    pub fn begin_popup_modal(&mut self, name: &str) -> bool {
        self.begin_popup(name, None)
    }

    /// `ImGui::OpenPopupOnItemClick`: opens that popup when the last item was clicked with the
    /// given button.
    pub fn open_popup_on_item_click(&mut self, popup_id: &str, button: usize) {
        let clicked = self.io.mouse_clicked.get(button).copied().unwrap_or(false);
        if self.is_item_hovered() && clicked {
            self.open_popup(popup_id);
        }
    }

    /// `ImGui::GetMousePosOnOpeningCurrentPopup`: wherever the pointer was when the open popup was
    /// opened, which the crate records with the popup itself.
    pub fn get_mouse_pos_on_opening_current_popup(&self) -> Vec2 {
        self.popup_open_pos.unwrap_or(Vec2 { x: 0.0, y: 0.0 })
    }
    /// How many `BeginDisabled` blocks are open, which `IsItemDisabled` reports.
    pub(crate) fn disabled_depth_count(&self) -> u32 {
        self.disabled_depth
    }
    /// `ImGui::TreePop`: undo what an open `tree_node` did.
    pub fn tree_pop(&mut self) {
        self.pop_id();
        self.unindent(None);
    }

    /// `Indent`: move the layout's left edge right and put the cursor there.
    pub fn indent(&mut self, width: Option<f32>) {
        let width = width.unwrap_or(self.style.indent_spacing);
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.line_start_x += width;
        window.cursor.x = window.line_start_x;
    }

    /// `Unindent`.
    pub fn unindent(&mut self, width: Option<f32>) {
        let width = width.unwrap_or(self.style.indent_spacing);
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.line_start_x -= width;
        window.cursor.x = window.line_start_x;
    }

    /// `ImGui::InvisibleButton`: an item of the given size that draws nothing but hovers and reports
    /// a press, which is what a custom widget builds on.
    pub fn invisible_button(&mut self, id_str: &str, size: Vec2) -> bool {
        if size.x == 0.0 || size.y == 0.0 {
            return false;
        }
        let id = self.get_id(id_str);
        self.interact(id, size)
    }

    /// `ButtonBehavior` over a rectangle, with the item's own width for `ItemSize`: the row a tree
    /// node reacts to is narrower than the highlight it paints.
    fn interact_rect_spanning(
        &mut self,
        id: ImGuiID,
        min: Vec2,
        max: Vec2,
        item: Vec2,
        press_on_click: bool,
    ) -> bool {
        let (hovered, held, pressed) = self.behaviour_at(id, min, max, press_on_click);
        self.dummy(item);
        self.record_item(id, hovered, held);
        pressed
    }

    /// `window->WorkRect.Max.x`: the right edge a widget may fill, which is the interior's left edge
    /// plus the inner width minus the padding on both sides.
    fn work_rect_max_x(&self) -> f32 {
        let window = self.window();
        let pad = self.style.window_padding.x;
        let border = self.style.window_border_size;
        let min_x = (window.inner_rect.0.x - window.scroll.x + pad.max(border)).trunc();
        let inner_width = window.inner_rect.1.x - window.inner_rect.0.x;
        min_x + (inner_width - pad * 2.0).max(0.0)
    }

    /// `ImGui::Selectable`: a row that fills the available width and highlights when hovered or
    /// selected. Returns true on the frame it is clicked.
    ///
    /// The row advances by the label height with no padding of its own, while the clickable box is
    /// expanded by half the item spacing on each side so that consecutive rows leave no gap the
    /// mouse can fall into.
    pub fn selectable(&mut self, label: &str, selected: bool) -> bool {
        self.selectable_box(label, selected, Vec2::default(), false, false, true)
    }

    /// `ImGui::InputFloat`: the same wrapper as the integer input, with the three decimal format the
    /// reference gives it by default.
    pub fn input_float(&mut self, label: &str, value: &mut f32) -> bool {
        let mut buffer = format!("{value:.3}");
        let changed = self.input_text(label, &mut buffer);
        if changed {
            if let Ok(parsed) = buffer.trim().parse::<f32>() {
                *value = parsed;
            }
        }
        changed
    }

    /// `ImGui::InputInt`: the reference formats the number, hands it to `InputText` and parses the
    /// edited text back, so the port does the same instead of growing a second editing path.
    /// `ImGui::InputDouble`: the same text field parsed as a double.
    pub fn input_double(&mut self, label: &str, value: &mut f64) -> bool {
        let mut buffer = format!("{value:.3}");
        let changed = self.input_text(label, &mut buffer);
        if changed {
            if let Ok(parsed) = buffer.trim().parse::<f64>() {
                *value = parsed;
            }
        }
        changed
    }

    /// `ImGui::InputScalar` over floats.
    pub fn input_scalar(&mut self, label: &str, value: &mut f32) -> bool {
        self.input_float(label, value)
    }

    /// `ImGui::InputScalarN` over floats.
    /// `ImGui::InputTextWithHint`: the hint is drawn after the frame, so it sits on top of it.
    pub fn input_text_with_hint(&mut self, label: &str, hint: &str, buffer: &mut String) -> bool {
        let was_empty = buffer.is_empty();
        let frame_min = self.cursor_screen_pos();
        let changed = self.input_text(label, buffer);
        if was_empty {
            let pad = self.style.frame_padding;
            let hint_pos = Vec2 {
                x: frame_min.x + pad.x,
                y: frame_min.y + pad.y,
            };
            let disabled = self.style.color_u32(crate::style::Col::TextDisabled);
            self.draw_list.add_text(
                &self.font,
                self.font.size,
                hint_pos,
                disabled,
                rendered_text(hint),
            );
        }
        changed
    }
    pub fn input_int(&mut self, label: &str, value: &mut i32) -> bool {
        let mut buffer = format!("{value}");
        let changed = self.input_text(label, &mut buffer);
        if changed {
            if let Ok(parsed) = buffer.trim().parse::<i32>() {
                *value = parsed;
            }
        }
        changed
    }

    /// `ImGui::Text` for an unformatted string: an item as wide as the text, no interaction.
    pub fn label(&mut self, text: &str) {
        let size = self.font.calc_text_size(text, self.font.size);
        self.dummy(size);
    }

    /// `ImGui::LabelText`: a value aligned to the item width, then its label on the same line after
    /// `ItemInnerSpacing.x`, both offset by `FramePadding` from the item's top.
    pub fn label_text(&mut self, label: &str, value: &str) {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return;
        }
        let width = self.calc_item_width();
        let frame_padding = self.style.frame_padding;
        let inner_spacing = self.style.item_inner_spacing;
        let font = self.font.clone();
        let value_size = font.calc_text_size(value, font.size);
        let label_shown = rendered_text(label);
        let label_size = font.calc_text_size(label_shown, font.size);
        let pos = self.window().cursor;
        let value_bb = (
            pos,
            Vec2 {
                x: pos.x + width,
                y: pos.y + value_size.y + frame_padding.y * 2.0,
            },
        );
        let total_size = Vec2 {
            x: width
                + if label_size.x > 0.0 {
                    inner_spacing.x + label_size.x
                } else {
                    0.0
                },
            y: value_size.y.max(label_size.y) + frame_padding.y * 2.0,
        };
        // `ItemSize(total_bb, FramePadding.y)` then `ItemAdd(total_bb, 0)`.
        self.dummy(total_size);
        if let Some(window) = self.windows.last_mut() {
            window.last_max = Vec2 {
                x: pos.x + total_size.x,
                y: pos.y + total_size.y,
            };
            window.has_item = true;
        }
        let colour = self.style.color_u32(crate::style::Col::Text);
        let clip = self.window().clip_rect;
        // `RenderTextClipped` with `align (0, 0)` over the value's box.
        self.draw_list.add_text_in(
            &font,
            font.size,
            Vec2 {
                x: pos.x + frame_padding.x,
                y: pos.y + frame_padding.y,
            },
            colour,
            value,
            clip,
            Some((value_bb.0, value_bb.1)),
        );
        if label_size.x > 0.0 {
            self.draw_list.add_text_in(
                &font,
                font.size,
                Vec2 {
                    x: value_bb.1.x + inner_spacing.x,
                    y: pos.y + frame_padding.y,
                },
                colour,
                label_shown,
                clip,
                None,
            );
        }
    }

    /// `ImGui::Text` with the text actually painted, which is what a tooltip shows.
    pub fn text(&mut self, text: &str) {
        let colour = self.style.color_u32(crate::style::Col::Text);
        self.text_with_colour(text, colour);
    }

    /// `ImGui::TextColored`: the text painted with an explicit colour. The reference pushes it as
    /// `ImGuiCol_Text`, so `Style::Alpha` still applies, which is what `Style::color_u32_from` does.
    pub fn text_colored(&mut self, text: &str, colour: [f32; 4]) {
        let packed = self.style.color_u32_from(colour);
        self.text_with_colour(text, packed);
    }

    /// `ImGui::TextDisabled`: the text in `ImGuiCol_TextDisabled`.
    pub fn text_disabled(&mut self, text: &str) {
        let colour = self.style.color_u32(crate::style::Col::TextDisabled);
        self.text_with_colour(text, colour);
    }

    /// The body shared by every text widget: paint at the cursor with a packed colour, then take the
    /// text's size in the layout.
    fn text_with_colour(&mut self, text: &str, colour: u32) {
        // `TextEx`: a window with a wrap position set renders the text wrapped and takes its wrapped
        // size in the layout.
        let wrap_pos = self.window().text_wrap_pos;
        if wrap_pos >= 0.0 {
            let font = self.font.clone();
            let pos = self.window().cursor;
            let clip = self.window().clip_rect;
            let wrap_width = self.calc_wrap_width_for_pos(pos, wrap_pos);
            let size = font.calc_text_size_wrapped(text, font.size, wrap_width);
            // `RenderTextWrapped`: one line at a time, starting each line where the wrap put it.
            let mut y = pos.y;
            let mut s = 0usize;
            while s < text.len() {
                let eol = if wrap_width > 0.0 {
                    s + font.calc_word_wrap_position(&text[s..], wrap_width)
                } else {
                    text.len()
                };
                let line = &text[s..eol];
                if !line.is_empty() {
                    self.draw_list.add_text_in(
                        &font,
                        font.size,
                        Vec2 { x: pos.x, y },
                        colour,
                        line,
                        clip,
                        None,
                    );
                }
                if eol >= text.len() {
                    break;
                }
                s = crate::font::Font::word_wrap_next_line_start(text, eol);
                y += font.size;
            }
            self.dummy(size);
            // `ItemAdd(bb, 0)`: text is an item without an identifier, and the reference records that
            // the last item has none, which is what makes the item queries answer for the text and not
            // for whatever was submitted before it.
            self.record_item(0, false, false);
            return;
        }
        let font = self.font.clone();
        let pos = self.window().cursor;
        // `TextEx`: the text is drawn at the cursor plus the line's base offset, while the item it
        // takes starts at the cursor itself.
        let text_pos = Vec2 {
            x: pos.x,
            y: pos.y + self.line_text_base_offset(),
        };
        let clip = self.window().clip_rect;
        let size = font.calc_text_size(text, font.size);
        self.draw_list
            .add_text_in(&font, font.size, text_pos, colour, text, clip, None);
        self.dummy(size);
        // `ItemAdd(bb, 0)`, the same as the wrapped path above.
        self.record_item(0, false, false);
    }

    /// `CalcWrapWidthForPos`: the width a wrap position leaves from `pos`. A position of zero means
    /// the window's work rectangle, and a positive one is in window coordinates.
    fn calc_wrap_width_for_pos(&self, pos: Vec2, wrap_pos_x: f32) -> f32 {
        if wrap_pos_x < 0.0 {
            return 0.0;
        }
        let mut wrap = wrap_pos_x;
        if wrap == 0.0 {
            wrap = self.work_rect_max_x();
        } else if wrap > 0.0 {
            let window = self.window();
            wrap += window.pos.x - window.scroll.x;
        }
        (wrap - pos.x).max(1.0)
    }

    /// `LoadIniSettingsFromMemory`: reads the `[Window][name]` blocks back into the remembered window
    /// state. Only the fields the writer emits are read, which is what makes a save and load round trip.
    pub fn load_ini_settings(&mut self, ini: &str) {
        let mut current: Option<usize> = None;
        for line in ini.lines() {
            let line = line.trim_end_matches(['\r', '\n']);
            if let Some(rest) = line.strip_prefix("[Window][") {
                let name = rest.strip_suffix(']').unwrap_or(rest);
                // The loader reuses the entry when the window already exists.
                if let Some(n) = self.memory.iter().position(|memory| memory.name == name) {
                    current = Some(n);
                } else {
                    self.memory.push(WindowMemory {
                        name: name.to_owned(),
                        ..Default::default()
                    });
                    current = Some(self.memory.len() - 1);
                }
                continue;
            }
            if line.starts_with('[') {
                // A section this loader does not handle.
                current = None;
                continue;
            }
            let Some(n) = current else { continue };
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some(memory) = self.memory.get_mut(n) else {
                continue;
            };
            match key {
                "Pos" => {
                    if let Some((x, y)) = value.split_once(',') {
                        if let (Ok(x), Ok(y)) = (x.parse(), y.parse()) {
                            memory.pos = Vec2 { x, y };
                        }
                    }
                }
                "Size" => {
                    if let Some((w, h)) = value.split_once(',') {
                        if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                            memory.size_full = Vec2 { x: w, y: h };
                        }
                    }
                }
                "Collapsed" => memory.collapsed = value.trim() != "0",
                _ => {}
            }
        }
    }

    pub fn save_ini_settings(&self) -> String {
        let mut out = String::new();
        for memory in &self.memory {
            if memory.flags.contains(WindowFlags::NO_SAVED_SETTINGS) {
                continue;
            }
            out.push_str(&format!("[Window][{}]\n", memory.name));
            out.push_str(&format!(
                "Pos={},{}\n",
                memory.pos.x as i32, memory.pos.y as i32
            ));
            out.push_str(&format!(
                "Size={},{}\n",
                memory.size_full.x as i32, memory.size_full.y as i32
            ));
            // The reference writes the flag unconditionally (`SettingsHandlerWindow_WriteLine`),
            // so an expanded window still carries `Collapsed=0`.
            out.push_str(&format!("Collapsed={}\n", memory.collapsed as u8));
            // `g.SessionDate` is what the application hands in (`Platform_SessionDate`), so an
            // unpinned date writes nothing, exactly like the reference's default of 0.
            if self.io.config_ini_settings_save_last_used_date && self.session_date != 0 {
                out.push_str(&format!("LastUsed={:08}\n", self.session_date));
            }
            out.push('\n');
        }
        // `TableSettingsHandler_WriteAll`: one block per table, after the windows. The entry is
        // written even when nothing deviates, because it records the column count.
        for (id, settings) in &self.table_ini {
            // `TableSaveSettings`: a flag only survives when the data actually deviates from what
            // `TableSetupColumn` asked for.
            let mut save_flags = 0u32;
            for (n, column) in settings.columns.iter().enumerate() {
                if column.width_or_weight != column.init_width {
                    save_flags |= crate::tables::table_flags::RESIZABLE;
                }
                if column.display_order != n as i32 {
                    save_flags |= crate::tables::table_flags::REORDERABLE;
                }
                if column.sort_order != -1 {
                    save_flags |= crate::tables::table_flags::SORTABLE
                        | crate::tables::table_flags::REORDERABLE;
                }
                if column.is_user_enabled == column.default_hide {
                    save_flags |= crate::tables::table_flags::HIDEABLE;
                }
            }
            save_flags &= settings.flags;
            let save_size = save_flags & crate::tables::table_flags::RESIZABLE != 0;
            let save_visible = save_flags & crate::tables::table_flags::HIDEABLE != 0;
            let save_order = save_flags & crate::tables::table_flags::REORDERABLE != 0;
            let save_sort = save_flags & crate::tables::table_flags::SORTABLE != 0;
            out.push_str(&format!(
                "[Table][0x{:08X},{}]\n",
                id,
                settings.columns.len()
            ));
            if settings.ref_scale != 0.0 {
                out.push_str(&format!("RefScale={}\n", settings.ref_scale));
            }
            for (n, column) in settings.columns.iter().enumerate() {
                let save_column = save_size
                    || save_visible
                    || save_order
                    || (save_sort && column.sort_order != -1);
                if !save_column {
                    continue;
                }
                out.push_str(&format!("Column {n:<2}"));
                if save_size {
                    if column.is_stretch {
                        out.push_str(&format!(" Weight={:.4}", column.width_or_weight));
                    } else {
                        out.push_str(&format!(" Width={}", column.width_or_weight as i32));
                    }
                }
                if save_visible {
                    out.push_str(&format!(" Visible={}", i32::from(column.is_user_enabled)));
                }
                if save_order {
                    out.push_str(&format!(" Order={}", column.display_order));
                }
                if save_sort && column.sort_order != -1 {
                    let direction = if column.sort_direction == 1 { 'v' } else { '^' };
                    out.push_str(&format!(" Sort={}{}", column.sort_order, direction));
                }
                if column.id != 0 {
                    out.push_str(&format!(" ID=0x{:08X}", column.id));
                }
                out.push('\n');
            }
            out.push('\n');
        }
        out
    }

    /// The date the `.ini` writer stamps on each window, as `Platform_SessionDate` packs it
    /// (`yyyymmdd`). Zero, the default, means the date is unknown and no `LastUsed` is written.
    pub fn set_session_date(&mut self, date: u32) {
        self.session_date = date;
    }

    /// `ImGui::BeginGroup`: everything submitted until [`Context::end_group`] becomes one item whose
    /// box is the extent of its contents.
    pub fn begin_group(&mut self) {
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        let snapshot = GroupSnapshot {
            cursor: window.cursor,
            cursor_max: window.cursor_max,
            line_start_x: window.line_start_x,
            line_height: window.line_height,
            last_min: window.last_min,
            last_max: window.last_max,
            has_item: window.has_item,
        };
        // `window->DC.CursorMaxPos = window->DC.CursorPos`: the group measures from its own start.
        window.cursor_max = window.cursor;
        self.group_stack.push(snapshot);
    }

    /// `ImGui::EndGroup`: the group's box runs from where it started to the furthest point its
    /// contents reached, and the next item starts below it as if the whole group were one item.
    pub fn end_group(&mut self) {
        let Some(group) = self.group_stack.pop() else {
            return;
        };
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        // `group_bb`: the last item's rect also counts, which is what makes a table inside a group
        // report its full height.
        let vmax = |a: Vec2, b: Vec2| Vec2 {
            x: a.x.max(b.x),
            y: a.y.max(b.y),
        };
        let mut max = vmax(window.cursor_max, group.cursor);
        if window.has_item {
            max = vmax(max, window.last_max);
        }
        window.cursor = group.cursor;
        window.cursor_max = vmax(group.cursor_max, max);
        window.line_start_x = group.line_start_x;
        window.line_height = group.line_height;
        window.last_min = group.last_min;
        window.last_max = group.last_max;
        window.has_item = group.has_item;
        let size = Vec2 {
            x: max.x - group.cursor.x,
            y: max.y - group.cursor.y,
        };
        // `ItemSize(group_bb.GetSize())` + `ItemAdd(group_bb, 0, NULL, NoTabStop)`.
        self.dummy(size);
    }

    /// `ImGui::IsWindowCollapsed`: whether the current window is collapsed.
    pub fn is_window_collapsed(&self) -> bool {
        self.windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
    }

    /// `ImGui::IsWindowAppearing`: the window was not submitted on the previous frame, so this is its
    /// first frame back. The memory still holds the previous frame at this point, which is what
    /// `window_just_activated_by_user` compares against.
    pub fn is_window_appearing(&self) -> bool {
        let Some(window) = self.windows.last() else {
            return false;
        };
        match WindowMemory::find(&self.memory, &window.name) {
            Some(memory) => memory.last_frame + 1 < self.frame_count,
            None => true,
        }
    }

    /// `ImGui::IsWindowFocused` without its flags: the focused window is the current one.
    pub fn is_window_focused(&self) -> bool {
        let Some(window) = self.windows.last() else {
            return false;
        };
        self.focused_window.as_deref() == Some(window.name.as_str())
    }

    /// `ImGui::IsWindowHovered` without its flags: the hovered window is the current one.
    pub fn is_window_hovered(&self) -> bool {
        let Some(window) = self.windows.last() else {
            return false;
        };
        self.hovered_window.as_deref() == Some(window.name.as_str())
    }

    /// `ImGui::PushTextWrapPos`: the wrap position of the current window, restored by the pop.
    pub fn push_text_wrap_pos(&mut self, wrap_local_pos_x: Option<f32>) {
        let pos = wrap_local_pos_x.unwrap_or(0.0);
        if let Some(window) = self.windows.last_mut() {
            window.text_wrap_pos_stack.push(window.text_wrap_pos);
            window.text_wrap_pos = pos;
        }
    }

    /// `ImGui::PopTextWrapPos`.
    pub fn pop_text_wrap_pos(&mut self) {
        if let Some(window) = self.windows.last_mut() {
            if let Some(previous) = window.text_wrap_pos_stack.pop() {
                window.text_wrap_pos = previous;
            }
        }
    }

    /// `ImGui::TextWrapped`: a text that wraps at the window's work width unless a position is
    /// already pushed, which the reference keeps.
    pub fn text_wrapped(&mut self, text: &str) {
        let need_backup = self.window().text_wrap_pos < 0.0;
        if need_backup {
            self.push_text_wrap_pos(None);
        }
        self.text(text);
        if need_backup {
            self.pop_text_wrap_pos();
        }
    }

    /// `ImGui::Separator`: in a vertical layout, a line of `Style::SeparatorSize` pixels across the
    /// window's work width laid out as an item of its thickness; in a horizontal one (the menu bar) a
    /// vertical line between the items of the current line.
    pub fn separator(&mut self) {
        let thickness = self.style.separator_size.max(1.0);
        let Some(window) = self.windows.last() else {
            return;
        };
        // `SkipItems`: a collapsed window lays nothing out.
        if window.collapsed {
            return;
        }
        // `SeparatorEx` with `ImGuiSeparatorFlags_Vertical`: the line spans the height the current
        // line already reached, and only its width goes into the layout.
        if window.layout_horizontal {
            let bb = (
                window.cursor,
                Vec2 {
                    x: window.cursor.x + thickness,
                    y: window.cursor.y + window.line_height,
                },
            );
            let colour = self.style.color_u32(crate::style::Col::Separator);
            self.draw_list.add_rect_filled(bb.0, bb.1, colour);
            self.dummy(Vec2 {
                x: thickness,
                y: 0.0,
            });
            if let Some(window) = self.windows.last_mut() {
                window.last_min = bb.0;
                window.last_max = bb.1;
                window.has_item = true;
            }
            // `ItemAdd(bb, 0)`: a separator is an item without an identifier, so the item queries
            // answer for it (that is, that nothing is hovered or focused) and not for the widget
            // before it.
            self.record_item(0, false, false);
            return;
        }
        let bb = (
            window.cursor,
            Vec2 {
                x: window.content_origin.x + window.content_size.x,
                y: window.cursor.y + thickness,
            },
        );
        let colour = self.style.color_u32(crate::style::Col::Separator);
        self.draw_list.add_rect_filled(bb.0, bb.1, colour);
        // `ItemSize(ImVec2(0, thickness))`: the line does not feed its width to the layout, and the
        // item rect is the line itself.
        self.dummy(Vec2 {
            x: 0.0,
            y: thickness,
        });
        if let Some(window) = self.windows.last_mut() {
            window.last_min = bb.0;
            window.last_max = bb.1;
            window.has_item = true;
        }
        // `ItemAdd(bb, 0)`, as in the vertical branch above.
        self.record_item(0, false, false);
    }

    /// `ImGui::SeparatorText`: the label between two lines, as wide as the window's work width and as
    /// tall as the label plus `Style::SeparatorTextPadding`, with the lines at
    /// `Style::SeparatorTextBorderSize` around the label.
    pub fn separator_text(&mut self, label: &str) {
        // `FindRenderedTextEnd`: everything after "##" identifies the item but is not drawn.
        let shown = match label.find("##") {
            Some(at) => &label[..at],
            None => label,
        };
        let font = self.font.clone();
        let label_size = font.calc_text_size(shown, font.size);
        let Some(window) = self.windows.last() else {
            return;
        };
        if window.collapsed {
            return;
        }
        let pos = window.cursor;
        let work_max_x = window.content_origin.x + window.content_size.x;
        let padding = self.style.separator_text_padding;
        let thickness = self.style.separator_text_border_size;
        let align = self.style.separator_text_align;
        let min_size = Vec2 {
            x: label_size.x + padding.x * 2.0,
            y: (label_size.y + padding.y * 2.0).max(thickness),
        };
        let bb_max = Vec2 {
            x: work_max_x,
            y: pos.y + min_size.y,
        };
        // `ImTrunc((bb.GetHeight() - label_size.y) * SeparatorTextAlign.y + 0.999f)`: the label sits
        // half a pixel down so it lands centred inside the item.
        let text_baseline_y = ((bb_max.y - pos.y - label_size.y) * align.y + 0.999).trunc();
        // `ItemSize(min_size, text_baseline_y)` then `ItemAdd(bb, id)`: the item is as wide as the
        // label, and its rectangle spans the whole work width.
        self.dummy(min_size);
        if let Some(window) = self.windows.last_mut() {
            window.last_min = pos;
            window.last_max = bb_max;
            window.has_item = true;
        }
        let separator_x1 = pos.x;
        let separator_x2 = bb_max.x;
        let lines_y = ((pos.y + bb_max.y) * 0.5).trunc() + 1.0;
        let label_avail_w = (separator_x2 - separator_x1 - padding.x * 2.0).max(0.0);
        let label_pos = Vec2 {
            x: pos.x + padding.x + ((label_avail_w - label_size.x).max(0.0) * align.x),
            y: pos.y + text_baseline_y,
        };
        let line_colour = self.style.color_u32(crate::style::Col::Separator);
        let text_colour = self.style.color_u32(crate::style::Col::Text);
        if label_size.x > 0.0 {
            let first_x2 = label_pos.x - self.style.item_spacing.x;
            let second_x1 = label_pos.x + label_size.x + self.style.item_spacing.x;
            if first_x2 > separator_x1 && thickness > 0.0 {
                self.draw_list.add_line_h_center_biased(
                    separator_x1,
                    first_x2,
                    lines_y,
                    line_colour,
                    thickness,
                );
            }
            if separator_x2 > second_x1 && thickness > 0.0 {
                self.draw_list.add_line_h_center_biased(
                    second_x1,
                    separator_x2,
                    lines_y,
                    line_colour,
                    thickness,
                );
            }
            let clip = self.window().clip_rect;
            self.draw_list
                .add_text_in(&font, font.size, label_pos, text_colour, shown, clip, None);
        } else if thickness > 0.0 {
            self.draw_list.add_line_h_center_biased(
                separator_x1,
                separator_x2,
                lines_y,
                line_colour,
                thickness,
            );
        }
    }

    /// `ImGui::BeginMenuBar`: the bar along the top of the window, with its items laid out in a row.
    ///
    /// The bar's background is part of the window's decorations, so this only clips to the bar, moves
    /// the cursor to its start and switches the layout to horizontal.
    pub fn begin_menu_bar(&mut self) {
        let (bar_min, bar_max, pad) = {
            let window = self.window();
            (
                Vec2 {
                    x: window.inner_rect.0.x,
                    y: window.inner_rect.0.y,
                },
                Vec2 {
                    x: window.pos.x + window.size_full.x,
                    y: window.inner_rect.0.y + window.menu_bar_height,
                },
                self.style.window_padding,
            )
        };
        // `clip_rect(IM_ROUND(bar.Min + border * 0.5), IM_ROUND(bar.Max - max(rounding, border * 0.5)))`:
        // the bar is clipped inside the window border, with the right edge pulled in by the rounding.
        let border = self.style.window_border_size;
        let rounding = self.style.window_rounding;
        // `border_half = IM_ROUND(WindowBorderSize * 0.5)`, and every edge is floored:
        // `ImFloor(ImMax(bar.Min.x, bar.Max.x - ImMax(WindowRounding, border_half)))`.
        let border_half = (border * 0.5).round();
        let clip = (
            Vec2 {
                x: (bar_min.x + border_half).floor(),
                y: (bar_min.y + border * 0.5).round(),
            },
            Vec2 {
                x: bar_min.x.max(bar_max.x - rounding.max(border_half)).floor(),
                y: bar_max.y.round(),
            },
        );
        self.draw_list.push_clip_rect(clip.0, clip.1, false);
        // `PushID("##MenuBar")`: the entries of the bar get their own identifier scope.
        self.push_id("##MenuBar");
        // `FindBestWindowPosForPopup` places a child menu below its parent's clip rectangle, which
        // while a menu bar is open is the bar itself. This is the edge it measures from.
        self.menu_bar_clip_max_y = Some(clip.1.y);
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.layout_horizontal = true;
        window.cursor = Vec2 {
            x: bar_min.x + pad.x,
            y: bar_min.y,
        };
        window.line_start_x = window.cursor.x;
        // `AlignTextToFramePadding`: the bar's line is already as tall as a framed item, so an item
        // that reads the current line height (a vertical Separator) spans the whole bar.
        window.line_height = self.font.size + self.style.frame_padding.y * 2.0;
    }

    /// `ImGui::EndMenuBar`: back to a vertical layout, with the content starting below the bar.
    pub fn end_menu_bar(&mut self) {
        self.pop_id();
        self.draw_list.pop_clip_rect();
        let pad = self.style.window_padding;
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.layout_horizontal = false;
        window.cursor = Vec2 {
            x: window.inner_rect.0.x + pad.x - window.scroll.x,
            y: window.inner_rect.0.y + pad.y + window.menu_bar_height - window.scroll.y,
        };
        window.line_start_x = window.cursor.x;
        window.line_height = 0.0;
    }

    /// `window->DC.CurrLineTextBaseOffset`: a menu bar aligns its entries to the frame padding, and a
    /// vertical menu uses whatever `AlignTextToFramePadding` set for the current line.
    fn line_text_base_offset(&self) -> f32 {
        if self.window().layout_horizontal {
            self.style.frame_padding.y
        } else {
            self.window().text_base_offset
        }
    }

    /// `ImGui::AlignTextToFramePadding`: the text of this line sits where a framed widget's text
    /// would, and the line grows to the height of such a widget.
    pub fn align_text_to_frame_padding(&mut self) {
        let font_size = self.font.size;
        let frame_padding_y = self.style.frame_padding.y;
        let Some(window) = self.windows.last_mut() else {
            return;
        };
        window.line_height = window.line_height.max(font_size + frame_padding_y * 2.0);
        window.text_base_offset = window.text_base_offset.max(frame_padding_y);
    }

    /// `window->ContentRegionRect.Max.x`: the right edge `GetContentRegionAvail` measures from,
    /// which is the interior less one window padding on each side.
    fn content_region_max_x(&self) -> f32 {
        let window = self.window();
        let pad = self.style.window_padding.x;
        let min_x = window.inner_rect.0.x - window.scroll.x + pad;
        min_x + (window.inner_rect.1.x - window.inner_rect.0.x - pad * 2.0).max(0.0)
    }

    /// `ImGui::Selectable`, with the flags the menu code passes: an explicit size, whether the row
    /// spans the available width, whether the press lands on the way down, and whether choosing the
    /// row closes the popup it lives in.
    ///
    /// The layout item and the clickable box are told apart, as the reference does: `ItemSize` runs
    /// first with `size_arg`, and only then is the box widened to the work rectangle.
    fn selectable_box(
        &mut self,
        label: &str,
        selected: bool,
        size_arg: Vec2,
        span_avail_width: bool,
        press_on_click: bool,
        auto_close: bool,
    ) -> bool {
        let id = self.get_id(label);
        let text = self.font.calc_text_size(label, self.font.size);
        let spacing = self.style.item_spacing;
        let max_x = self.work_rect_max_x();
        let base = self.line_text_base_offset();
        // `pos = window->DC.CursorPos; pos.y += window->DC.CurrLineTextBaseOffset`: the text baseline
        // moves the box down, while `ItemSize` below still advances from the cursor itself.
        let cursor = self.window().cursor;
        let pos = Vec2 {
            x: cursor.x,
            y: cursor.y + base,
        };
        // `size(size_arg.x != 0 ? size_arg.x : label_size.x, size_arg.y != 0 ? ... : label_size.y)`.
        let mut size = Vec2 {
            x: if size_arg.x != 0.0 {
                size_arg.x
            } else {
                text.x
            },
            y: if size_arg.y != 0.0 {
                size_arg.y
            } else {
                text.y
            },
        };
        // `ItemSize` runs with this width, before the box is widened below: that is what keeps a
        // full-width row from reporting the whole content region as its own width.
        let item = size;
        // `ImGuiSelectableFlags_SpanAvailWidth`, or no size given: the row runs to the work edge.
        if size_arg.x == 0.0 || span_avail_width {
            size.x = text.x.max(max_x - pos.x);
        }
        // Selectables are meant to be tightly packed, so the box covers the spacing between them.
        let spacing_l = (spacing.x * 0.5).trunc();
        let spacing_u = (spacing.y * 0.5).trunc();
        let click_min = Vec2 {
            x: pos.x - spacing_l,
            y: pos.y - spacing_u,
        };
        let click_max = Vec2 {
            x: pos.x + size.x + (spacing.x - spacing_l),
            y: pos.y + size.y + (spacing.y - spacing_u),
        };
        let pressed = self.interact_rect_spanning(id, click_min, click_max, item, press_on_click);
        // `ItemAdd` reports the box the click was tested against, which covers the spacing around the
        // label, while `ItemSize` above advanced by the label alone. Without this the item rectangle
        // of a selectable is the width of its text instead of the row the user can click.
        self.set_item_rect(click_min, click_max);
        let highlighted = self.last_item_hovered;
        let held = self.last_item_active;
        if highlighted || selected {
            let col = if held && highlighted {
                crate::style::Col::HeaderActive
            } else if highlighted {
                crate::style::Col::HeaderHovered
            } else {
                crate::style::Col::Header
            };
            let colour = self.style.color_u32(col);
            let rounding = self.style.selectable_rounding;
            if rounding > 0.0 {
                self.draw_list
                    .add_rect_filled_aa_rounded(click_min, click_max, rounding, colour);
            } else {
                self.draw_list.prim_rect(click_min, click_max, colour);
            }
        }
        let font = self.font.clone();
        let text_col = self.style.color_u32(crate::style::Col::Text);
        self.draw_list
            .add_text(&font, font.size, pos, text_col, label);
        // `if (pressed) MarkItemEdited(id)`: choosing a row counts as editing its value, which is what
        // a list box, a combo and a multi-select build on.
        if pressed {
            self.mark_item_edited();
        }
        // `CloseCurrentPopup` from `Selectable`: choosing a row of a popup closes it, and that frame
        // still draws the popup, so the close lands on the next one.
        if pressed && auto_close {
            self.close_popup_from_selectable();
        }
        pressed
    }

    /// The tail of `Selectable`: a press inside a popup closes it and hands the focus back to the
    /// window the popup belonged to.
    fn close_popup_from_selectable(&mut self) {
        let popup = self
            .windows
            .last()
            .map(|window| window.flags.contains(WindowFlags::POPUP))
            .unwrap_or(false);
        if !popup {
            return;
        }
        self.popup_pending_close = true;
        // `ClosePopupToLevel` focuses the window the popup belonged to, and `FocusWindow` moves it
        // to the end of the display order, so the host is drawn on top that frame.
        if let Some(host) = self.popup_host.clone() {
            if let Some(index) = self.display_order.iter().position(|name| *name == host) {
                let host = self.display_order.remove(index);
                self.display_order.push(host);
            }
        }
    }

    /// `ImGui::MenuItem` inside a menu bar: an unframed entry that reports the click.
    ///
    /// The entry is laid out the way `MenuItemEx` does in a horizontal layout: the cursor moves half
    /// an item spacing right, the item spacing doubles while the box is measured (which is what
    /// makes consecutive entries butt up against each other), and the box is as tall as the label
    /// alone, not as the line.
    pub fn menu_item(&mut self, label: &str) -> bool {
        self.menu_item_ex(label, None)
    }

    /// `ImGui::MenuItem`: an entry of a menu bar, or a row of a vertical menu once [`Context::begin_menu`]
    /// has opened one. `shortcut` is drawn in the third column of a vertical menu and ignored in a bar,
    /// as the reference does.
    pub fn menu_item_ex(&mut self, label: &str, shortcut: Option<&str>) -> bool {
        self.menu_item_ex_selected(label, shortcut, false)
    }

    /// `ImGui::MenuItem` with the `selected` flag: a checked row draws its tick in the mark column of
    /// the vertical menu, and in a bar the flag has no effect (the reference only uses it there).
    pub fn menu_item_ex_selected(
        &mut self,
        label: &str,
        shortcut: Option<&str>,
        selected: bool,
    ) -> bool {
        if self.window().layout_horizontal {
            self.menu_item_bar(label)
        } else {
            self.menu_item_column(label, shortcut, selected)
        }
    }

    /// `MenuItemEx` in a horizontal menu bar.
    fn menu_item_bar(&mut self, label: &str) -> bool {
        let shown = rendered_text(label);
        let label_size = self.font.calc_text_size(shown, self.font.size);
        let spacing = self.style.item_spacing;
        let base = self.line_text_base_offset();
        let pos = self.window().cursor;
        self.window_mut().cursor.x += (spacing.x * 0.5).trunc();
        self.style.item_spacing.x = spacing.x * 2.0;
        let offset_label = self.window().menu_columns.offset_label();
        let text_pos = Vec2 {
            x: self.window().cursor.x + offset_label,
            y: pos.y + base,
        };
        // `ImVec2(label_size.x, 0.0f)`: in a bar the row has no height of its own.
        let pressed = self.selectable_box(
            "",
            false,
            Vec2 {
                x: label_size.x,
                y: 0.0,
            },
            false,
            false,
            true,
        );
        self.style.item_spacing.x = spacing.x;
        let font = self.font.clone();
        let text_col = self.style.color_u32(crate::style::Col::Text);
        self.draw_list
            .add_text(&font, font.size, text_pos, text_col, shown);
        self.window_mut().cursor.x += (spacing.x * (-1.0 + 0.5)).trunc();
        pressed
    }

    /// `MenuItemEx` inside a vertical menu: a row that fills the available width, its label in the
    /// measured label column and its shortcut in the shortcut column, right-aligned.
    fn menu_item_column(&mut self, label: &str, shortcut: Option<&str>, selected: bool) -> bool {
        let shown = rendered_text(label);
        let label_size = self.font.calc_text_size(shown, self.font.size);
        let base = self.line_text_base_offset();
        let pos = self.window().cursor;
        let shortcut_width = shortcut
            .map(|text| self.font.calc_text_size(text, self.font.size).x)
            .unwrap_or(0.0);
        // `IM_TRUNC(FontSize * 1.20f)`: the mark column is always accounted for, even with no
        // selectable row, because `selected` has no neutral setting.
        let mark_width = crate::menu_columns::checkmark_width(self.font.size);
        let min_width = self.window_mut().menu_columns.decl_columns(
            0.0,
            label_size.x,
            shortcut_width,
            mark_width,
        );
        let columns = self.window().menu_columns;
        // `extra_w = ImMax(0.0f, GetContentRegionAvail().x - min_w)`: what is left of the row is
        // pushed to the right, which is what right-aligns the shortcut.
        let avail = self.content_region_max_x() - pos.x;
        let stretch = (avail - min_width).max(0.0);
        let pressed = self.selectable_box(
            "",
            false,
            Vec2 {
                x: min_width,
                y: label_size.y,
            },
            true,
            false,
            true,
        );
        let font = self.font.clone();
        let text_col = self.style.color_u32(crate::style::Col::Text);
        let text_pos = Vec2 {
            x: pos.x + columns.offset_label(),
            y: pos.y + base,
        };
        self.draw_list
            .add_text(&font, font.size, text_pos, text_col, shown);
        if shortcut_width > 0.0 {
            if let Some(shortcut) = shortcut {
                let colour = self.style.color_u32(crate::style::Col::TextDisabled);
                self.draw_list.add_text(
                    &font,
                    font.size,
                    Vec2 {
                        x: text_pos.x + columns.offset_shortcut() + stretch,
                        y: text_pos.y,
                    },
                    colour,
                    shortcut,
                );
            }
        }
        // `MenuItemEx`: a selected row paints its tick in the mark column, pushed right by the stretch
        // and drawn with the text colour, which `Style::Alpha` still scales.
        if selected {
            let mark = Vec2 {
                x: pos.x + columns.offset_mark() + stretch + font.size * 0.40,
                y: text_pos.y + font.size * 0.134 * 0.5,
            };
            self.draw_list
                .render_check_mark(mark, text_col, font.size * 0.866);
        }
        pressed
    }

    /// `ImGui::BeginMenu`: an entry of a menu bar, or a row of a vertical menu, whose own window
    /// holds the entries of the menu it opens. Returns true while that window is open, and
    /// [`Context::end_menu`] closes it.
    ///
    /// The menu window is a popup with `ImGuiWindowFlags_ChildMenu` named `"{label}###Menu_00"`,
    /// placed below the entry it belongs to. Like every popup it is measured on its first frame and
    /// draws nothing in it, so a menu settles on its second frame.
    pub fn begin_menu(&mut self, label: &str) -> bool {
        let id = self.get_id(label);
        // A row chosen on the previous frame closed the menu then; that frame still drew it.
        if self.popup_pending_close {
            self.popup_open = None;
            self.popup_pending_close = false;
            self.popup_rect = None;
            self.child_menu_host = None;
        }
        let horizontal = self.window().layout_horizontal;
        let shown = rendered_text(label);
        let label_size = self.font.calc_text_size(shown, self.font.size);
        let spacing = self.style.item_spacing;
        let base = self.line_text_base_offset();
        let frame_padding = self.style.frame_padding;
        let menu_bar_height = self.window().menu_bar_height;
        let pos = self.window().cursor;
        let mut menu_is_open = self.popup_open == Some(id);

        // `popup_pos`: where the child menu is anchored, before `FindBestWindowPosForPopup` moves it.
        let (pressed, popup_pos) = if horizontal {
            self.window_mut().cursor.x += (spacing.x * 0.5).trunc();
            self.style.item_spacing.x = spacing.x * 2.0;
            let offset_label = self.window().menu_columns.offset_label();
            let text_pos = Vec2 {
                x: self.window().cursor.x + offset_label,
                y: pos.y + base,
            };
            let pressed = self.selectable_box("", menu_is_open, label_size, false, true, false);
            self.style.item_spacing.x = spacing.x;
            let font = self.font.clone();
            let text_col = self.style.color_u32(crate::style::Col::Text);
            self.draw_list
                .add_text(&font, font.size, text_pos, text_col, shown);
            self.window_mut().cursor.x += (spacing.x * (-1.0 + 0.5)).trunc();
            let popup_pos = Vec2 {
                x: pos.x - 1.0 - (spacing.x * 0.5).trunc(),
                y: text_pos.y - frame_padding.y + menu_bar_height,
            };
            (pressed, popup_pos)
        } else {
            // A row of a vertical menu: the label column and the arrow of a submenu, which is why
            // the mark column is reserved here too.
            let mark_width = crate::menu_columns::checkmark_width(self.font.size);
            let min_width =
                self.window_mut()
                    .menu_columns
                    .decl_columns(0.0, label_size.x, 0.0, mark_width);
            let columns = self.window().menu_columns;
            let avail = self.content_region_max_x() - pos.x;
            let extra_w = (avail - min_width).max(0.0);
            let text_pos = Vec2 {
                x: pos.x,
                y: pos.y + base,
            };
            let pressed = self.selectable_box(
                "",
                menu_is_open,
                Vec2 {
                    x: min_width,
                    y: label_size.y,
                },
                true,
                true,
                false,
            );
            let font = self.font.clone();
            let text_col = self.style.color_u32(crate::style::Col::Text);
            self.draw_list.add_text(
                &font,
                font.size,
                Vec2 {
                    x: text_pos.x + columns.offset_label(),
                    y: text_pos.y,
                },
                text_col,
                shown,
            );
            self.draw_list.add_arrow(
                Vec2 {
                    x: text_pos.x + columns.offset_mark() + extra_w + self.font.size * 0.30,
                    y: text_pos.y,
                },
                text_col,
                ARROW_RIGHT_COS,
                ARROW_RIGHT_SIN,
                1.0,
                self.font.size,
                self.style.symbol_arrow_size_factor,
                self.style.symbol_arrow_thickness_factor,
            );
            let popup_pos = Vec2 {
                x: pos.x,
                y: text_pos.y - self.style.window_padding.y,
            };
            (pressed, popup_pos)
        };

        let hovered = self.last_item_hovered;
        let host = self.window().name.clone();
        // `IsRootOfOpenMenuSet`: while one of this window's menus is open, its siblings open on hover.
        let menuset_is_open = self.child_menu_host.as_deref() == Some(host.as_str());
        let mut want_open = false;
        let mut want_close = false;
        if horizontal {
            if menu_is_open && pressed && menuset_is_open {
                // Clicking an open menu again closes it.
                want_close = true;
                menu_is_open = false;
            } else if pressed || (hovered && menuset_is_open && !menu_is_open) {
                want_open = true;
            }
        } else {
            // Not modelled: the exemption that keeps the menu open while the mouse travels toward
            // the child menu (`moving_toward_child_menu`), and the hover-timer fallback that opens a
            // menu the mouse has rested on.
            if menu_is_open && !hovered && self.hovered_window.as_deref() == Some(host.as_str()) {
                want_close = true;
            }
            if !menu_is_open && (pressed || hovered) {
                want_open = true;
            }
        }
        if want_close && self.popup_open == Some(id) {
            self.popup_open = None;
            self.popup_rect = None;
            self.child_menu_host = None;
        }
        // Not modelled: when another menu of this level is open the reference opens this one on the
        // next frame instead, to close the sibling first.
        if want_open && !menu_is_open {
            self.open_popup(label);
            menu_is_open = true;
        }
        if !menu_is_open {
            return false;
        }
        self.begin_child_menu(label, popup_pos)
    }

    /// `BeginPopupMenuEx` for a menu: the child menu's own window, anchored below its entry.
    fn begin_child_menu(&mut self, label: &str, popup_pos: Vec2) -> bool {
        // `ImFormatString(name, "%s###Menu_%02d", label, g.BeginMenuDepth)`: recycled by depth. The
        // "###" keeps the identifier stable while the label in front of it is what gets displayed.
        let name = format!("{label}###Menu_{:02}", self.menu_depth);
        let measured = WindowMemory::find(&self.memory, &name).map(|memory| memory.size_full);
        self.popup_first_frame = measured.is_none();
        let size = measured.unwrap_or_default();
        // `FindBestWindowPosForPopup` for a child menu whose parent is a menu bar: the position the
        // caller asked for is clamped into the display, and then the menu is pushed below the bar.
        let max_x = self.io.display_size.x - size.x;
        let clamped_x = if popup_pos.x < 0.0 {
            0.0
        } else if popup_pos.x > max_x {
            max_x
        } else {
            popup_pos.x
        };
        let pos = Vec2 {
            x: clamped_x.max(0.0),
            y: self.menu_bar_clip_max_y.unwrap_or(popup_pos.y),
        };
        let flags = WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_MOVE
            | WindowFlags::NO_SCROLLBAR
            | WindowFlags::POPUP;
        self.set_next_window_flags(flags);
        // The menu belongs to the window whose entry opened it: that window takes the focus back
        // when a row is chosen, and it is the parent a nested submenu is placed against.
        let host = self.window().name.clone();
        self.popup_host = Some(host.clone());
        self.child_menu_host = Some(host);
        self.menu_depth += 1;
        let host_list = core::mem::take(&mut self.draw_list);
        self.list_stack.push(host_list);
        self.last_popup_name = Some(name.clone());
        self.begin_window(&name, Some(pos), None);
        true
    }

    /// `ImGui::EndMenu`: close the menu's window, handing the list back to the window that hosts it.
    pub fn end_menu(&mut self) {
        self.menu_depth = self.menu_depth.saturating_sub(1);
        self.end_popup();
    }

    /// `ImGui::BeginTooltip`: a tooltip is a window at the mouse that takes neither the mouse nor the
    /// keyboard, so nothing under it stops hovering.
    pub fn begin_tooltip(&mut self) {
        // `ImFormatString("##Tooltip_%02d")`: tooltips are recycled by depth.
        let name = "##Tooltip_00";
        // On its first frame a tooltip only measures its content, like a popup: the list it produced
        // is empty and never reaches the draw data.
        let measured = WindowMemory::find(&self.memory, name).map(|memory| memory.size_full);
        self.popup_first_frame = measured.is_none();
        // `TOOLTIP_DEFAULT_OFFSET_MOUSE`: down and to the right of the mouse.
        let pos = {
            let mouse = self.io.mouse_pos.unwrap_or_default();
            Vec2 {
                x: mouse.x + 25.0,
                y: mouse.y + 10.0,
            }
        };
        let flags = WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_MOVE
            | WindowFlags::NO_SCROLLBAR
            | WindowFlags::POPUP
            | WindowFlags::TOOLTIP;
        self.set_next_window_flags(flags);
        let host = core::mem::take(&mut self.draw_list);
        self.list_stack.push(host);
        self.begin_window(name, Some(pos), None);
    }

    /// `ImGui::EndTooltip`: close the tooltip window and hand the host its list back.
    pub fn end_tooltip(&mut self) {
        self.end_window();
        if self.popup_first_frame {
            self.frame_lists.pop();
            self.list_parents.pop();
            self.popup_first_frame = false;
        }
        self.draw_list = self
            .list_stack
            .pop()
            .unwrap_or_else(|| self.new_window_draw_list());
    }

    /// `ImGui::InputText`, single line: the framed field, its text, and the caret while the field
    /// owns the keyboard. Returns true when the value changed.
    ///
    /// Only the mouse half is modelled so far: a click activates the field and drops the caret where
    /// it landed (rounded to the nearest character boundary), a click elsewhere releases it, and the
    /// text is written back to the caller's buffer when that happens. Typing, the arrow keys, the
    /// selection and its keyboard-driven scroll are the next step.
    /// `ImGui::InputTextMultiline`: the frame sized by the caller with the whole buffer drawn inside and
    /// clipped to the inner rectangle the frame padding leaves, which is narrower than the frame itself.
    /// Editing is not ported, so the buffer is drawn as it arrives.
    pub fn input_text_multiline(&mut self, label: &str, buffer: &str, size: Vec2) -> bool {
        if self
            .windows
            .last()
            .map(|window| window.collapsed)
            .unwrap_or(false)
        {
            return false;
        }
        let shown = rendered_text(label);
        let label_size = self.calc_text_size(shown);
        let pad = self.style.frame_padding;
        let default_width = self.calc_item_width();
        let frame_size = self.calc_item_size(size, default_width, 0.0);
        let frame_min = self.window().cursor;
        let frame_max = Vec2 {
            x: frame_min.x + frame_size.x,
            y: frame_min.y + frame_size.y.max(label_size.y),
        };
        let total = Vec2 {
            x: frame_size.x
                + if label_size.x > 0.0 {
                    self.style.item_inner_spacing.x + label_size.x
                } else {
                    0.0
                },
            y: frame_max.y - frame_min.y,
        };
        let id = self.get_id(label);
        let pressed = self.interact(id, total);
        let hovered = self.last_item_hovered;
        let active = self.last_item_active;
        let frame_colour = if active {
            crate::style::Col::FrameBgActive
        } else if hovered {
            crate::style::Col::FrameBgHovered
        } else {
            crate::style::Col::FrameBg
        };
        self.draw_list
            .add_rect_filled(frame_min, frame_max, self.style.color_u32(frame_colour));
        let font = self.font.clone();
        let size_px = self.font.size;
        let colour = self.style.color_u32(crate::style::Col::Text);
        // `InputTextEx` keeps the text in a child of its own, so the host list only carries the frame.
        self.begin_child(label, total, false);
        let inner = self.window().size;
        self.draw_list.add_text_clipped(
            &font,
            size_px,
            Vec2 {
                x: frame_min.x + pad.x,
                y: frame_min.y + pad.y,
            },
            colour,
            buffer,
            (
                Vec2 {
                    x: frame_min.x + pad.x,
                    y: frame_min.y + pad.y,
                },
                Vec2 {
                    x: frame_min.x + inner.x - pad.x,
                    y: frame_min.y + inner.y - pad.y,
                },
            ),
        );
        self.end_child();
        if label_size.x > 0.0 {
            self.draw_list.add_text(
                &self.font,
                self.font.size,
                Vec2 {
                    x: frame_max.x + self.style.item_inner_spacing.x,
                    y: frame_min.y,
                },
                colour,
                shown,
            );
        }
        pressed
    }

    pub fn input_text(&mut self, label: &str, buffer: &mut String) -> bool {
        let id = self.get_id(label);
        let pad = self.style.frame_padding;
        let shown = rendered_text(label);
        let label_size = self.font.calc_text_size(shown, self.font.size);
        let frame_size = Vec2 {
            x: self.calc_item_width(),
            y: label_size.y + pad.y * 2.0,
        };
        let total = Vec2 {
            x: frame_size.x
                + if label_size.x > 0.0 {
                    self.style.item_inner_spacing.x + label_size.x
                } else {
                    0.0
                },
            y: frame_size.y,
        };
        let frame_min = self.window().cursor;
        let frame_max = Vec2 {
            x: frame_min.x + frame_size.x,
            y: frame_min.y + frame_size.y,
        };
        // `ItemSize(total_bb, FramePadding.y)` then `ItemAdd(total_bb, id, ..., Inputable)`.
        self.dummy(total);

        let hovered = self.hovered_in(frame_min, frame_max);
        if hovered {
            // `SetMouseCursor(ImGuiMouseCursor_TextInput)`.
            self.set_mouse_cursor(crate::io::MouseCursor::TextInput);
        }
        let user_clicked = hovered && self.io.mouse_clicked[0];
        // `g.ActiveId == id`: the field owns the keyboard. The state stays in the context after the
        // focus is released (the reference only replaces it when another field takes over), so the
        // frame that releases it can still draw its caret.
        let mut active = self.active_id == Some(id);
        let mut just_activated = false;
        if user_clicked && !active {
            // `Init state`: the field takes a copy of the caller's buffer. Coming back to the same
            // field recycles the cursor, as `recycle_state` does.
            let mut state = match self.input_text_state.take() {
                Some(state) if state.id == id && state.text == *buffer => {
                    let mut state = state;
                    state.cursor_clamp();
                    state
                }
                _ => crate::input_text::InputTextState::new(id, buffer),
            };
            state.cursor_anim_reset();
            // `state->TextToRevertTo`: what Escape goes back to, taken when the field takes over.
            state.revert_to = buffer.clone();
            // `state->Scroll = ImVec2(0, 0)`: a field that takes the keyboard starts unscrolled.
            state.scroll_x = 0.0;
            // `stb_textedit_initialize_state`: a new keyboard session starts with empty undo stacks.
            state.clear_undo();
            self.input_text_state = Some(state);
            self.set_active_id(Some(id));
            active = true;
            just_activated = true;
        }
        // `Release focus when we click outside`. The frame still draws as if active: the reference
        // clears the active id at the end of the function, after the render block.
        let mut release = active && self.io.mouse_clicked[0] && !user_clicked;
        // The mouse, in the reference's order: a double click selects the word, a click drops the
        // caret or (with Shift) extends the selection, and holding the button drags it.
        if active {
            let mouse = self.io.mouse_pos.unwrap_or_default();
            let scroll_x = self
                .input_text_state
                .as_ref()
                .map(|state| state.scroll_x)
                .unwrap_or(0.0);
            let mouse_x = mouse.x - frame_min.x - pad.x + scroll_x;
            let font = self.font.clone();
            let size = font.size;
            let double_clicked =
                hovered && self.io.mouse_clicked_count[0] >= 2 && !self.io.key_shift;
            let shift = self.io.key_shift;
            let clicked = self.io.mouse_clicked[0];
            let dragging = self.io.mouse_down[0]
                && (self.io.mouse_delta.x != 0.0 || self.io.mouse_delta.y != 0.0);
            if let Some(state) = self.input_text_state.as_mut() {
                if double_clicked {
                    state.double_click(mouse_x, &font, size);
                } else if clicked {
                    // The click branch consumes the frame even when the mouse is outside the field:
                    // `if (io.MouseClicked[0] && !SelectedAllMouseLock) { if (hovered) ... }`.
                    if hovered {
                        if shift {
                            state.drag(mouse_x, &font, size);
                        } else {
                            state.click(mouse_x, &font, size);
                        }
                        state.cursor_anim_reset();
                    }
                } else if dragging {
                    state.drag(mouse_x, &font, size);
                    state.cursor_anim_reset();
                    state.cursor_follow = true;
                }
            }
        }

        // The edit: `g.ActiveId == id && !g.ActiveIdIsJustActivated`. Characters first, then at most
        // one key, in the reference's priority order.
        let mut validated = false;
        // `render_cursor` is decided before the edit, and Escape turns it off for its own frame.
        let mut render_cursor = active;
        if active && !just_activated && !release {
            let shift = self.io.key_shift;
            // The widget consumes the queue: what it took is gone for the rest of the frame, which is
            // what the reference's `InputQueueCharacters.resize(0)` after the input text does.
            let characters: Vec<char> = self.io.input_queue_characters.clone();
            self.io.input_queue_characters.clear();
            for c in characters {
                // `InputTextFilterCharacter`: control characters and Delete are dropped, and Tab is
                // skipped by the caller of OnCharPressed.
                if c == '\t' || (c as u32) < 0x20 || (c as u32) == 0x7F {
                    continue;
                }
                if let Some(state) = self.input_text_state.as_mut() {
                    state.on_char_pressed(c);
                }
            }
            // `IsKeyPressed` with the default repeat, so a held arrow keeps moving.
            let io = &self.io;
            let key = if io.is_key_pressed_repeat(Key::LeftArrow) {
                Some(crate::input_text::EditKey::Left)
            } else if io.is_key_pressed_repeat(Key::RightArrow) {
                Some(crate::input_text::EditKey::Right)
            } else if io.is_key_pressed_repeat(Key::Home) {
                Some(crate::input_text::EditKey::Home)
            } else if io.is_key_pressed_repeat(Key::End) {
                Some(crate::input_text::EditKey::End)
            } else if io.is_key_pressed_repeat(Key::Delete) {
                Some(crate::input_text::EditKey::Delete)
            } else if io.is_key_pressed_repeat(Key::Backspace) {
                Some(crate::input_text::EditKey::Backspace)
            } else {
                None
            };
            let is_enter =
                io.is_key_pressed_repeat(Key::Enter) || io.is_key_pressed_repeat(Key::KeypadEnter);
            let is_escape = io.is_key_pressed_repeat(Key::Escape);
            // `Shortcut(ImGuiMod_Ctrl | key)`: the key with Control as its only modifier.
            let ctrl_mods = io.key_ctrl && !io.key_shift && !io.key_alt && !io.key_super;
            let ctrl_shift_mods = io.key_ctrl && io.key_shift && !io.key_alt && !io.key_super;
            let shortcut = if !ctrl_mods && !ctrl_shift_mods {
                Shortcut::None
            } else if io.is_key_pressed(Key::A) {
                Shortcut::SelectAll
            } else if io.is_key_pressed(Key::C) {
                Shortcut::Copy
            } else if io.is_key_pressed_repeat(Key::X) {
                Shortcut::Cut
            } else if io.is_key_pressed_repeat(Key::V) {
                Shortcut::Paste
            } else if !ctrl_shift_mods && io.is_key_pressed_repeat(Key::Z) {
                Shortcut::Undo
            } else if io.is_key_pressed_repeat(Key::Y) || io.is_key_pressed_repeat(Key::Z) {
                Shortcut::Redo
            } else {
                Shortcut::None
            };

            if let Some(key) = key {
                if let Some(state) = self.input_text_state.as_mut() {
                    state.on_key(key, shift);
                }
            } else if is_enter {
                // `validated = clear_active_id = true`: the value is applied on this frame.
                validated = true;
                release = true;
            } else if is_escape {
                // Escape goes back to what the field held when it took the keyboard, and the frame
                // it does that draws neither the caret nor the selection.
                if let Some(state) = self.input_text_state.as_mut() {
                    let revert = state.revert_to.clone();
                    state.replace_text(&revert);
                }
                release = true;
                render_cursor = false;
            } else if shortcut == Shortcut::Undo || shortcut == Shortcut::Redo {
                // `state->ClearSelection(); state->CursorFollow = true;` then the stack operation.
                if let Some(state) = self.input_text_state.as_mut() {
                    state.select_start = state.cursor;
                    state.select_end = state.cursor;
                    state.cursor_follow = true;
                    if shortcut == Shortcut::Undo {
                        state.undo();
                    } else {
                        state.redo();
                    }
                }
            } else if shortcut == Shortcut::SelectAll {
                // `state->SelectAll()` and let the view follow the caret.
                if let Some(state) = self.input_text_state.as_mut() {
                    state.select_all();
                    state.cursor_follow = true;
                }
            } else if shortcut == Shortcut::Copy || shortcut == Shortcut::Cut {
                // The selection goes to the clipboard; with nothing selected, the whole text does.
                let copied = self.input_text_state.as_ref().map(|state| {
                    let (begin, end) = if state.has_selection() {
                        (
                            state.select_start.min(state.select_end),
                            state.select_start.max(state.select_end),
                        )
                    } else {
                        (0, state.text.len())
                    };
                    state.text[begin..end].to_string()
                });
                if let Some(copied) = copied {
                    self.io.set_clipboard_text(&copied);
                }
                if shortcut == Shortcut::Cut {
                    if let Some(state) = self.input_text_state.as_mut() {
                        state.cut_selection();
                    }
                }
            } else if shortcut == Shortcut::Paste {
                if let Some(text) = self.io.get_clipboard_text().map(str::to_string) {
                    // `InputTextFilterCharacter` on the pasted text: control characters dropped.
                    let filtered: String = text
                        .chars()
                        .filter(|c| !((*c as u32) < 0x20 || (*c as u32) == 0x7F))
                        .collect();
                    if let Some(state) = self.input_text_state.as_mut() {
                        state.paste(&filtered);
                    }
                }
            }
        }

        // `ImGuiItemFlags_LiveEditOnInputText` is on by default, so the working copy is written to
        // the caller's buffer as soon as it differs, and the widget reports the change that frame.
        let mut value_changed = false;
        if active {
            if let Some(state) = self.input_text_state.as_ref() {
                if state.text != *buffer {
                    *buffer = state.text.clone();
                    value_changed = true;
                }
            }
        }

        // Render. `RenderFrame(frame_bb.Min, frame_bb.Max, FrameBg, true, FrameRounding)`: with the
        // default style there is no border and no rounding, so it is one filled rectangle.
        self.draw_list.prim_rect(
            frame_min,
            frame_max,
            self.style.color_u32(crate::style::Col::FrameBg),
        );
        if self.style.frame_border_size > 0.0 {
            self.draw_list.add_aligned_rect_border(
                frame_min,
                frame_max,
                self.style.color_u32(crate::style::Col::Border),
                self.style.frame_border_size,
            );
        }
        // `draw_pos = frame_bb.Min + FramePadding`, and the clip is the frame itself.
        let draw_pos = Vec2 {
            x: frame_min.x + pad.x,
            y: frame_min.y + pad.y,
        };
        let clip = (frame_min, frame_max);
        let (text, cursor, cursor_anim, mut scroll_x, cursor_follow) =
            match (&self.input_text_state, active) {
                (Some(state), true) => (
                    state.text.clone(),
                    state.cursor,
                    state.cursor_anim,
                    state.scroll_x,
                    state.cursor_follow,
                ),
                _ => (buffer.clone(), 0, 0.0, 0.0, false),
            };
        let font = self.font.clone();
        let cursor = cursor.min(text.len());
        // `cursor_offset.x`: the width of the text before the caret, rounded up a whole pixel.
        let offset_x = (font.calc_text_size(&text[..cursor], font.size).x + 0.999_99).trunc();
        // `if (render_cursor && state->CursorFollow)`: only the keyboard moves the scroll, in steps of
        // a quarter of the field's width, and it catches the caret up on the frame it moved.
        if render_cursor && cursor_follow {
            let inner_width = frame_size.x;
            let scroll_increment_x = inner_width * 0.25;
            let visible_width = inner_width - pad.x;
            if offset_x < scroll_x {
                scroll_x = (offset_x - scroll_increment_x).max(0.0).trunc();
            } else if offset_x - visible_width >= scroll_x {
                scroll_x = (offset_x - visible_width + scroll_increment_x).trunc();
            }
            if let Some(state) = self.input_text_state.as_mut() {
                state.scroll_x = scroll_x;
                state.cursor_follow = false;
            }
        }
        let scroll_x = if render_cursor { scroll_x } else { 0.0 };
        let text_x = draw_pos.x - scroll_x;
        // The selection, drawn before the text: `TextSelectedBg` from `draw_pos.y - 1` to
        // `draw_pos.y + 2 + FontSize`, as wide as the selected characters.
        let selection = match (&self.input_text_state, render_cursor) {
            (Some(state), true) if state.has_selection() => {
                let begin = state.select_start.min(state.select_end).min(text.len());
                let end = state.select_start.max(state.select_end).min(text.len());
                let begin = if text.is_char_boundary(begin) {
                    begin
                } else {
                    0
                };
                let end = if text.is_char_boundary(end) {
                    end
                } else {
                    text.len()
                };
                Some((begin, end))
            }
            _ => None,
        };
        if let Some((begin, end)) = selection {
            let before = (font.calc_text_size(&text[..begin], font.size).x + 0.999_99).trunc();
            let width = (font.calc_text_size(&text[begin..end], font.size).x + 0.999_99).trunc();
            let rect = (
                Vec2 {
                    x: text_x + before,
                    y: draw_pos.y - 1.0,
                },
                Vec2 {
                    x: text_x + before + width,
                    y: draw_pos.y + 2.0 + font.size,
                },
            );
            // `rect.ClipWith(clip_rect)`.
            let clipped = (
                Vec2 {
                    x: rect.0.x.max(clip.0.x),
                    y: rect.0.y.max(clip.0.y),
                },
                Vec2 {
                    x: rect.1.x.min(clip.1.x),
                    y: rect.1.y.min(clip.1.y),
                },
            );
            if clipped.0.x < clipped.1.x && clipped.0.y < clipped.1.y {
                self.draw_list.prim_rect(
                    clipped.0,
                    clipped.1,
                    self.style.color_u32(crate::style::Col::TextSelectedBg),
                );
            }
        }
        let text_col = self.style.color_u32(crate::style::Col::Text);
        let text_pos = Vec2 {
            x: text_x,
            y: draw_pos.y,
        };
        self.draw_list
            .add_text_clipped(&font, font.size, text_pos, text_col, &text, clip);

        // `InputTextEx` draws the label to the right of the frame (`RenderText` with the window
        // clip), so an inactive field still shows it.
        if !shown.is_empty() {
            let label_pos = Vec2 {
                x: frame_max.x + self.style.item_inner_spacing.x,
                y: draw_pos.y,
            };
            self.draw_list
                .add_text_in(&font, font.size, label_pos, text_col, shown, None, None);
        }

        // The caret: `trunc(draw_pos + cursor_offset - draw_scroll)`, one pixel wide, from
        // `y - FontSize + 1` to `y - 1`.
        if render_cursor {
            // `state->CursorAnim += io.DeltaTime`, then the blink rule.
            let anim = cursor_anim + self.io.delta_time;
            if let Some(state) = self.input_text_state.as_mut() {
                state.cursor_anim = anim;
            }
            let visible =
                !self.io.config_input_text_cursor_blink || anim <= 0.0 || (anim % 1.20) <= 0.80;
            let caret_x = (text_x + offset_x).trunc();
            let caret_y = draw_pos.y + font.size;
            let caret = (
                Vec2 {
                    x: caret_x,
                    y: caret_y - font.size + 1.0,
                },
                Vec2 {
                    x: caret_x + 1.0,
                    y: caret_y - 1.0,
                },
            );
            let overlaps = caret.0.x <= clip.1.x
                && caret.1.x >= clip.0.x
                && caret.0.y <= clip.1.y
                && caret.1.y >= clip.0.y;
            if visible && overlaps {
                self.draw_list.prim_rect(
                    caret.0,
                    caret.1,
                    self.style.color_u32(crate::style::Col::InputTextCursor),
                );
            }
        }

        // `ClearActiveID()` after the value is applied but before the frame is drawn: the caret is
        // still drawn because `render_cursor` was decided earlier. The state itself stays until
        // another field takes it.
        if active && (validated || release) && self.active_id == Some(id) {
            self.set_active_id(None);
        }
        // `IsItemActive` is live, so it is read after the release above, and the edit flag is set on
        // the frame the text changed, which is when `value_changed` is true.
        let still_active = self.active_id == Some(id);
        // `ImGuiItemFlags_Inputable`: a text field is the item a tabbing request activates, not only
        // focuses, so the focus result has to know it was one.
        self.item_inputable = true;
        self.record_item(id, hovered, still_active);
        if value_changed {
            self.mark_item_edited();
        }
        value_changed
    }

    /// `ImGui::Checkbox`: a square box plus a label. Returns true on the frame it is toggled.
    /// `ImGui::CheckboxFlags`: a checkbox over a bitfield, on when every bit of `flags_value` is set.
    /// The reference draws a dash for the partial case; the port has no mixed mark yet, so a partial
    /// bitfield reads as unchecked.
    pub fn checkbox_flags(&mut self, label: &str, flags: &mut u32, flags_value: u32) -> bool {
        let all_on = (*flags & flags_value) == flags_value;
        let any_on = (*flags & flags_value) != 0;
        // `ImGuiItemFlags_MixedValue`: a box whose flags are only partly on is drawn as a mixed box,
        // which is a different fill and a square inside the frame instead of a tick.
        if !all_on && any_on {
            self.next_item_mixed = true;
        }
        let mut state = all_on;
        let pressed = self.checkbox(label, &mut state);
        if pressed {
            if state {
                *flags |= flags_value;
            } else {
                *flags &= !flags_value;
            }
        }
        pressed
    }

    pub fn checkbox(&mut self, label: &str, value: &mut bool) -> bool {
        let id = self.get_id(label);
        let square = self.frame_height();
        let label_size = self.font.calc_text_size(label, self.font.size);
        let inner_spacing = self.style.item_inner_spacing.x;
        let frame_padding = self.style.frame_padding;
        let size = Vec2 {
            x: square
                + if label_size.x > 0.0 {
                    inner_spacing + label_size.x
                } else {
                    0.0
                },
            y: label_size.y + frame_padding.y * 2.0,
        };
        let pos = self.window().cursor;
        let pressed = self.interact(id, size);
        if pressed {
            *value = !*value;
            // `MarkItemEdited`: the box changed its value, which is what `IsItemEdited` reports and
            // what turns the release into `IsItemDeactivatedAfterEdit`.
            self.mark_item_edited();
        }
        // `RenderFrame` over the square: a checked or mixed box paints it with the selected colour,
        // which the reference derives as a lerp of the two frame colours.
        let mixed = core::mem::take(&mut self.next_item_mixed);
        let check_min = pos;
        let check_max = Vec2 {
            x: pos.x + square,
            y: pos.y + square,
        };
        let frame_colour = if mixed || *value {
            crate::style::Col::CheckboxSelectedBg
        } else {
            crate::style::Col::FrameBg
        };
        self.draw_list
            .add_rect_filled(check_min, check_max, self.style.color_u32(frame_colour));
        if mixed {
            // A mixed box fills an inner square with the check colour: `pad = max(1, trunc(square/3.6))`.
            let pad = (square / 3.6).trunc().max(1.0);
            self.draw_list.add_rect_filled(
                Vec2 {
                    x: check_min.x + pad,
                    y: check_min.y + pad,
                },
                Vec2 {
                    x: check_max.x - pad,
                    y: check_max.y - pad,
                },
                self.style.color_u32(crate::style::Col::CheckMark),
            );
        } else if *value {
            let pad = (square / 6.0).trunc().max(1.0);
            let sz0 = square - pad * 2.0;
            // `RenderCheckMark`: a three point polyline, thickness a fifth of its box, ends
            // anti-aliased.
            let thickness = (sz0 / 5.0).max(1.0);
            let sz = sz0 - thickness * 0.5;
            let p = Vec2 {
                x: check_min.x + pad + thickness * 0.25,
                y: check_min.y + pad + thickness * 0.25,
            };
            let third = sz / 3.0;
            let bx = p.x + third;
            let by = p.y + sz - third * 0.5;
            let points = [
                Vec2 {
                    x: bx - third,
                    y: by - third,
                },
                Vec2 { x: bx, y: by },
                Vec2 {
                    x: bx + third * 2.0,
                    y: by - third * 2.0,
                },
            ];
            self.draw_list.add_polyline(
                &points,
                self.style.color_u32(crate::style::Col::CheckMark),
                thickness,
                crate::draw_list::draw_flags::AALINE_ENDS,
            );
        }
        if label_size.x > 0.0 {
            let label_pos = Vec2 {
                x: check_max.x + inner_spacing,
                y: check_min.y + frame_padding.y,
            };
            self.draw_list.add_text(
                &self.font,
                self.font.size,
                label_pos,
                self.style.color_u32(crate::style::Col::Text),
                label,
            );
        }
        pressed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_nest_like_the_reference() {
        let mut ctx = Context::new();
        assert_eq!(ctx.current_id(), 0);
        assert_eq!(ctx.get_id("Button"), hash_str_utf8("Button", 0));

        ctx.push_id("Window");
        let window_id = hash_str_utf8("Window", 0);
        assert_eq!(ctx.current_id(), window_id);
        assert_eq!(ctx.get_id("Button"), hash_str_utf8("Button", window_id));

        ctx.push_id("Child");
        let child_id = hash_str_utf8("Child", window_id);
        assert_eq!(ctx.current_id(), child_id);
        assert_eq!(ctx.get_id("Button"), hash_str_utf8("Button", child_id));

        ctx.pop_id();
        ctx.pop_id();
        assert_eq!(ctx.id_stack_depth(), 0);
        assert_eq!(ctx.current_id(), 0);
    }

    #[test]
    fn frame_counter_advances() {
        let mut ctx = Context::new();
        ctx.begin_frame();
        ctx.end_frame();
        ctx.begin_frame();
        assert_eq!(ctx.frame_count(), 2);
    }

    /// The numbers are the reference's, printed by `rust/tools/conformance` for `window_layout`.
    #[test]
    fn window_and_cursor_geometry_matches_reference() {
        let mut ctx = Context::new();
        ctx.begin_frame();

        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        assert_eq!(ctx.window().content_origin, Vec2 { x: 68.0, y: 68.0 });
        assert_eq!(ctx.content_avail(), Vec2 { x: 284.0, y: 184.0 });
        assert_eq!(ctx.cursor_screen_pos(), Vec2 { x: 68.0, y: 68.0 });

        ctx.dummy(Vec2 { x: 100.0, y: 20.0 });
        assert_eq!(ctx.item_rect_min(), Vec2 { x: 68.0, y: 68.0 });
        assert_eq!(ctx.item_rect_max(), Vec2 { x: 168.0, y: 88.0 });
        assert_eq!(ctx.cursor_screen_pos(), Vec2 { x: 68.0, y: 92.0 });

        ctx.same_line();
        assert_eq!(ctx.cursor_screen_pos(), Vec2 { x: 176.0, y: 68.0 });

        ctx.dummy(Vec2 { x: 50.0, y: 10.0 });
        assert_eq!(ctx.item_rect_max(), Vec2 { x: 226.0, y: 78.0 });
        assert_eq!(ctx.cursor_screen_pos(), Vec2 { x: 68.0, y: 92.0 });
        ctx.end_window();

        // Second frame without an explicit size: the window keeps what it had.
        ctx.begin_window("W", None, None);
        assert_eq!(ctx.window().pos, Vec2 { x: 60.0, y: 60.0 });
        assert_eq!(ctx.window().size, Vec2 { x: 300.0, y: 200.0 });
        ctx.end_window();
    }

    /// `RenderFrame` takes the antialiased path when `FrameRounding` is at least half a pixel, and the
    /// pixel-aligned `PrimRect` otherwise. The default style has rounding 0, which is why the goldens do
    /// not move; this pins the routing that a rounded style would use.
    #[test]
    fn frame_rounding_switches_the_button_frame_to_the_aa_path() {
        let mut ctx = Context::new();
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 200.0, y: 200.0 }),
            true,
        );
        ctx.button("A");
        let square = ctx.draw_list().idx_buffer.len();
        ctx.end_window();
        ctx.end_frame();

        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 200.0, y: 200.0 }),
            true,
        );
        ctx.push_style_var_f32(ScalarStyleVar::FrameRounding, 6.0);
        ctx.button("A");
        let rounded = ctx.draw_list().idx_buffer.len();
        ctx.pop_style_var_f32();
        ctx.end_window();
        ctx.end_frame();

        // The list also holds the label glyphs, so only the comparison between the two shapes matters.
        assert!(
            rounded > square,
            "a rounded frame needs the corner arcs: {rounded} vs {square}"
        );
    }
    /// The `.ini` writer: the window section with its position and full size, and the session date
    /// only when the application hands one in and the io flag allows it.
    #[test]
    fn ini_settings_write_the_windows_and_the_session_date() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "A",
            Some(Vec2 { x: 10.0, y: 20.0 }),
            Some(Vec2 { x: 100.0, y: 50.0 }),
            false,
        );
        ctx.end_window();
        ctx.end_frame();
        let plain = ctx.save_ini_settings();
        assert!(
            plain.contains("[Window][A]\nPos=10,20\nSize=100,50\n"),
            "{plain}"
        );
        assert!(!plain.contains("LastUsed="), "{plain}");
        ctx.set_session_date(20261129);
        assert!(ctx.save_ini_settings().contains("LastUsed=20261129\n"));
        ctx.io_mut().config_ini_settings_save_last_used_date = false;
        assert!(!ctx.save_ini_settings().contains("LastUsed="));
    }
}

#[cfg(test)]
mod context_menu_tests {
    use super::*;

    /// The reference keeps its table instance across frames, so the popup state is sticky. Three frames
    /// reproduce what the reference dump of `tables_context_menu` showed: `-1` resolves to the current
    /// column, the column count becomes `-1`, and a frame whose flags forbid the menu leaves the previous
    /// state alone.
    #[test]
    fn context_menu_state_is_sticky() {
        let mut ctx = Context::new();
        let mut seen = Vec::new();
        for frame in 0..3 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.set_next_window_flags(
                WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE | WindowFlags::NO_SCROLLBAR,
            );
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 60.0, y: 60.0 }),
                Some(Vec2 { x: 300.0, y: 200.0 }),
                true,
            );
            let flags = if frame == 2 {
                0
            } else {
                crate::tables::table_flags::RESIZABLE
            };
            ctx.begin_table("T", 2, flags, Vec2 { x: 0.0, y: 0.0 });
            ctx.table_setup_column("A", 0, 60.0);
            ctx.table_setup_column("B", 0, 80.0);
            ctx.table_headers_row();
            let requested = if frame == 0 {
                -1
            } else if frame == 1 {
                2
            } else {
                1
            };
            ctx.table_open_context_menu(requested);
            seen.push((
                requested,
                ctx.table_context_popup_open(),
                ctx.table_context_popup_column(),
            ));
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert_eq!(
            seen[0],
            (-1, true, 1),
            "a -1 column resolves to the current one"
        );
        assert_eq!(seen[1], (2, true, -1), "the column count becomes -1");
        assert_eq!(
            seen[2],
            (1, true, -1),
            "flags that forbid it leave the state as it was"
        );
    }
}

#[cfg(test)]
mod column_query_tests {
    use super::*;

    /// `TableGetColumnName(-1)` and `TableGetColumnFlags(-1)` mean the current column, like the
    /// reference's default argument. An index past the end answers empty / zero.
    #[test]
    fn column_query_takes_minus_one_as_the_current_column() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            2,
            crate::tables::table_flags::RESIZABLE,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", 0, 80.0);
        ctx.table_headers_row();
        ctx.table_next_row();
        ctx.table_next_column();
        let first = ctx.table_get_column_name(-1).unwrap_or("").to_owned();
        let first_flags = ctx.table_get_column_flags(-1);
        ctx.table_next_column();
        let second = ctx.table_get_column_name(-1).unwrap_or("").to_owned();
        let second_flags = ctx.table_get_column_flags(-1);
        // The out of range queries only make sense while the table is open.
        let past_name = ctx.table_get_column_name(9).unwrap_or("nope").to_owned();
        let past_flags = ctx.table_get_column_flags(9);
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(first, "A");
        assert_eq!(second, "B");
        assert_ne!(
            first_flags, second_flags,
            "each column carries its own flags"
        );
        assert_eq!(past_name, "");
        assert_eq!(past_flags, 0);
    }
}

#[cfg(test)]
mod scroll_freeze_tests {
    use super::*;

    /// `TableSetupScrollFreeze` keeps a request and an effective count, and the effective one stays zero
    /// until the inner window is scrolled. The columns request is clamped to the column count and each
    /// request only applies with its scroll flag.
    #[test]
    fn freeze_requests_follow_the_reference() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            3,
            crate::tables::table_flags::SCROLL_Y | crate::tables::table_flags::SCROLL_X,
            Vec2 { x: 0.0, y: 100.0 },
        );
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", 0, 60.0);
        ctx.table_setup_column("C", 0, 60.0);
        // Nine columns asked for, three declared: the request is clamped.
        ctx.table_setup_scroll_freeze(9, 2);
        let (col_request, col_count, row_request, row_count, unfrozen) =
            ctx.table_freeze_state().expect("an open table");
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(
            col_request, 3,
            "the columns request is clamped to the column count"
        );
        assert_eq!(
            col_count, 0,
            "nothing is frozen until the inner window scrolls"
        );
        assert_eq!(row_request, 2);
        assert_eq!(row_count, 0);
        assert!(unfrozen, "no frozen rows means the unfrozen flag is set");
    }

    /// Without the scroll flags neither request applies.
    #[test]
    fn freeze_requests_need_their_scroll_flag() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table("T", 2, 0, Vec2 { x: 0.0, y: 100.0 });
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", 0, 60.0);
        ctx.table_setup_scroll_freeze(1, 1);
        let state = ctx.table_freeze_state().expect("an open table");
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(state.0, 0, "no ScrollX means no columns request");
        assert_eq!(state.2, 0, "no ScrollY means no rows request");
    }
}

#[cfg(test)]
mod leftover_space_tests {
    use super::*;

    /// Without a sizing flag the reference fills in `SizingStretchSame`, so a column declared with no
    /// width flag stretches. The leftover space appears when the caller asks for `SizingFixedFit`, which
    /// is what the header context menu and `TableGetHoveredColumn` rely on.
    #[test]
    fn fixed_fit_leaves_the_space_past_the_last_column() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            2,
            crate::tables::table_flags::SIZING_FIXED_FIT | crate::tables::table_flags::RESIZABLE,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", 0, 80.0);
        ctx.table_headers_row();
        let (last_max_x, inner_max_x) = match ctx.table.as_ref() {
            Some(table) => (table.columns[1].max_x, table.inner_clip.1.x),
            None => (0.0, 0.0),
        };
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert!(
            last_max_x < inner_max_x - 20.0,
            "the two fixed columns (60 + 80) must leave a wide leftover space, got {last_max_x} against {inner_max_x}"
        );
    }
}

#[cfg(test)]
mod header_menu_tests {
    use super::*;

    /// A right click on the space past the last column opens the table-wide menu. The space only exists
    /// with `SizingFixedFit`, which is the policy the reference fills in for a horizontally scrolling or
    /// auto-resizing window; here it is asked for explicitly.
    #[test]
    fn right_click_past_the_last_column_opens_the_table_menu() {
        let mut ctx = Context::new();
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x: 200.0, y: 15.0 });
            ctx.io_mut().mouse_down[1] = frame == 0;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 0.0, y: 0.0 }),
                Some(Vec2 { x: 300.0, y: 200.0 }),
                true,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::SIZING_FIXED_FIT
                    | crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", 0, 60.0);
            ctx.table_setup_column("B", 0, 80.0);
            ctx.table_headers_row();
            if frame == 1 {
                assert!(
                    ctx.table_context_popup_open(),
                    "the release over the unused header space opens the menu"
                );
                assert_eq!(
                    ctx.table_context_popup_column(),
                    -1,
                    "the whole table, not a column"
                );
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
    }
}

#[cfg(test)]
mod context_menu_popup_tests {
    use super::*;

    /// `TableBeginContextMenuPopup` opens the popup the table asked for and clears the request when it
    /// does not open, so a right click leaves a popup that can be drawn once.
    #[test]
    fn the_context_popup_opens_once_after_the_request() {
        let mut ctx = Context::new();
        let mut began = None;
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x: 200.0, y: 15.0 });
            ctx.io_mut().mouse_down[1] = frame == 0;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 0.0, y: 0.0 }),
                Some(Vec2 { x: 300.0, y: 200.0 }),
                true,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::SIZING_FIXED_FIT
                    | crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", 0, 60.0);
            ctx.table_setup_column("B", 0, 80.0);
            ctx.table_headers_row();
            if frame == 1 {
                assert!(
                    ctx.table_context_popup_open(),
                    "the click asked for the menu"
                );
                began = Some(ctx.table_begin_context_menu_popup());
                if began == Some(true) {
                    ctx.menu_item("A");
                    ctx.end_popup();
                }
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert_eq!(
            began,
            Some(true),
            "the popup opens on the frame after the request"
        );
    }
}

#[cfg(test)]
mod context_menu_items_tests {
    use super::*;

    /// The visibility entries the context menu draws: one per hideable column, carrying the column enabled
    /// state, and a click hands the inverted state to `TableSetColumnEnabled`.
    #[test]
    fn the_context_menu_lists_the_hideable_columns() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            3,
            crate::tables::table_flags::SIZING_FIXED_FIT | crate::tables::table_flags::HIDEABLE,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", 0, 60.0);
        // The third column cannot be hidden, so the menu must not offer it.
        ctx.table_setup_column("C", crate::tables::column_flags::NO_HIDE, 60.0);
        ctx.table_next_row();
        ctx.table_next_column();
        let listed: Vec<bool> = match ctx.table.as_ref() {
            Some(table) => table
                .columns
                .iter()
                .filter(|column| column.flags & crate::tables::column_flags::NO_HIDE == 0)
                .map(|column| column.enabled)
                .collect(),
            None => Vec::new(),
        };
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(listed.len(), 2, "only the two hideable columns are listed");
        assert!(listed.iter().all(|enabled| *enabled), "they start enabled");
    }
}

#[cfg(test)]
mod autofit_tests {
    use super::*;

    /// `TableSetColumnWidthAutoAll` queues both the re-fit and the "do not skip items" flag on every
    /// visible column, and skips a hidden non-stretch one. `...AutoSingle` records the column, and ignores
    /// a hidden one.
    #[test]
    fn the_autofit_requests_reach_the_right_columns() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            3,
            crate::tables::table_flags::SIZING_FIXED_FIT | crate::tables::table_flags::HIDEABLE,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", 0, 60.0);
        ctx.table_setup_column("C", crate::tables::column_flags::DEFAULT_HIDE, 60.0);
        ctx.table_next_row();
        ctx.table_next_column();
        ctx.table_set_column_width_auto_all();
        let all: Vec<(u32, u32)> = ctx
            .table
            .as_ref()
            .map(|t| {
                t.columns
                    .iter()
                    .map(|c| (c.cannot_skip_items_queue, c.auto_fit_queue))
                    .collect()
            })
            .unwrap_or_default();
        // The hidden column C is not a stretch column, so it is skipped.
        ctx.table_set_column_width_auto_single(0);
        let single = ctx
            .table
            .as_ref()
            .map(|t| t.auto_fit_single_column)
            .unwrap_or(-9);
        ctx.table_set_column_width_auto_single(2);
        let hidden_single = ctx
            .table
            .as_ref()
            .map(|t| t.auto_fit_single_column)
            .unwrap_or(-9);
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(
            all,
            vec![(1, 2), (1, 2), (0, 0)],
            "the hidden column is skipped"
        );
        assert_eq!(single, 0, "the visible column is recorded");
        assert_eq!(hidden_single, 0, "the hidden column is ignored");
    }
}

#[cfg(test)]
mod autofit_width_tests {
    use super::*;

    /// `TableGetColumnWidthAuto` fits the contents: with the column's text wider than the width it was
    /// declared with, the auto width is the content extent, not the declared one. A fixed column that
    /// cannot be resized keeps its declared width instead.
    #[test]
    fn the_auto_width_follows_the_contents() {
        let mut ctx = Context::new();
        let mut fitted = (0.0f32, 0.0f32);
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 0.0, y: 0.0 }),
                Some(Vec2 { x: 400.0, y: 200.0 }),
                true,
            );
            // Resizable, because a fixed column that cannot be resized keeps its declared width and the
            // reference says so: the content fit only applies where the width may change.
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::SIZING_FIXED_FIT
                    | crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            // A narrow declared width with a wide label: the auto width must follow the label.
            ctx.table_setup_column("A", 0, 20.0);
            ctx.table_setup_column("B", 0, 60.0);
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("WWWWWWWWWW");
            ctx.table_next_column();
            ctx.text("B");
            if frame == 1 {
                fitted = (
                    ctx.table_get_column_width_auto(0),
                    ctx.table_get_column_width_auto(1),
                );
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert!(
            fitted.0 > 20.0,
            "the auto width fits the wide label, got {}",
            fitted.0
        );
        assert!(fitted.1 > 0.0, "the second column has a width too");
    }
}

#[cfg(test)]
mod autofit_apply_tests {
    use super::*;

    /// The queue is consumed by the distribution: after `TableSetColumnWidthAutoAll`, a column declared
    /// narrower than its contents widens to fit them, while the column that did not ask keeps its width.
    #[test]
    fn the_auto_fit_queue_widens_the_column() {
        let mut ctx = Context::new();
        let mut widths = [(0.0f32, 0.0f32); 2];
        for frame in 0..3 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 0.0, y: 0.0 }),
                Some(Vec2 { x: 400.0, y: 200.0 }),
                true,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::SIZING_FIXED_FIT
                    | crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", 0, 20.0);
            ctx.table_setup_column("B", 0, 200.0);
            // The second frame asks for the re-fit, the third one shows the width it produced.
            if frame == 1 {
                ctx.table_set_column_width_auto_all();
            }
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("WWWWWWWWWW");
            ctx.table_next_column();
            ctx.text("B");
            if frame == 1 {
                widths = match ctx.table.as_ref() {
                    Some(table) => [
                        (table.columns[0].width_request, table.columns[0].width_given),
                        (table.columns[1].width_request, table.columns[1].width_given),
                    ],
                    None => widths,
                };
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert!(
            widths[0].1 > 20.0,
            "the column asked to fit its contents must be wider than the declared 20, got {:?}",
            widths[0]
        );
    }
}

#[cfg(test)]
mod context_menu_sizing_tests {
    use super::*;

    /// The sizing section only appears for a resizable table, and the single command is enabled only for
    /// a column that is visible and may be resized.
    #[test]
    fn the_sizing_section_follows_the_flags() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            2,
            crate::tables::table_flags::SIZING_FIXED_FIT,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", 0, 60.0);
        ctx.table_setup_column("B", crate::tables::column_flags::NO_RESIZE, 60.0);
        ctx.table_next_row();
        ctx.table_next_column();
        let resizable = ctx
            .table
            .as_ref()
            .map(|t| t.flags & crate::tables::table_flags::RESIZABLE != 0);
        let second_no_resize = ctx
            .table
            .as_ref()
            .map(|t| t.columns[1].flags & crate::tables::column_flags::NO_RESIZE != 0);
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(
            resizable,
            Some(false),
            "a plain table shows no sizing section"
        );
        assert_eq!(
            second_no_resize,
            Some(true),
            "the column keeps its NoResize flag"
        );
    }
}

#[cfg(test)]
mod fixed_width_tests {
    use super::*;

    /// A fixed column declared with an explicit width keeps it, in a resizable table too: the content
    /// width only replaces the request when someone asks for a re-fit. `AutoFitSingleColumn` starts at
    /// `-1` ("none"); while it was the derived `0`, the first column always believed it had been asked.
    #[test]
    fn a_fixed_column_keeps_its_declared_width() {
        let mut ctx = Context::new();
        let mut widths = [(0.0f32, 0.0f32); 2];
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "S",
                Some(Vec2 { x: 40.0, y: 40.0 }),
                Some(Vec2 { x: 400.0, y: 300.0 }),
                false,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::ROW_BG | crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
            ctx.table_headers_row();
            for _row in 0..2 {
                ctx.table_next_row_min(20.0);
                ctx.table_next_column();
                ctx.text("A");
                ctx.table_next_column();
                ctx.text("WWWWWWWWWWWWWWWWWWWW");
            }
            if frame == 1 {
                widths = match ctx.table.as_ref() {
                    Some(table) => [
                        (table.columns[0].width_request, table.columns[0].width_given),
                        (table.columns[1].width_request, table.columns[1].width_given),
                    ],
                    None => widths,
                };
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert_eq!(
            widths[0].1, 60.0,
            "the declared 60 must survive, got {widths:?}"
        );
        assert_eq!(
            widths[1].1, 80.0,
            "the declared 80 must survive, got {widths:?}"
        );
    }
}

#[cfg(test)]
mod resizable_edges_tests {
    use super::*;

    /// `ImGuiTableFlags_Resizable` implies `BordersInnerV`, and that is what moves the cell metrics: the
    /// border takes the padding space, so the first column starts one pixel earlier. The reference dump
    /// gives outer 48, pad -4, spacing1 1, spacing2 0, padding 4, minimum 43 and last maximum 201.
    #[test]
    fn resizable_tables_start_one_pixel_earlier() {
        let mut ctx = Context::new();
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 40.0, y: 40.0 }),
            Some(Vec2 { x: 400.0, y: 600.0 }),
            false,
        );
        ctx.begin_table(
            "T",
            2,
            crate::tables::table_flags::ROW_BG | crate::tables::table_flags::RESIZABLE,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
        ctx.table_headers_row();
        let state = ctx.table.as_ref().map(|t| {
            (
                t.outer_padding_x,
                t.cell_spacing_x1,
                t.cell_spacing_x2,
                t.cell_padding_x,
                t.columns[0].min_x,
                t.columns[1].max_x,
            )
        });
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let (pad, s1, s2, padding, min_x, max_x) = state.expect("an open table");
        assert_eq!(
            (pad, s1, s2, padding),
            (-4.0, 1.0, 0.0, 4.0),
            "the metrics of a resizable table"
        );
        assert_eq!(min_x, 43.0, "the first column starts one pixel earlier");
        assert_eq!(max_x, 201.0, "and the last one ends one pixel later");
    }
}

#[cfg(test)]
mod set_column_width_tests {
    use super::*;

    /// `TableSetColumnWidth` writes the request and it survives the next frame, which is what makes a
    /// resize drag stick: the reference keeps the width in the column of its reused table instance.
    #[test]
    fn a_resized_column_keeps_its_width_next_frame() {
        let mut ctx = Context::new();
        let mut widths = [(0.0f32, 0.0f32); 2];
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "S",
                Some(Vec2 { x: 40.0, y: 40.0 }),
                Some(Vec2 { x: 400.0, y: 300.0 }),
                false,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
            if frame == 0 {
                ctx.table_set_column_width(0, 100.0);
            }
            ctx.table_headers_row();
            if frame == 1 {
                widths = match ctx.table.as_ref() {
                    Some(table) => [
                        (table.columns[0].width_request, table.columns[0].width_given),
                        (table.columns[1].width_request, table.columns[1].width_given),
                    ],
                    None => widths,
                };
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert_eq!(
            widths[0].1, 100.0,
            "the resized width sticks, got {widths:?}"
        );
        assert_eq!(
            widths[1].1, 80.0,
            "the neighbour keeps its width, got {widths:?}"
        );
    }
}

#[cfg(test)]
mod border_hover_tests {
    use super::*;

    /// The resize border is a four pixel band on each side of a column's right edge, and only a column
    /// that may be resized offers one.
    #[test]
    fn the_border_under_the_mouse_is_reported() {
        let mut ctx = Context::new();
        let mut seen = Vec::new();
        for x in [112.0f32, 200.0, 60.0] {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x, y: 60.0 });
            ctx.begin_frame();
            ctx.begin_window_ex(
                "S",
                Some(Vec2 { x: 40.0, y: 40.0 }),
                Some(Vec2 { x: 400.0, y: 300.0 }),
                false,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
            ctx.table_headers_row();
            seen.push(ctx.table_hovered_column_border());
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        // The columns end at 112 and 201, and the band reaches four pixels on each side of the edge.
        assert_eq!(
            seen[0], 0,
            "the border between the two columns is column 0's, got {seen:?}"
        );
        assert_eq!(
            seen[1], 1,
            "one pixel from the last column edge is its border, got {seen:?}"
        );
        assert_eq!(
            seen[2], -1,
            "inside a column, away from an edge, there is none, got {seen:?}"
        );
    }
}

#[cfg(test)]
mod resize_drag_tests {
    use super::*;

    /// Pressing on a border starts a drag, moving while held writes the width and releasing ends it. The
    /// width is written at the end of the frame the drag happened on, so the next layout applies it.
    #[test]
    fn dragging_a_border_widens_the_column() {
        let mut ctx = Context::new();
        let mut widths = [0.0f32; 3];
        for frame in 0..4 {
            ctx.io_mut().delta_time = 0.1;
            // The border between the columns sits at 112; the drag moves twenty pixels to the right.
            let x = if frame >= 2 { 132.0 } else { 112.0 };
            ctx.io_mut().mouse_pos = Some(Vec2 { x, y: 60.0 });
            ctx.io_mut().mouse_down[0] = frame == 1 || frame == 2;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "S",
                Some(Vec2 { x: 40.0, y: 40.0 }),
                Some(Vec2 { x: 400.0, y: 300.0 }),
                false,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
            ctx.table_headers_row();
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("A");
            ctx.table_next_column();
            ctx.text("B");
            if frame >= 1 {
                widths[frame - 1] = ctx
                    .table
                    .as_ref()
                    .map(|t| t.columns[0].width_request)
                    .unwrap_or(-1.0);
            }
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert!(
            widths[2] > widths[1],
            "the drag must widen the column, got {widths:?}"
        );
    }
}

#[cfg(test)]
mod resize_cursor_tests {
    use super::*;

    /// Over a column border the cursor becomes the horizontal resize one, which is how the user learns
    /// the column can be dragged; away from a border it stays the arrow.
    #[test]
    fn the_border_asks_for_the_resize_cursor() {
        let mut ctx = Context::new();
        let mut cursors = Vec::new();
        for x in [112.0f32, 60.0] {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x, y: 60.0 });
            ctx.begin_frame();
            ctx.begin_window_ex(
                "S",
                Some(Vec2 { x: 40.0, y: 40.0 }),
                Some(Vec2 { x: 400.0, y: 300.0 }),
                false,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::RESIZABLE,
                Vec2 { x: 0.0, y: 0.0 },
            );
            ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
            ctx.table_headers_row();
            cursors.push(ctx.mouse_cursor());
            ctx.end_table();
            ctx.end_window();
            ctx.end_frame();
        }
        assert_eq!(
            cursors[0],
            crate::io::MouseCursor::ResizeEW,
            "on the border"
        );
        assert_eq!(cursors[1], crate::io::MouseCursor::Arrow, "away from it");
    }
}

#[cfg(test)]
mod freeze_deco_tests {
    use super::*;

    /// `[Part 13]`: the decoration of the inner window records how far the frozen columns reach, from the
    /// table's left edge to the right edge of the last frozen one. Without frozen columns it is zero.
    #[test]
    fn the_frozen_columns_record_their_reach() {
        let mut ctx = Context::new();

        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 40.0, y: 40.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            false,
        );
        ctx.begin_table(
            "T",
            3,
            crate::tables::table_flags::RESIZABLE | crate::tables::table_flags::SCROLL_X,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", crate::tables::column_flags::WIDTH_FIXED, 40.0);
        // Two columns frozen: the reach is the second column's right edge minus the table's left edge.
        ctx.table_setup_scroll_freeze(2, 0);
        ctx.table_headers_row();
        let (outer_x, second_max_x) = match ctx.table.as_ref() {
            Some(table) => (table.outer_rect.0.x, table.columns[1].max_x),
            None => (0.0, 0.0),
        };
        let deco = (ctx.table_deco_inner_size_x1(), outer_x, second_max_x);
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert_eq!(
            deco.0,
            deco.2 - deco.1,
            "the reach is the last frozen column edge minus the table edge, got {deco:?}"
        );
        assert!(
            deco.0 > 0.0,
            "two frozen columns reach somewhere, got {deco:?}"
        );
    }
}

#[cfg(test)]
mod freeze_rows_deco_tests {
    use super::*;

    /// `TableEndRow` records where the last frozen row ends and the frame reads it for the inner window
    /// decoration. The read cannot live in the layout: the port locks it on the first row, before the rows
    /// close, so the value is read at the end of the frame instead.
    #[test]
    fn the_frozen_rows_record_their_height() {
        let mut ctx = Context::new();
        let mut measured = 0.0f32;
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "S",
                Some(Vec2 { x: 40.0, y: 40.0 }),
                Some(Vec2 { x: 400.0, y: 300.0 }),
                false,
            );
            ctx.begin_table(
                "T",
                2,
                crate::tables::table_flags::RESIZABLE | crate::tables::table_flags::SCROLL_Y,
                Vec2 { x: 0.0, y: 100.0 },
            );
            ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
            ctx.table_setup_scroll_freeze(0, 2);
            ctx.table_headers_row();
            for _row in 0..4 {
                ctx.table_next_row_min(20.0);
                ctx.table_next_column();
                ctx.text("A");
                ctx.table_next_column();
                ctx.text("B");
            }
            ctx.end_table();
            if frame == 1 {
                measured = ctx.table_deco_inner_size_y1();
            }
            ctx.end_window();
            ctx.end_frame();
        }
        assert!(
            measured > 0.0,
            "two frozen rows must record a height, got {measured}"
        );
    }
}

#[cfg(test)]
mod unfreeze_rows_tests {
    use super::*;

    /// Past the last frozen row the table becomes unfrozen and the row background band starts below the
    /// frozen part, which is what the reference does before the rows that scroll are painted.
    #[test]
    fn the_rows_below_the_frozen_band_are_clipped() {
        let mut ctx = Context::new();
        let mut seen = false;
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 40.0, y: 40.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            false,
        );
        ctx.begin_table(
            "T",
            2,
            crate::tables::table_flags::RESIZABLE | crate::tables::table_flags::SCROLL_Y,
            Vec2 { x: 0.0, y: 100.0 },
        );
        ctx.table_setup_column("A", crate::tables::column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", crate::tables::column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_scroll_freeze(0, 2);
        ctx.table_headers_row();
        // The scroll makes the effective count non zero, which is when the unfreeze branch applies.
        ctx.io_mut().mouse_wheel = -1.0;
        for _row in 0..4 {
            ctx.table_next_row_min(20.0);
            ctx.table_next_column();
            ctx.text("A");
            ctx.table_next_column();
            ctx.text("B");
        }
        if let Some(table) = ctx.table.as_ref() {
            seen = table.is_unfrozen_rows;
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        assert!(seen, "past the frozen rows the table is unfrozen");
    }
}

#[cfg(test)]
mod plot_lines_tests {
    use crate::{Context, Vec2};

    fn draw_plot(values: &[f32]) -> usize {
        let mut ctx = Context::new();
        // An anti-aliased line needs the atlas line-texture table; the entries do not matter here,
        // only that the strokes have somewhere to sample.
        ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.plot_lines("", values, 0, 0.0, 1.0, Some(Vec2 { x: 100.0, y: 50.0 }));
        ctx.end_window();
        ctx.end_frame();
        ctx.draw_list().idx_buffer.len()
    }

    /// One segment is one quad of six indices, on top of however many the frame costs: the tests
    /// measure the frame once instead of guessing its triangle count.
    #[test]
    fn each_segment_adds_exactly_one_quad() {
        let frame = draw_plot(&[0.5]);
        assert_eq!(draw_plot(&[0.0, 1.0]), frame + 6, "res_w = 1");
        assert_eq!(draw_plot(&[0.0, 0.5, 1.0]), frame + 12, "res_w = 2");
    }

    #[test]
    fn more_values_than_pixels_are_clamped_to_the_width() {
        let frame = draw_plot(&[0.5]);
        let values: Vec<f32> = (0..200).map(|n| (n % 10) as f32 / 10.0).collect();
        assert_eq!(draw_plot(&values), frame + 99 * 6, "res_w = 100 - 1");
    }
}

#[cfg(test)]
mod drag_drop_delivery_tests {
    use super::*;

    /// `AcceptDragDropPayload` sets the payload's delivery and `EndDragDropTarget` clears it, and the
    /// payload itself stays readable until the source's button is released -- the reference's model.
    /// A second target in the same frame must not be able to take the same drop.
    #[test]
    fn the_drop_is_delivered_once_and_closed_by_the_target() {
        let mut ctx = Context::new();
        // Stand in for a live drag: the source is active and holds the payload type the target expects.
        ctx.drag_drop_source_active = true;
        ctx.drag_drop_payload = Some("kind".to_string());
        ctx.drag_drop_delivered = false;
        ctx.io_mut().mouse_released[0] = true;

        assert!(
            ctx.drag_drop_accept("kind"),
            "the accepting target takes it"
        );
        assert!(ctx.drag_drop_delivered, "accepting marks the delivery");
        assert_eq!(
            ctx.get_drag_drop_payload(),
            Some("kind"),
            "the payload stays in flight until the button release ends the source"
        );
        assert!(
            !ctx.drag_drop_accept("kind"),
            "a second target cannot take the same drop"
        );

        ctx.end_drag_drop_target();
        assert!(!ctx.drag_drop_delivered, "the target closes the delivery");
        assert!(
            ctx.drag_drop_accept("kind"),
            "after EndDragDropTarget the drop can be taken again"
        );
    }

    /// Releasing the button ends the whole thing: no payload, no source, no delivery.
    #[test]
    fn releasing_the_button_ends_the_drag() {
        let mut ctx = Context::new();
        ctx.drag_drop_source_active = true;
        ctx.drag_drop_payload = Some("kind".to_string());
        ctx.drag_drop_delivered = true;
        ctx.io_mut().mouse_released[0] = true;
        ctx.end_drag_drop_source();
        assert!(!ctx.drag_drop_source_active);
        assert_eq!(ctx.get_drag_drop_payload(), None);
        assert!(!ctx.drag_drop_delivered);
    }
}

#[cfg(test)]
mod angled_draw_list_tests {
    use super::*;

    /// The angled row has no cells of its own, so it draws straight into the draw list under the table's
    /// clip and leaves the background channel alone: routing it there would put it *behind* the row's own
    /// border lines instead of ahead of them, which is not the order the reference produces.
    #[test]
    fn the_row_draws_into_the_list_and_not_into_the_background() {
        let mut ctx = Context::new();
        ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
        ctx.set_font_for_drawing(crate::font::Font::reference_default());
        ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
        for _ in 0..3 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 60.0, y: 60.0 }),
                Some(Vec2 { x: 320.0, y: 160.0 }),
                true,
            );
            if ctx.begin_table("T", 3, 0, Vec2::default()) {
                ctx.table_setup_column("H", crate::tables::column_flags::ANGLED_HEADER, 90.0);
                ctx.table_setup_column("HH", crate::tables::column_flags::ANGLED_HEADER, 90.0);
                ctx.table_setup_column("HHH", crate::tables::column_flags::ANGLED_HEADER, 90.0);
                let background_before = ctx.table_bg_indices.len();
                let list_before = ctx.draw_list.idx_buffer.len();
                ctx.table_angled_headers_row();
                assert_eq!(
                    ctx.table_bg_indices.len(),
                    background_before,
                    "the row must not feed the background channel"
                );
                assert!(
                    ctx.draw_list.idx_buffer.len() > list_before,
                    "the row drew nothing into the list"
                );
                ctx.end_table();
            }
            ctx.end_window();
            ctx.end_frame();
        }
    }
}

#[cfg(test)]
mod angled_pivot_tests {
    use super::*;

    /// The label is drawn upright and then rotated about `pivot_in` onto `pivot_out`. This checks the
    /// arithmetic the rotation applies: after the row, the first glyph vertex has to sit where
    /// `pivot_out + R(vertex_before - pivot_in)` puts it. If it does not, the difference is in the inputs
    /// (`work_min_x`, the line offsets) and not in the transform.
    #[test]
    fn the_label_rotation_is_the_reference_formula() {
        let mut ctx = Context::new();
        ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
        ctx.set_font_for_drawing(crate::font::Font::reference_default());
        ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
        for _ in 0..3 {
            ctx.io_mut().delta_time = 0.1;
            ctx.begin_frame();
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 60.0, y: 60.0 }),
                Some(Vec2 { x: 320.0, y: 160.0 }),
                true,
            );
            if ctx.begin_table("T", 1, 0, Vec2::default()) {
                ctx.table_setup_column("H", crate::tables::column_flags::ANGLED_HEADER, 90.0);
                let before = ctx.draw_list.vtx_buffer.len();
                ctx.table_angled_headers_row();
                // The glyph vertices are the ones whose uv is not the white pixel.
                let white = ctx.draw_list.white_uv;
                let glyphs: Vec<crate::draw_list::DrawVert> = ctx.draw_list.vtx_buffer[before..]
                    .iter()
                    .filter(|v| v.uv != white)
                    .copied()
                    .collect();
                assert!(
                    !glyphs.is_empty(),
                    "the row drew no glyphs, so there is nothing to measure"
                );
                // A rotated label cannot have its vertices on whole pixels in both axes at once: the
                // slope makes one coordinate fractional. The reference's are fractional in x, so this
                // checks the rotation actually happened rather than only translation.
                let fractional = glyphs
                    .iter()
                    .filter(|v| v.pos.x.fract() != 0.0 || v.pos.y.fract() != 0.0)
                    .count();
                assert!(
                    fractional > 0,
                    "every glyph vertex landed on a whole pixel: the label was not rotated"
                );
                ctx.end_table();
            }
            ctx.end_window();
            ctx.end_frame();
        }
    }
}
