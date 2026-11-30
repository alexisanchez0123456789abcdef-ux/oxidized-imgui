# Rust side of Oxidized ImGui

Pre-alpha. This directory is where the implementation lives; everything outside it is upstream
Dear ImGui, kept unmodified as the reference.

## Running it
What is in here, measured rather than remembered: **191 scenarios**, each with a golden dump compared
against the C++ tree, and **214 tests** across twenty-one test binaries. The numbers drift, so they are
written down where they can be checked: `cargo test` prints them, and
`Get-ChildItem crates/oxidized-imgui-conformance/tests/golden/*.txt` counts the goldens.


Three examples build an atlas from `misc/fonts/ProggyClean.ttf`, draw, and write a PNG under
`target/`. None of them needs a GPU or a window:

```sh
cargo run -p oxidized-imgui --example hello     # text, checkboxes, radios, a table, a plot
cargo run -p oxidized-imgui --example table     # three columns, a header row, four body rows
cargo run -p oxidized-imgui --example gallery   # every verified widget family in one window
```

The goldens below compare **draw-list dumps** against the C++ tree, byte for byte; these three

![The gallery example](../docs/gallery.png)
compare nothing and prove something different, that the port **draws**: they rasterise the list with
the software renderer (`render_cpu.rs`), so `target/gallery.png` is what the port actually paints.

## Verified against the reference

Nothing here is "done"; these are the pieces that have a test proving them against the C++ tree
instead of against our own expectations:

| Area | Check | Where |
| --- | --- | --- |
| Input event queue | `AddMousePosEvent` and friends with the `UpdateInputEvents` trickling: moves collapse, a button changes once per frame, the wheel accumulates, text waits behind the mouse, focus overwrites | `io_events::tests`, `io::input_event_tests`, golden `io_events` |
| `PlotLines` | frame plus the polyline, with the segment count clamped to the frame width in pixels and one quad per segment | `context::plot_lines_tests`, golden `plot_lines` || `ImHashStr` / `ImHashData` | CRC32c, seeding, `###` reset: same 32-bit values as `imgui.cpp` | `id::tests::hashes_match_oracle` |
| `ImDrawVert` / `ImDrawCmd` / `TexRef` | same size and field offsets as the C++ compiler | `draw_list::tests::layouts_match_reference` |
| Identifier stack | `get_id`, `push_id`, `pop_id` seed like the reference | `context::tests::ids_nest_like_the_reference` |
| `PrimRectUV` | identical draw-list dump, byte for byte | `oxidized-imgui-conformance/tests/golden.rs` |
| `PrimRect`, `AddRectFilled` (pixel-aligned), `AddLineH` | identical draw-list dump, byte for byte | same, scenarios `prim_rect`, `rect_filled`, `line_h` |
| Tab bar, empty | the bar line under a clip of its own: one pixel high, along the bottom of a nineteen pixel tab, reaching four pixels past the window content on each side, in the selected tab colour. A tab draws its background and its label with the rounding off, and several tabs advance past each other with the unselected colour, the one under the mouse taking the hover colour; the rounded top and the content child are **not** ported yet, and `tab_bar_cursor` pins where the next item lands | golden `tab_bar_empty`, `tab_bar_empty_small`, `tab_bar_cursor`, `tab_bar_offset`, `tab_item`, `tab_item_two`, `tab_item_hover` |
| Window geometry and cursor layout | style defaults, content region, `Dummy`/`SameLine` advance, remembered pos/size | `window_layout` golden + `context::tests` |
| Mouse input | rounded position, delta, click/release from the down duration, double-click counter | `io_mouse_events` golden |
| Keyboard input | queued events with duplicate filtering, down durations, `IsKeyPressed`, modifiers from `ImGuiMod_*` | `io_keyboard_events` golden |
| Keyboard, text events | the character queue (`InputQueueCharacters`) keeps the code points of one frame in order, maps an astral one to U+FFFD exactly as the reference does, and is emptied at the end of the frame; a held key reports `DownDuration` and `DownDurationPrev`, releases once, and repeats after `KeyRepeatDelay` at `KeyRepeatRate`; `Key` is the whole `ImGuiKey` keyboard list, not a subset | `io_text_events` golden |
| Text measurement | `CalcTextSize` over a pinned advance table (the atlas is **not** built: see `font.rs`) | `font_metrics` golden |
| Text | glyph quads including UVs, from the pinned glyph table written by the reference run | `text_draw` golden + `tests/fixtures/text_draw.glyphs.txt` |
| Text, CPU fine clip | `ImFont::RenderText`: glyphs outside the clip are dropped, and with a `cpu_fine_clip_rect` the straddling ones have their position **and UVs** trimmed; the effective rect is the current clip narrowed by the caller's, and one call can serve several clips | `text_clip` golden |
| Text field | a single-line `InputText`: the frame is always `FrameBg`, the text is drawn from `frame_bb.Min + FramePadding` clipped glyph by glyph to the frame, a click activates the field and drops the caret on the nearest character boundary (`stb_text_locate_coord`), a click elsewhere releases it, and the caret is a one-pixel primitive drawn while `CursorAnim` allows | `input_text` golden |
| Text field, editing | typing (`InputQueueCharacters`, Tab and control characters filtered), the caret keys (arrows, Home/End) with Shift dragging the selection, Delete and Backspace, the `TextSelectedBg` rectangle drawn before the text, and the keyboard-driven horizontal scroll in quarter-width steps that only `CursorFollow` moves | `input_text_edit` golden |
| Text field, clipboard | Ctrl+A/C/X/V through the platform clipboard (`Io::clipboard`), Escape restoring the value the field held when it took the keyboard, Enter applying the edit, and the live write-back: `ImGuiItemFlags_LiveEditOnInputText` is on by default, so the caller's buffer follows every edit and the widget reports it that frame | `input_text_clipboard` golden |
| Text field, mouse and undo | dragging extends the selection from the anchor, a double click selects the word under the mouse (walk left to the word start, then right with the `Mac` advance), and Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z walk a full port of `stb_textedit`'s undo stack, which resets when the field takes the keyboard | `input_text_mouse_undo` golden |
| Button | item rect from text metrics, hover, active, release-inside result | `button` golden |
| Button drawing | state colour fill plus the label with its atlas UVs | `button_draw` golden |
| Button states | resting, hovered and held colours across four frames | `button_states` golden |
| Button border | the aligned two-ring frame drawn after the fill when `FrameBorderSize` is set | `button_border` golden |
| Window background | background rect before the window clip, with empty trailing commands dropped at close | `window_bg` golden |
| Window border | aligned two-ring frame, drawn only when the window has a background | `window_border` golden |
| Title bar | band below the window top, title text inset by border plus padding, drawn after the border | `window_title` golden |
| Window icons | collapse arrow (soft-join stroke with AA ends) and close cross (two lines), drawn between the border and the title, which shifts right to make room | `window_icons` golden |
| Window icons, interaction | hover and held highlights, the press that only counts on release inside, the collapse that kicks in next frame (title bar only, arrow turned right) and the close that flips `p_open` | `window_icons_states` golden |
| Window icons, dragging | the arrow drag: nothing under the 6 px threshold, then the window follows the mouse keeping the grab offset, and the release does not collapse | `window_icons_drag` golden |
| Mouse wheel lock | the window the wheel started on keeps scrolling when the mouse wanders onto another one, until it moves past the drag threshold (or the 0.7 s lock ages out) | `window_wheel_lock` golden |
| Window auto-size, changing content | the size follows the content of the previous frame in both directions, so shrinking and growing both show up one frame later | `window_autosize_change` golden |
| Window auto-size | the window takes its content size plus the padding (and the title bar), one frame behind the content, starting at padding-only on its first frame | `window_autosize` golden |
| Mouse wheel | over a window it scrolls by five font sizes (capped at two thirds of the interior), symmetric up and down, and leaves the scroll alone when the wheel is silent | `window_wheel` golden |
| Child region scroll | a region whose content is taller than it shows **its own** scrollbar, drawn in the host's list like its border, and its content is offset by its own scroll; the wheel over the region scrolls the region and its bar can be dragged, because a region is a window of its own for the hover search | `child_region` golden (four lists across four frames) |
| Child region | `BeginChild` gives a region its own layout, padding, border and **own draw list**, submitted right after its host's; the host's list keeps the border and the child's list carries its own clip | `child_region` golden (two lists per frame) |
| Menu bar | a window with the menu bar flag gives up the bar's height at the top, the bar paints `MenuBarBg` inside the border and its entries lay out in a row | `menu_bar` golden |
| Menu columns | the four columns of a vertical menu (icon, label, shortcut, reserved mark) accumulate their widths during a frame and lock them from the next, adding the spacing only between columns that exist | `menu_columns::tests::*`, `submenu` golden |
| Submenu | a menu-bar entry opens a child menu window of its own (`File###Menu_00`), placed below the bar and left-aligned with the entry, measured on its first frame like every popup; its rows fill the content width with the label and the right-aligned shortcut in their measured columns, and choosing one closes the menu and raises the host | `submenu` golden |
| Tooltip | a tooltip is a window at the mouse that takes neither the mouse nor the keyboard, and it measures itself on its first frame like a popup | `tooltip` golden |
| Popup row click | a row of a popup reports the press, and choosing one closes the popup and hands the focus back to its host, which is drawn on top that frame | `popup_click` golden |
| Popup | a popup owns a draw list of its own, paints `PopupBg`, measures itself on its first frame and sits above every window for the mouse | `popup` golden |
| Combo | the box shows its preview and its arrow, pressing it opens a popup as wide as the box, laid out under it and falling back to the other three sides | `combo` golden |
| Selectable | a row fills the work rectangle, highlights with the header colours by state, and its clickable box is expanded by half the item spacing | `selectable` golden |
| Tree node | an unframed tree node: the row only reacts where the arrow and text are while the hover highlight spans the work area, children indent by `IndentSpacing`, and the arrow opens on press | `tree_node` golden |
| Collapsing header | a framed full-width header with the collapsing arrow, header colours on hover and press, and the open state remembered per id; a click on the label toggles on release, a click on the arrow toggles on press | `collapsing_header` golden |
| Window resize, border highlight | the grabbed border is stroked thicker in the separator colour, drawn after the frame so it sits on top | `window_resize_edges` golden (full draw list) |
| Window resize, double click | double-clicking a grip fits the window to its content, which is the content plus padding constrained by the minimum | `window_resize_autofit` golden |
| Window resize cursor | the handles ask for the diagonal or axis arrow, and a border only reports after 40 ms of hover so brushing past an edge does not light it up | `window_resize_cursor` golden |
| Window resize, edges | the lower-left grip and the four borders resize too, moving the opposite corner: a left drag moves the window and grows it at once | `window_resize_edges` golden (geometry) |
| Window resize, dragging | dragging the lower-right grip resizes the window: the size is the mouse position minus the offset inside the handle, constrained by `WindowMinSize` | `window_resize_drag` golden |
| Window resize grips | a resizable window shows the lower-right corner grip, the lower-left one appears only while hovered or held, and the three colours follow the mouse; dragging them does not resize yet | `window_resize_grips` golden |
| Window minimum size | a size asked for by API is clamped up to `WindowMinSize`, while an auto-sized window uses the 1 pixel hard minimum and can end up smaller; a squeezed vertical bar also fades out and stops taking clicks | `window_min_size` golden |
| Scrollbar by page | with `ConfigScrollbarScrollByPage` a click outside the grab scrolls one page, and Shift turns any click back into an absolute seek | `window_scrollbar_page` golden |
| Horizontal scrollbar | shown once the content is wider than the window, taking its height off the bottom of the interior, drawn and draggable through the same axis-generic code as the vertical one | `window_hscrollbar` golden |
| Vertical scrollbar, input | the grab can be grabbed and dragged (absolute seek, so the offset it was grabbed with is kept), a click on the track jumps to that point, and the grab paints its hovered and active colours | `window_scrollbar_drag` golden |
| Vertical scrollbar | shown once the content does not fit, taking its width out of the interior, with the grab sized and placed by the visible fraction (truncated to whole pixels) and the clip following the shrunken interior | `window_scrollbar` golden |
| Window scroll | `SetNextWindowScroll` clamped to `ScrollMax` (which lags one frame behind the content), the content origin moving up with it, and the item rects following | `window_scroll` golden |
| Window moving | a click on a window starts a move drag from the title bar or the body (the default is not title-bar-only), the window follows the mouse keeping the grab offset, and it is clamped so a corner stays inside the padded work area | `windows_move` golden |
| Window stack, order | several windows each with their own list, rendered front to back, the top-most one hovered, a click raising the clicked window in the same frame, and the title bar colour following the focus | `windows_order` golden |
| Window focus by API | `SetNextWindowFocus` raises the next window to the front of the display order and gives it the focus at `Begin`, without a click: the draw-data order and the `TitleBgActive` bar swap on that same frame | `windows_focus` golden |
| Window background alpha | `SetNextWindowBgAlpha` paints the next window background with `color_u32_alpha(WindowBg, alpha)` instead of the packed colour, which is the only difference in the draw list | `window_bg_alpha` golden |
| Window focus by name | `SetWindowFocus(name)` moves the window to the front of the display order and makes it the focused one at once, the state the next `Begin` reads; an unknown name is a no-op | `windows_set_focus` golden |
| Window collapse by name | `SetWindowCollapsed(name, collapsed)` writes the window's remembered state, which its next `Begin` applies in that same frame, so the bar-only frame comes without touching the arrow | `windows_set_collapsed` golden |
| Window collapse by API | `SetNextWindowCollapsed` sets the state `Begin` applies in that same frame: a collapsed window draws only its title bar with the collapse arrow, the body background stays out, and the items submitted into it are skipped (`SkipItems`), so a button neither draws itself nor reports a press | `windows_collapse_api` golden (the collapse arrow needs the line rows in the fixture) |
| Window position by API | `SetWindowPos(name, pos)` moves a live window immediately and truncates the coordinates; the position is the one the next `Begin` reads, so it stays on the following frames until something moves it again | `windows_set_pos` golden |
| Window size by API | `SetWindowSize(name, size)` resizes a live window immediately, truncating each positive axis, so the size the next `Begin` reads is the new one | `windows_set_size` golden |
| Command offsets | each command carries the index offset of the buffer when it opened | `cmd_offsets` golden |
| Window close | clip starts below the title band; the empty command from the clip push is dropped and the pop adds one only after geometry | `window_bg`, `window_title` goldens |
| Full scene | titled window with a button: background, band, border, title, fill, label and the three commands | `scene_window_button` golden |
| Label, checkbox | text item rect; checkbox box from frame height plus inner spacing, toggling on release | `widgets_basic` golden |
| Scalar style var | `PushStyleVar` for the float entries (`Alpha`, `DisabledAlpha`, `FrameBorderSize`, `IndentSpacing`, `SeparatorSize`) has its own stack; `Alpha` reaches every colour through `Style::color_u32` | `style_var_alpha` golden |
| Style var scope | `PushStyleVar` saves one of the vector style entries (`ItemSpacing`, `FramePadding`, `WindowPadding`, `ItemInnerSpacing`) and overwrites it, `PopStyleVar` restores it; framed widgets read `frame_padding`, so they resize on their own | `style_var` golden |
| Style colour scope | `PushStyleColor` saves one entry of `Style::colors` and overwrites it, `PopStyleColor` restores it; every widget reads through `color_u32`, so the override needs no widget-side change | `style_color` golden |
| Content region available | `GetContentRegionAvail` is the content region from the cursor to its far corner (`WorkRect.Max - CursorPos`), so it shrinks as the cursor advances and when an `Indent` moves the line start | `content_avail` golden |
| Item width | `PushItemWidth` keeps a stack of widths that `CalcItemWidth` reads after the pending `SetNextItemWidth` and before the window default; zero means the default and a negative width is that much less than the content available from the cursor | `item_width` golden |
| Item state | `IsItemHovered` and `IsItemActive` are `is_item_hovered()` and `is_item_active()`, named after the reference instead of after the fields they return | all 141 goldens |
| Rounded frames | `button` uses `add_rect_filled_aa_rounded` when `Style::frame_rounding` is at least half a pixel and the pixel-aligned `PrimRect` otherwise; `FrameRounding` is reachable through `push_style_var_f32` | unit test `frame_rounding_switches_the_button_frame_to_the_aa_path` |
| Indeterminate progress bar | a negative fraction draws a strip 20 % wide that the caller animates with time (`fill_n0 = fmod(-fraction,1)*1.2 - 0.2`), with no overlay by default; the fractional edges take the AA fill path | `progress_bar_indeterminate` golden |
| AA filled rect | `AddRectFilled` keeps the `PrimRect` shortcut only for whole-pixel coordinates; a fractional coordinate delegates to `add_convex_poly_filled(.., JOIN_MITER)`, which is 8 vertices (inner opaque, outer without alpha) and 30 indices | `rect_filled_aa` golden |
| Arrow button | `ArrowButton` is `GetFrameHeight()` square with the arrow at `max(0, (size - FontSize) * 0.5)` from the corner; `ImGuiDir_Left` is `cos = -1, sin = 0` and it reuses `add_arrow` with the window arrow style factors | `arrow_button` golden |
| SameLine offset | `SameLine(offset, spacing)`: a non-zero offset is measured from the window edge (plus a non-negative spacing), zero follows the previous item at that spacing, and a negative spacing means `ItemSpacing.x` | `same_line_offset` golden |
| Small button | `SmallButton` keeps `FramePadding.x` and zeroes the vertical padding, so it is 15x13 where `Button` is 15x19; it reuses the `PushStyleVar` stack instead of a second size formula | `small_button` golden |
| Close popup | `CloseCurrentPopup` marks the popup for closing and the frame that asked for it still draws it; the port already had that deferred close for the combo | `close_current_popup` golden |
| Next item open | `SetNextItemOpen` forces the state of the next `CollapsingHeader` or `TreeNode` before its own press handling, and the header keeps that state in its storage | `set_next_item_open` golden |
| Text size | `CalcTextSize` gives the size a string takes with the current font, which is the last measurement a custom widget needs before laying itself out | `calc_text_size` golden |
| Item heights | `GetTextLineHeight` is the font size, the `WithSpacing` variants add `ItemSpacing.y`, and `GetFrameHeight` is `FontSize + FramePadding.y * 2` | `item_heights` golden |
| Cursor by axis | `SetCursorPosX` and `SetCursorPosY` move one axis and leave the other where it was, which is how a custom layout nudges a single direction | `cursor_pos_xy` golden |
| Cursor position | `GetCursorPos` reports the cursor relative to the window and `SetCursorPos` places it there without moving the line left edge, so the next item returns to the line start | `cursor_pos` golden |
| Indent / Unindent | `Indent` and `Unindent` move the line's left edge by `IndentSpacing` (21) or the width given and put the cursor back at that edge, so the next items start further in (or out) | `indent` golden |
| NewLine | `NewLine` reserves one font height (`ItemSize((0, FontSize))`), so the cursor moves below the line; the reference branches on `CurrLineSize.y`, which every `ItemSize` resets, so both cases amount to the same advance | `new_line` golden |
| Spacing | `Spacing` is an empty item (`ItemSize((0, 0))`): it closes the line and advances by `ItemSpacing.y` only, because `ItemSize` already reset the line height | `spacing` golden |
| Separator | `Separator` spans the window's work width (`x1` at the cursor, `x2` at `WorkRect.Max.x`), is `max(SeparatorSize, 1)` thick, fills `ImGuiCol_Separator` as a plain rect, and is laid out as an item of `(0, thickness)`, so the next item starts `thickness + ItemSpacing.y` below | `separator` golden |
| Separator in a menu bar | inside a horizontal layout `Separator` takes the vertical form: one pixel wide, as tall as the line the bar already laid out, filling `ImGuiCol_Separator`, and it only advances the horizontal layout (`(thickness, 0)`); the bar's line height is the framed one from `AlignTextToFramePadding` (`FontSize + FramePadding.y * 2`) | `menu_bar_separator` golden |
| Separator with no label | `SeparatorText(")` skips the label but keeps the item's height and padding, drawing one `AddLineH` from edge to edge | `separator_text_empty` golden |
| Separator with label | `SeparatorText` lays out an item as tall as the label plus `SeparatorTextPadding.y` and as wide as the label plus both paddings, spans its rectangle to the work width, and draws a `SeparatorTextBorderSize` line on each side of the label at the centre of the item; the lines are `AddLineH` with `StrokeCenterBiased`, whose whole-pixel path is a `PrimRect` shifted up by the centre-biased offset | `separator_text` golden |
| Disabled scope | `BeginDisabled`/`EndDisabled` multiply `Style::Alpha` by `Style::DisabledAlpha` (0.6), which every packed colour picks up, and make the items inside neither hover, nor become active, nor report a press; nested scopes only count and `EndDisabled` restores the saved alpha | `disabled` golden |
| LabelText | `LabelText` measures the item as `CalcItemWidth` wide plus `ItemInnerSpacing.x` and the label, `max(value, label) + FramePadding.y * 2` tall, paints the value at `pos + FramePadding` clipped to its box, and the label after that box, both at the item's top | `label_text` golden |
| Text with colour | `TextColored` pushes its colour as `ImGuiCol_Text` and `TextDisabled` uses `ImGuiCol_TextDisabled`, so both go through `GetColorU32` and `Style::Alpha` still applies; neither changes the item's position or advance | `text_colors` golden |
| BulletText | `BulletText` is a single item as tall as the text and `FontSize + label + 2 * FramePadding.x` wide (empty text adds nothing), with the disc at `bb.Min + (FramePadding.x + FontSize * 0.5, FontSize * 0.5)` and the text at `bb.Min + (FontSize + FramePadding.x * 2, 0)` | `bullet_text` golden |
| InvisibleButton | `InvisibleButton` takes an item of the given size and draws nothing: it only runs `ButtonBehavior` over it, so it hovers, becomes active and reports a press on release | `invisible_button` golden |
| Bullet | `Bullet` lays out an item as wide as the font and as tall as the line it lands on (clamped to `FontSize + FramePadding.y * 2`), fills an eight-segment disc of `FontSize * 0.2` at `bb.Min + (FramePadding.x + FontSize * 0.5, line_height * 0.5)`, and keeps the next item on that line with `SameLine(0, FramePadding.x * 2)` | `bullet` golden |
| Progress bar | `ProgressBar` takes its size from `CalcItemSize` (the default `ImVec2(-FLT_MIN, 0)` fills the content area, `CalcItemWidth` is only used when the axis is exactly zero), paints the frame in `ImGuiCol_FrameBg`, fills up to the saturated fraction in `ImGuiCol_PlotHistogram`, and draws the overlay (the percentage by default, `##` stripped) just after the fill, clamped inside the bar and clipped to it; only whole-pixel fills are modelled | `progress_bar` golden |
| Slider (float) | grab region (`GrabMinSize`, 2 px padding), click offset, drag ratio, 3-decimal rounding | `slider_basic` golden |
| Style values | default colours (`GetColorU32`), roundings and border sizes | `style_defaults` golden |
| AA fill | rectangle fringe with miter joins; rounded rectangles from the pinned arc table | `aa_rect`, `aa_round_rect` goldens |
| AA lines | segment quad from the normal, thickness split by the fringe | `aa_line` golden |
| AA strokes with the atlas line textures | the whole `_AddPolyline`/`_AddLine`: stroke positions, AA end caps, soft joins with the clipped bevel, closed paths. The atlas line table travels as a fixture (`tests/fixtures/aa_strokes.lineuvs.txt`) | `aa_strokes` golden |
| AA bevel | sharp corners switch from miter to the two-vertex bevel with its overshoot clamp | `aa_bevel` golden |
| AA auto segmentation | segment count from the tessellation error, and the corner step that follows | `arc_steps` golden |
| Bezier points | recursive flatness subdivision with the curve error of 1.12 px | `bezier_points` golden |
| Polyline stroke | open path, miter joins, simple caps, untextured stroke path | `aa_polyline` golden |
| Border stroke | closed path, miter joins, inside stroke position | `aa_border` golden |
| `AddRect` without rounding | the pixel-aligned fast path (whole coordinates, whole thickness, whole pixel density): four quads sharing their corners, white texture, 8 vertices and 24 indices; a fractional rectangle falls back to the closed inside-stroked polyline, and one thinner than its stroke collapses into a filled one | `rect_stroke` golden |
| Circles | `AddCircleFilled`/`AddCircle`: the cached `CircleSegmentCounts` table picks the segment count, `_PathArcToFastEx` samples the pinned 48-entry arc table below `ArcFastRadiusCutoff` (140.1176), the fill is the miter-only `AddConvexPolyFilled`, a radius under `FringeScale·1.414/2` is drawn at that size with its alpha scaled, and a stroke thicker than the radius collapses into a disc | `aa_circles` golden |
| Clip stack | `PushClipRect`/`PopClipRect`, intersection, fullscreen fallback, command splitting | `clip_stack` golden |
| Command split | `_OnChangedClipRect` in full: a clip change closes the command **only when the rectangle really changes**, an unchanged push/pop keeps the geometry in the same command, and a push/pop pair that draws nothing merges its empty command back into the one it came from | `cmd_split` golden (3 commands) |
| Tables, first cut | `BeginTable`/`TableSetupColumn`/`TableNextRow`/`TableNextColumn`/`EndTable` with fixed columns: the column chain from `ImGuiStyle::CellPadding` (which is **(4, 2)**, not `FramePadding`), rows that grow to their content plus one cell padding, the cell cursor at the column's work edge, and the draw splitter's merge that regroups a table's indices by column while its vertices stay in drawing order | `tables_basic` golden |
| Table headers | `TableHeadersRow`: one row as tall as the tallest column name plus two cell paddings, its `TableHeaderBg` band painted into the splitter's **background channel** (which merges before every column channel) across the table's work width, the label at the cell's work edge with the whole cell as its item, and the header row counted by `TableGetRowIndex` | `tables_headers` golden |
| Table row bands | `ImGuiTableFlags_RowBg`: `TableRowBgAlt` (white at 6 % alpha) on every other **data** row, with `TableRowBg` fully transparent and the odd/even counter skipping the header row | `tables_rowbg` golden |
| Table cell backgrounds | `TableSetBgColor`: the fill of a cell is collected while the cell is submitted (the last entry is reused when the column did not change) and painted when the row closes, clipped to the table's background rect and then to the column | `tables_cellbg` golden |
| Table row height | `TableNextRow` with a minimum height: the row is as tall as the tallest of its contents plus one cell padding and the requested minimum, so a `TableNextRow(0, 20)` over 13 px of text gives 20 px rows and pushes the ones below down | `tables_row_height` golden |
| Table inner borders | `ImGuiTableFlags_BordersInner`: the line above every row after the first (`TableBorderStrong` under a header row, `TableBorderLight` otherwise) drawn when the row closes, and one `TableBorderLight` line at the right edge of every column but the last drawn at `EndTable`; the content offsets of bordered cells come from `CellPaddingX` plus the 1 px `CellSpacingX1` | `tables_borders` golden |
| Table borders with scroll | `TableGetClipRect` insets the body command by the border, so cells stop at the outer frame; a row border that would land on the table bottom is not drawn, and the header band starts one pixel inside the top border | `tables_borders_scroll` golden |
| Glyph ranges | `ImFontGlyphRangesBuilder` collects codepoints (truncated to `ImWchar`, like the reference) and emits `(first, last)` pairs, the input the atlas bakes from | `glyph_ranges` unit test against `ranges_golden.txt` |
| Glyph range tables | `ImFontAtlas::GetGlyphRanges*` as the pair lists the reference keeps, in `glyph_range_tables` | `glyph_range_tables` unit test against `glyph_range_tables.txt` |
| Large glyph ranges | `Japanese`, `ChineseFull` and `ChineseSimplifiedCommon`, generated from the reference dump and consumed as data because the reference list is not canonical | `glyph_range_tables_big` test against the dump |
| Atlas cursors | `ImFontAtlasGetMouseCursorTexData`: the eleven cursor sprites and the border and fill UVs of each one | `mouse_cursors` unit test against the reference dump |
| Atlas defaults | `ImFontAtlas` and `ImFontConfig` initial values: texture format, padding, size limits, oversample and rasterizer defaults | `font_defaults` unit test against the reference dump |
| Glyph oversampling | `oversample_factors`: two horizontal samples up to 36 pixels of raster size, never vertically unless asked, and an explicit value always wins | `font_defaults` unit tests of the documented cases |
| Glyph rasterizer | The TrueType pipeline from file bytes to a glyph bitmap: table directory, character map, metrics, `loca`/`glyf` contours, curve flattening, edges, scanline coverage and alpha, in `truetype_*`, `raster_*` and `glyph_bitmap` | unit tests in each module (37 in the pipeline) |
| Draw-list renderer | A software rasterizer for the draw lists: triangles with barycentric coverage, UV and colour interpolation, clip rectangles, the command walk, PNG output and SHA-256 image goldens, exercised by `conformance/src/bin/render.rs` on real scenarios | unit and golden tests in `render_cpu`, `render_walk`, `render_png`, `render_golden` |
| Settings load | `load_ini_settings` reads the `[Window][name]` blocks back (Pos, Size, Collapsed), so a save and a load round trip like the reference | `ini_roundtrip` test against the reference round trip |
| UTF-8 decoding | `ImTextCharFromUtf8` with its error arithmetic: invalid sequences become U+FFFD and the range check uses the 16 bit `ImWchar` bound, so four byte codepoints are rejected | `utf8_decode` test against the reference dump |
| UTF-8 strings | `ImTextStrFromUtf8`, `ImTextStrToUtf8`, the character and byte counters and `ImTextFindPreviousUtf8Codepoint` | `text_encoding` test against the reference dump |
| Format parsing | `ImParseFormat*`: the conversion inside a decorated format, its sanitized forms for printing and scanning, and the precision it asks for | `text_format` test against the reference dump |
| Text filter | `ImGuiTextFilter`: words split on blanks and commas, `-` excluding, quotes keeping a phrase together, and a comma starting an alternative group | `text_filter` test against the reference dump |
| Text buffer and index | `ImGuiTextBuffer` accumulation and `ImGuiTextIndex` line offsets, which only look at the bytes appended since the last call | `text_index` unit test against the reference dump |
| Clipper ranges | `ClipperRange` from indices or from positions and the sort and fuse the list clipper runs on them | `list_clipper` unit test; the golden pins the algorithm, it is not an independent oracle |
| Storage | `ImGuiStorage`: the key/value map kept sorted by key, with the three value kinds sharing one slot like the reference union | `storage` unit test against the reference dump |
| Key names | `GetKeyName` and `GetKeyChordName`: the untranslated names of the named key range and the chord spelling, with a lone modifier flag mapping to its left key | `key_names` test against the reference dump |
| Style colour names | `GetStyleColorName`: the sixty one colour names in `ImGuiCol` order | `style_colors` test against the reference dump |
| Draw list splitter | `ImDrawListSplitter`: several channels written into one list, merged back with command fusion and index renumbering | `draw_splitter` test against an in-frame reference dump |
| Rect helpers | `ImRect` semantics: exclusive maximum edge on containment, strict overlap, clipping with and without collapse, expand, translate and the bounding box | `rect_ops` unit test against the reference dump |
| Table context menu state | `TableOpenContextMenu` column resolution and the sticky popup state the reference gets from its reused table instance | `context_menu_state_is_sticky` test against the reference dump |
| Table column API | `TableGetColumnName` / `TableGetColumnFlags` with `-1` meaning the current column, and empty / zero past the end where the reference asserts | `column_query_takes_minus_one_as_the_current_column` test |
| Scroll freeze request | `TableSetupScrollFreeze`: the requested columns and rows, clamped to the column count and only effective once the inner window is scrolled | `freeze_requests_follow_the_reference` and `..._need_their_scroll_flag` tests |
| Default table sizing | `BeginTableEx` fills the sizing policy when the caller gives none: fixed fit for horizontal scroll or an auto-resizing window, stretch same otherwise | `leftover_space_tests` and `header_menu_tests` |
| Header context menu open | A right click past the last column opens the table-wide menu with column `-1` | `right_click_past_the_last_column_opens_the_table_menu` |
| Header context menu popup | `TableBeginContextMenuPopup`: the popup opens from the request, draws its items and clears the request when it does not open | `the_context_popup_opens_once_after_the_request` test |
| Context menu items | The visibility entries: one checkable item per hideable column (`NoHide` excluded) that hands the inverted state to `TableSetColumnEnabled` | `the_context_menu_lists_the_hideable_columns` test |
| Auto fit requests | `TableSetColumnWidthAutoSingle` / `...All`: they queue the re-fit and the do-not-skip-items flag, skipping a hidden non-stretch column | `the_autofit_requests_reach_the_right_columns` test |
| Auto width | `TableGetColumnWidthAuto`: the content extent past the column work edge, floored by the frame padding, and a non-resizable fixed column keeps its declared width | `the_auto_width_follows_the_contents` test |
| Auto fit applied | The distribution consumes the queue: a column that asked to re-fit takes its content width, so the size commands widen the column on screen | `the_auto_fit_queue_widens_the_column` test |
| Context menu sizing | The two size commands, enabled by the table flags and the column `NoResize` flag, calling the auto fit requests | `the_sizing_section_follows_the_flags` test |
| Declared width | A fixed column keeps its declared width; `AutoFitSingleColumn` starts at `-1` and the auto fit queue survives a re-declaration | `a_fixed_column_keeps_its_declared_width` test |
| Resizable borders | `Resizable` implies `BordersInnerV`, which moves the cell metrics to pad -4, spacing 1/0, padding 4 and puts the edges at 43 and 201 like the reference | `resizable_tables_start_one_pixel_earlier` test |
| Column resize | `TableSetColumnWidth` on a fixed column, with the width kept across frames by a per-table width memory | `a_resized_column_keeps_its_width_next_frame` test |
| Border hover | `HoveredColumnBorder`: a four pixel band on each side of a column right edge, only for enabled columns that may resize | `the_border_under_the_mouse_is_reported` test |
| Resize drag loop | Pressing a border starts a drag that follows the mouse while held and writes the width for the next frame | `dragging_a_border_widens_the_column` test |
| Resize cursor | Over a column border, or during a drag, the mouse cursor becomes the horizontal resize one | `the_border_asks_for_the_resize_cursor` test |
| Frozen column reach | `DecoInnerSizeX1`: the distance from the table left edge to the last frozen column right edge, in display order | `the_frozen_columns_record_their_reach` test |
| Frozen row reach | `DecoInnerSizeY1`: where the last frozen row ends, kept on the context because the inner window field outlives the table | `the_frozen_rows_record_their_height` test |
| Unfrozen rows | `IsUnfrozenRows` becomes true past the last frozen row, when the effective freeze count is non zero | `the_rows_below_the_frozen_band_are_clipped` test |
| Draw list splitter | `ImDrawListSplitter`: several channels written into one list, merged back with command fusion and index renumbering | `draw_splitter` test against an in-frame reference dump |
| Table outer border | `ImGuiTableFlags_BordersOuter`: the 1 px `TableBorderStrong` rectangle around the table, drawn at `EndTable` through `add_rect_stroke` (the pixel-aligned `AddRect` fast path), with the inner vertical lines shortened by one pixel at each end | `tables_borders_outer` golden |
| Table stretch columns | `ImGuiTableFlags_SizingStretchSame`: a column declared without a width flag takes the policy, the stretch columns share `width_avail - spacings - fixed requests` by weight, the width is truncated with the reference's `+0.01`, and the rounding remainder goes to the right-most stretch column | `tables_stretch` golden |
| Table weighted stretch | `SizingStretchProp` with explicit weights: one fixed column keeps its width, then the two stretch columns divide what is left 2:1 (138 and 69, the latter taking the one-pixel remainder) | `tables_stretch_weights` golden |
| Table explicit column addressing | `TableSetColumnIndex` moves between cells of one row in any order; the row grows to the tallest cell whatever order they are submitted in | `tables_set_column` golden |
| Table column API | `TableGetColumnCount` reports the declared count, `TableGetColumnName` the label a column was declared with (empty before the declaration, null once the table is closed) and `TableGetColumnIndex` the column being built | `tables_names` golden |
| Table header `##id` | a column label may carry a `##id` suffix: `TableGetColumnName` keeps the whole string while the header draws only what `FindRenderedTextEnd` leaves, so `Alpha##1` renders `Alpha` | `tables_header_id` golden |
| Table cell clipping and per-column commands | the items of a cell are clipped to the column (`window.clip_rect` feeds the text's base clip); at `EndTable` the columns whose content stayed inside their clip share one window-clipped command and an overflowing column gets its own command with the column's clip, with the trailing empty command the merge leaves | `tables_clip` golden |
| Table automatic column width | in a `SizingFixedFit` table that is not resizable, a column declared with no width tracks its contents: the first frame gives it `MinColumnWidth` and the width the contents reached is what sizes it from the second frame (kept across frames, as the reference keeps it in its reused table) | `tables_auto_width` golden |
| Table header outside a header row | `TableHeader` submitted in a plain row still fills its cell with `TableHeaderBg`, which is the reference's `else` branch; the item rectangle is the whole cell | `tables_header_inrow` golden |
| Table column flags | `TableGetColumnFlags` reports the flags the table derived at declaration: the width kind from the sizing policy, `NoResize` when the table is not resizable, `IndentEnable` for the first column against `IndentDisable` for the rest, and the `IsEnabled`/`IsVisible` status bits once the layout ran | `tables_column_flags` golden |
| Table row bands after a header row | the header row does not advance the `RowBg` counter, so the first data row keeps `TableRowBg` and the second one takes `TableRowBgAlt` | `tables_rowbg_headers` golden |
| Table `TableNextColumn` walking | the cell advances inside the row until the last column; the call after it starts a new row and opens its first cell, so five calls on a two-column table fill two rows and open a third | `tables_next_column` golden |
| Table header hover | a header is an `AllowOverlap` item, so it only reports hover when it already was the hovered id on the previous frame: with the mouse resting on the cell the `HeaderHovered` fill (`0xCCFA9642`) appears on the third frame, over the row's `TableHeaderBg` band | `tables_header_hover` golden |
| Table header press | pressing a hovered header takes the active id until the button is released, so the cell is filled with `HeaderActive` (`0xFFFA9642`) for as long as it stays down | `tables_header_active` golden |
| Table hovered column and row | `TableGetHoveredColumn` reports the column whose clip holds the mouse (the column count past the last one) on the same frame, while `TableGetHoveredRow` is one frame behind; both use the height the table had on the previous frame for the hit test | `tables_hovered` golden |
| Table proportional stretch | `SizingStretchProp` weights each stretch column by the width its contents reached, so labels `A`, `BB` and `CCC` share the table 1:2:3 (44, 89 and 135 px); with no measurement yet the sum is zero and the NaN weight leaves every column at `MinColumnWidth` on the first frame | `tables_stretch_prop` golden |
| Table explicit row background | `TableSetBgColor(RowBg0, colour)` paints one row with that colour without the `RowBg` flag, and the next row returns to having no background | `tables_row_bg_color` golden |
| Table `TableNextColumn` without a row | calling it before any row opens row 0 and its first cell, so a table can be filled without ever calling `TableNextRow` | `tables_column_bounds` golden |
| Table cell background repetition | a second `TableSetBgColor(CellBg)` on the same cell replaces the first instead of stacking, while the next cell keeps its own colour | `tables_cell_bg_twice` golden |
| Table hovered column flag | `TableGetColumnFlags` carries `IsHovered` (`1 << 27`) on the column whose clip holds the mouse, set on the same frame `TableGetHoveredColumn` reports it and cleared on the rest | `tables_column_hovered_flag` golden |
| Table sort specs | a `Sortable` table exposes one spec per column declared with `DefaultSort` (ascending, in column order), `SpecsDirty` is set when the specs are built and cleared when they are handed out; a table that is not sortable returns none | `tables_sort_specs` golden |
| Table sort specs with `SortTristate` | with no `DefaultSort` the first sortable column becomes the initial spec, so the specs are never empty when they are first handed out; `SortTristate` only allows them to empty later | `tables_sort_tristate` golden |
| Table sorted column flag | `TableGetColumnFlags` carries `IsSorted` (`1 << 26`) on every column a sort spec points at, and the `DefaultSort` bit the column was declared with stays in its flags | `tables_column_sorted_flag` golden |
| Table sort arrow | a sortable column reserves `w_arrow = trunc(FontSize·0.65 + FramePadding.x)` at the right end of its cell and draws there the anti-aliased stroke `RenderArrow` makes — up for ascending, down for descending — before the label; a spec that is not the first one also draws its order number at 70 % alpha (`0xB3FFFFFF`, the reference's float rounding) and moves the arrow left by `ItemInnerSpacing.x + CalcTextSize(number).x`; a `NoSort` column draws nothing. The arrows are strokes that sample the atlas line table, which travels in the fixture | `tables_sort_arrow` golden |
| Table sort click | releasing the mouse over a header it was pressed on applies `TableGetColumnNextSortDirection`: the column cycles `[ascending, descending]` (`PreferSortDescending` swaps them, `SortTristate` appends "none"), an unsorted column starts at the first direction, and without Shift (or without `SortMulti`) every other column loses its order while this one takes order 0. The arrow is drawn before the click is handled, so the frame of the click still shows the old direction; `SpecsDirty` — the flag the caller reads — stays set until the caller clears it | `tables_sort_click` golden |
| Table multi-column sort | with `SortMulti`, a Shift+click appends the clicked column to the specs at `max(SortOrder) + 1` instead of replacing them, so a second header draws its order number and its own arrow; `SpecsDirty` and the single-spec rule stay as above | `tables_sort_multi` golden |
| Table inner scrolling window | `ScrollX`/`ScrollY` makes `BeginTableEx` build the rows in an inner child window with zero padding and border: its own draw list (the frame's draw data carries the child's list instead of the host's empty one), its rectangle clipped to the host's clip, and the row backgrounds drawn with `Bg0ClipRectForDrawCmd` — the **host** window's clip — so the background and the columns split into two commands when they differ. The content fits, so no scrollbar yet | `tables_scroll_child` golden (two lists, 36 vertices) |
| Table scrollbar | once the rows overflow the height the table asks for, the inner window's vertical bar turns on from the second frame: it is drawn while the host still owns the draw list, so it lands in the **host's** list with the host's clip as a second command, and its width is taken out of the table's inner clip. The grab is sized from the last row's bottom (`EndTable` writes the inner window's content extent as `ImCeil(RowPosY2)`) and drawn with `ScrollbarRounding` and the `ScrollbarBg`/`ScrollbarGrab` colours | `tables_scroll_bar` golden (3 frames: the host goes to 48 vtx / 174 idx with a 144-element command, the child stays at 20 vtx / 30 idx) |
| Table scroll wheel | the wheel over a scrolling table scrolls its inner window by five font sizes, capped at two thirds of the inner height. The clamp uses the `ScrollMax` the window had at its **previous** `Begin`, because the wheel runs in `NewFrame` before `Begin` refreshes it, so the first notch after the mouse arrives is eaten. The rows start at the inner window's content origin, which the scroll has already moved, while the table's own rectangle stays on the window | `tables_scroll_wheel` golden (6 frames: one notch is 53 px, the second notch is the one that moves, and a wheel with the mouse away from the table does nothing) |
| Table scrollbar drag | pressing the table's grab and dragging it seeks the inner window the same way a window bar does, and a click outside the grab seeks straight to that point; both reuse the window scrollbar's interaction, the click landing is relative to the frame's grab | `tables_scroll_drag` golden (13 frames: the press does not move, dragging to 110 gives 43 px, to 130 hits the 73 px maximum, and the click in the track seeks absolutely) |
| Table row background width | the alternating `RowBg` band spans the table's whole work width (x 48..432 in a 400-wide window at (40,40)), not only the first column, and the header keeps its own band; the same rule holds with one and with two columns | `tables_rowbg_two_columns` golden (two fixed columns of 60 and 80, a header row and four 20 px rows) |
| Table column hiding | `TableSetColumnEnabled(n, false)` hides a column from the layout that runs in the same frame (the layout is lazy, so the header row triggers it), the hidden column takes no width and leaves the enabled chain, and the header row skips it. `TableNextColumn` still moves onto it and returns `false` instead of skipping it, and the request survives because the port keeps it across the per-frame rebuild of the table | `tables_column_enabled` golden (6 frames: the middle column hidden at frame 2 and back at frame 4, with the flags, the reflowed cells and the row walk) |
| Text wrapping | `PushTextWrapPos` sets a wrap position on the window (`0` means its work width) and `TextWrapped` pushes one when none is set. `CalcWordWrapPosition` breaks on blanks and punctuation and cuts a word that cannot fit, blanks at a break are skipped, and both `CalcTextSize` and the render take one line height per line. The port keeps the wrap position in the window and restores it with the pop | `text_wrapped` golden (two frames: a `Text` wrapped at 80 px and a `TextWrapped` at the work width, with the cursor after each and the whole list) |
| Menu item check mark | a vertical menu row with `selected` paints the tick of `RenderCheckMark` in the mark column: three points stroked at `max(size/5, 1)` with AA line ends, moved a quarter thickness and sized `FontSize*0.866`, placed at `offset_mark + stretch + FontSize*0.40` | `menu_item_check` golden (a popup with a checked and an unchecked row; the fixture carries the line rows for the AA stroke) |
| Settings file | `SaveIniSettingsToMemory` writes the window section: one `[Window][name]` entry per window in creation order, its `Pos` and `Size` truncated to integers, `Collapsed=1` when collapsed, the optional `LastUsed=yyyymmdd` from the session date the application hands in, and a blank line after each entry | `ini_save` golden (two windows with their position and size; the harness's `Debug##Default` window is filtered on both sides) + the `LastUsed` unit test |
| Groups | `BeginGroup` saves the layout state (cursor, its maximum, the line start and height, the previous item's box) and starts measuring from its own cursor; `EndGroup` builds the box from the furthest point its contents reached, restores the state and enters that box as one item, so the next row starts below the whole group | `group` golden (A, a group with B and C, then D, with the group's item rect and the cursor after it) |
| Frame-padded text | `AlignTextToFramePadding` lowers the text of the current line by `FramePadding.y` (the offset `TextEx` adds to the cursor when it draws) and grows the line to `FontSize + FramePadding.y*2`, which is a framed widget's height; the item itself still starts at the cursor | `align_text_frame_padding` golden (A, then on the same line the alignment and B: the text sits 3 px lower and the line is 19 tall) |
| Indent | `Indent`/`Unindent` move the line start and the cursor by `IndentSpacing` (21) or by the width given, so the rows below start offset and come back | `layout_indent` golden (A, indented B, C back at the margin, a 10 px indented D and E) |
| Window queries | `IsWindowFocused`, `IsWindowHovered`, `IsWindowCollapsed` and `IsWindowAppearing` read the window that is current: the focused one is the window the last `FocusWindow` raised, the hovered one is the window under the mouse, a collapsed one is reported so, and a window that was not submitted on the previous frame is appearing | `windows_queries` golden (two overlapping windows: both appear and focus on their first frame, B keeps the focus, the mouse hovers A, and the click on A focuses it one frame later) |
| Capture flags | `io.want_capture_mouse` is set when a window is hovered or a button is held (a press that started on a window keeps the mouse, `io.mouse_down_owned`), or when a popup is open; `io.want_capture_keyboard` follows the active item, so a held button takes the keyboard on the frame after the press; both are computed at the start of the frame, like the reference | `frame_capture` golden (idle, hover, press, release and idle again, with the two flags per frame) |
| Table settings | the table section of `SaveIniSettingsToMemory`: `[Table][0x%08X,count]` with the table id, `RefScale` when a fixed column exists, and one `Column n` row per column with the fields `SaveFlags` keeps (a flag survives only when the data deviates from what `TableSetupColumn` asked for), then the column `ID`, which is `ImHashStr(label)` with no seed | `table_ini_save` golden (a `Hideable` table with its second column hidden) |
| Multi-line text | `CalcTextSize` adds one line height per `\n`, skips `\r` and does not count a trailing newline (`"A\n"` is one line tall, `"\n"` too), while the renderer returns the pen to the start x one line down so a text with newlines draws on several lines | `text_newlines` golden (six measured texts plus a two-line `A\nB`) |
| Input queue | `io.add_input_character` and `io.add_input_characters_utf8` queue code points for the next frame, the `InputText` of that frame inserts them at the cursor and empties the queue when it takes them (not at the end of the frame), so a UTF-8 string typed by a backend lands before the text that was already there | `ime_input_queue` golden (idle, click, two accented characters queued, and the buffer and queue per frame) |
| Input label | an `InputText` that nobody clicked draws the caller value inside the frame and, to the right of it at `frame.Max.x + ItemInnerSpacing.x`, the label, with the text colour and the list's own clip | `input_text_label` golden (an inactive field with the value `A` and a visible label `T`) |
| Size constraints | `SetNextWindowSize` queues the size the next `Begin` reads, and `SetNextWindowSizeConstraints` clamps each axis to `[min, max]` when both bounds are given, leaves the axis as it was when either is negative, and truncates the result, so a 400x300 request on a 100..250 by 80..160 window becomes 250x160 | `window_size_constraints` golden (a clamped request, a raised one and an unconstrained frame) |
| Window position | `set_next_window_pos` places the window on the next `Begin`; `set_next_window_pos_first_use_ever` only does it while the window has no stored state, so asking again does not move it, which is `ImGuiCond_FirstUseEver` | `window_pos_cond` golden (first use, a second first-use request that is ignored, an unconditional move and another ignored first-use) |
| Table column reorder | with `Reorderable`, a held header dragged past its edge queues the display position of the neighbour it crossed; the next `BeginTable` applies the move (`TableSetColumnDisplayOrder` shifting the columns in between, clamped by `NoReorder`), the layout chain follows the display order, and the header keeps `ReorderColumn` while the mouse holds it, which also suppresses the click that would sort it. The draw channels stay in **index** order (that is how the reference allocates and merges them), while the borders follow the display order | `tables_reorder` golden (two moves: B before A, then C before A) |
| Table API after `EndTable` | every getter answers without a table: `TableGetRowIndex` and `TableGetColumnIndex` report 0, the count 0, the hovered column and row -1, the column flags 0, and there are no sort specs | `tables_after_end` golden |

The conformance driver is compiled with `/DIMGUI_DISABLE_SSE`: the reference's default `ImRsqrtPrecise` uses the SSE reciprocal-square-root estimate, whose last bits depend on the CPU model, which would make every AA golden machine-specific. Both sides take the exact `1/sqrt` path instead.

Provisional, **not** parity-checked: everything else. In particular a circle whose radius is past
`ArcFastRadiusCutoff`, or one asked for an explicit segment count, goes through `cos`/`sin` (the
reference's `_PathArcToN`), which no golden pins yet; the baked corner textures for rounded widget
frames (a second drawing path next to the geometric one), text wrapping and clipping, and every
widget beyond the ones listed above are not implemented yet.

## Commands

```sh
cargo test          # unit tests + golden dump comparison
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## The oracle (constants and layout)

`tools/oracle/build.bat` compiles `imgui.cpp` and friends with MSVC and runs a probe that prints the
version, struct sizes and offsets, and hash values. Its output is what the Rust unit tests assert.
When you add a case, add it to the probe first and let the reference decide the expected value.

## The conformance harness (geometry)

`tools/conformance/driver.cpp` runs a scenario against the reference and prints a deterministic
dump: floats as raw bit patterns, LF only, one line per vertex and index. The Rust side must
reproduce it exactly.

```powershell
# builds the driver, regenerates the golden from the reference, and proves the
# comparison can fail (a one-bit mutation must be detected)
rust\tools\conformance\gen-golden.ps1

cargo test -p oxidized-imgui-conformance   # compares against the stored golden
```

The golden files are committed with `-text` so no checkout can convert their line endings. CI runs
the Rust comparison only; the C++ driver needs Windows and the Visual Studio C++ toolchain, and is
run locally when a scenario is added or the upstream pin changes.

Adding a scenario means, in this order: add it to `driver.cpp`, add the same calls to `scenarios` in
`oxidized-imgui-conformance`, capture the golden, and only then make the Rust match. If the Rust
already produces the golden without changes, the scenario proves less than it looks.

### Building the driver by hand

`gen-golden.ps1` builds it for a batch. When the discipline is one unit per change — which is how this
port was written — build the one scenario directly. The toolchain has to be put on the environment by
hand, because the MSVC installer does not do it for a bare shell:

```powershell
$vc = "C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Tools\MSVC\14.44.35207"
$kits = "C:\Program Files (x86)\Windows Kits\10"
$env:PATH = "$vc\bin\Hostx64\x64;$env:PATH"
$env:INCLUDE = "$vc\include;$kits\Include\10.0.26100.0\ucrt;$kits\Include\10.0.26100.0\um;$kits\Include\10.0.26100.0\shared"
$env:LIB = "$vc\lib\x64;$kits\Lib\10.0.26100.0\ucrt\x64;$kits\Lib\10.0.26100.0\um\x64"
cd rust\tools\conformance
cmd /c "cl /nologo /std:c++17 /EHsc /DIMGUI_DISABLE_SSE /I""<repo>"" driver.cpp ""<repo>\imgui.cpp"" ""<repo>\imgui_draw.cpp"" ""<repo>\imgui_tables.cpp"" ""<repo>\imgui_widgets.cpp"" /Fe:out\driver.exe /Fo:out\ 2>&1"
out\driver.exe <scenario> "<repo>\rust\crates\oxidized-imgui-conformance\tests\fixtures\<scenario>.glyphs.txt"
```

**The second argument is the fixture path, and leaving it out is silent.** The driver still runs and
still prints the dump, but it writes no fixture, so the port loads a stale one or none and the diff
blames the widget. `argv[1]` alone is not enough.

**`gen-golden.ps1` is never run whole.** It rebuilds every golden, so one wrong scenario rewrites the
whole suite and hides which change broke what. Capture one scenario, look at the diff, and keep the
rest untouched.

### The rules that are not obvious

Every one of these cost at least one reverted round, so they are a checklist rather than advice.

**The fixture must bake every glyph the scenario writes.** A scenario that draws `"true"` needs `t`,
`r`, `u` and `e` in the bake list, not just the label's first letter; a missing glyph draws less text
and the diff is a wall of lines. The same goes for `"1.000"`: the decimal point has to be baked.

**A scenario that strokes anti-aliased lines needs the line table.** `Context::set_line_uv_lines`
with the table from the fixture (`line <n> <bits> ...` rows) is enough for lines; without it any
polyline panics, and so does every *other* scenario that calls the same widget. Check who else calls
the widget before adding the scenario, which is what a widget stub hides for rounds.

**In a table, set widths before the first row and dump after `EndTable`.** `TableSetColumnWidth`
asserts once the layout is locked, and a dump taken inside `BeginTable` only sees the *active channel*
of the draw-list splitter, so it is not comparable with the merged list every other scenario dumps.

**Empty labels need an ID.** `PlotLines("")` asserts at the root of a window; `"##plot"` is the label
that has an ID but draws nothing.

**Write the golden with LF.** `Set-Content` writes CRLF and every line then differs.

**Do not add a scenario for a setter.** `set_mouse_cursor` followed by `mouse_cursor` prints back the
value that was just written: that is a tautology, not a verification. If the only thing a scenario
could assert is that a field holds what was assigned, it does not earn a golden.

**Check what the scenario gives the port before blaming the port.** Three rounds went to the
anti-aliased tessellation, which turned out to be correct: the scenario was handing `set_line_uv_lines`
a placeholder table, so the port asked for uv `(0,0)` where the reference read a real texel. The fix
was `parse_line_uvs(&text)`. When a diff points at geometry, first print what the scenario feeds in.

**Read the parameters a function is entered with.** The histogram was off by one bar for two rounds of
hypotheses about the *loop body*. The answer was in the prologue: `res_w` and `item_count` carry a
`-1` only when the plot is the line type, and the port subtracted for both. Before measuring the
output, read how many times the code is entered and with what.

**The style default is not always the one you assume.** `Image` drew a one pixel border for a year of
rounds because the port used `ImageBorderSize = 1`. The reference default is **0**, so the widget is a
bare quad. Read the style field's default in `imgui.cpp`, not the paragraph about it.

**A widget can be a stub behind a golden that only checks interaction.** `checkbox` had no drawing at
all behind a golden of numbers, and `slider_float` had a golden that dumped hover, active and the value
but never a vertex. Before calling a widget verified, look at *which part* of its behaviour the golden
compares: `Get-ChildItem tests\golden\*.txt | Where-Object { (Get-Content $_.FullName -Raw) -notmatch 'vtx_count' }`
lists every scenario that does not compare drawing.

### The widget families with a golden

Sliders (`slider_float`, `slider_int`, `slider_angle`, one shared `slider_scalar` body), inputs
(`input_text`, `input_int`, `input_float`), buttons (`button`, `color_button`, `checkbox`,
`checkbox_flags`, `radio_button`, `selectable`, `menu_item`), plots (`plot_lines`, `plot_histogram`),
tables (widths, auto widths, row flags, the setup API), windows (position, size, constraints, resize,
autofit), `progress_bar`, `combo`, `image`, and the `value_*` helpers. Every one of them is byte-exact
against the C++ tree; the parked list is down to `tab_bar`, rejected by size (686 lines, four to six
rounds) with the count written in `docs/TRASPASO.md`.

### Choosing what to verify next

Measure, do not remember: list the public functions of the port, cross them with the scenarios that
exist, and look at what is left. The last time this was run, the remaining 24 were all accessors and
one-line setters, which is how the inventory was closed rather than how it was guessed. Two tests keep
the corpus honest in both directions: every scenario has a golden, and every golden has a scenario.
