# Builds the reference driver, stores its dumps as the golden files, and proves the comparison can
# fail: a single mutated bit must be detected. Windows + Visual Studio C++ Build Tools.
$ErrorActionPreference = 'Stop'

# Make sure the rustup shims are reachable even when the calling shell lacks them.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path $cargoBin) { $env:PATH = "$cargoBin;$env:PATH" }

$scenarios = @('prim_rect_uv', 'prim_rect', 'rect_filled', 'line_h', 'window_layout', 'io_mouse_events', 'io_keyboard_events', 'io_text_events', 'font_metrics', 'text_clip', 'input_text', 'input_text_edit', 'input_text_clipboard', 'input_text_mouse_undo', 'clip_stack', 'cmd_split', 'text_draw', 'button', 'widgets_basic', 'slider_basic', 'slider_label', 'style_defaults', 'aa_rect', 'aa_round_rect', 'aa_line', 'aa_strokes', 'aa_bevel', 'arc_steps', 'bezier_points', 'aa_polyline', 'aa_border', 'rect_stroke', 'tables_borders_outer', 'tables_names', 'tables_column_flags', 'tables_next_column', 'tables_hovered', 'tables_row_bg_color', 'tables_column_bounds', 'tables_cell_bg_twice', 'tables_column_hovered_flag', 'tables_sort_specs', 'tables_sort_tristate', 'tables_reorder', 'tables_scroll_child', 'tables_scroll_bar', 'tables_scroll_wheel', 'tables_scroll_drag', 'tables_rowbg_two_columns', 'tables_column_enabled', 'tables_column_width', 'text_link', 'about_window', 'child_scroll_flags', 'text_wrapped', 'menu_item_check', 'ini_save', 'group', 'align_text_frame_padding', 'layout_indent', 'windows_queries', 'frame_capture', 'table_ini_save', 'text_newlines', 'ime_input_queue', 'input_text_label', 'window_size_constraints', 'window_pos_cond', 'tables_borders_scroll', 'tables_sort_multi', 'tables_sort_arrow', 'tables_sort_click', 'tables_column_sorted_flag', 'tables_after_end', 'button_draw', 'window_bg', 'window_border', 'window_title', 'window_icons', 'window_icons_states', 'window_icons_drag', 'windows_order', 'windows_move', 'windows_focus', 'windows_collapse_api', 'windows_set_pos', 'windows_set_size', 'separator', 'separator_text', 'menu_bar_separator', 'disabled', 'bullet', 'progress_bar', 'text_colors', 'label_text', 'bullet_text', 'separator_text_empty', 'spacing', 'new_line', 'indent', 'invisible_button', 'windows_set_collapsed', 'windows_set_focus', 'cursor_pos', 'window_bg_alpha', 'item_heights', 'cursor_pos_xy', 'item_width', 'content_avail', 'style_color', 'style_var', 'style_var_alpha', 'calc_text_size', 'set_next_item_open', 'close_current_popup', 'small_button', 'user_guide', 'same_line_offset', 'arrow_button', 'rect_filled_aa', 'progress_bar_indeterminate', 'window_scroll', 'window_scrollbar', 'window_scrollbar_drag', 'window_wheel', 'window_autosize', 'window_autosize_change', 'window_wheel_lock', 'window_hscrollbar', 'window_scrollbar_page', 'window_min_size', 'window_resize_grips', 'window_resize_drag', 'window_resize_edges', 'window_resize_cursor', 'window_resize_autofit', 'collapsing_header', 'tree_node', 'child_region', 'selectable', 'popup', 'popup_click', 'combo', 'tooltip', 'menu_bar', 'submenu', 'cmd_offsets', 'scene_window_button', 'button_states', 'button_border')

$conformance = $PSScriptRoot
$root   = (Resolve-Path "$conformance\..\..\..").Path
$outDir = Join-Path $conformance 'out'
$golden = Join-Path $root 'rust\crates\oxidized-imgui-conformance\tests\golden'
New-Item -ItemType Directory -Force -Path $outDir, $golden | Out-Null

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (-not (Test-Path $vswhere)) { throw 'vswhere not found: install Visual Studio C++ Build Tools' }
$inst = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $inst) { throw 'no Visual Studio C++ toolchain found' }
$vcvars = Join-Path $inst 'VC\Auxiliary\Build\vcvars64.bat'

$bat = Join-Path $outDir 'build.bat'
@"
@echo off
call "$vcvars" >nul 2>&1
cd /d "$outDir"
cl /nologo /std:c++17 /EHsc /DIMGUI_DISABLE_SSE /I"$root" "$conformance\driver.cpp" "$root\imgui.cpp" "$root\imgui_draw.cpp" "$root\imgui_tables.cpp" "$root\imgui_widgets.cpp" "$root\imgui_demo.cpp" /Fe:driver.exe
"@ | Set-Content -Path $bat -Encoding ascii

& cmd /c $bat 2>&1 | Select-Object -Last 2
$driver = Join-Path $outDir 'driver.exe'
if (-not (Test-Path $driver)) { throw 'driver build failed' }

function Compare-Bytes([string]$a, [string]$b) {
    $ba = [IO.File]::ReadAllBytes($a)
    $bb = [IO.File]::ReadAllBytes($b)
    if ($ba.Length -ne $bb.Length) { return "length differs: $($ba.Length) vs $($bb.Length)" }
    for ($i = 0; $i -lt $ba.Length; $i++) {
        if ($ba[$i] -ne $bb[$i]) { return "first difference at byte $i" }
    }
    return $null
}

$fixtures = Join-Path $root 'rust\crates\oxidized-imgui-conformance\tests\fixtures'
New-Item -ItemType Directory -Force -Path $fixtures | Out-Null

# Scenarios whose inputs the reference can only supply from its own process: the glyph table and
# the atlas line-texture table are only stable inside the run that produced the golden.
$fixture_names = @{
    'text_draw'           = 'text_draw.glyphs.txt'
    'button_draw'         = 'button_draw.glyphs.txt'
    'window_title'        = 'window_title.glyphs.txt'
    'scene_window_button' = 'scene_window_button.glyphs.txt'
    'button_states'       = 'button_states.glyphs.txt'
    'button_border'       = 'button_border.glyphs.txt'
    'aa_strokes'          = 'aa_strokes.lineuvs.txt'
    'aa_circles'          = 'aa_circles.lineuvs.txt'
    'tables_basic'        = 'tables_basic.glyphs.txt'
    'tables_headers'      = 'tables_headers.glyphs.txt'
    'tables_rowbg'        = 'tables_rowbg.glyphs.txt'
    'tables_cellbg'       = 'tables_cellbg.glyphs.txt'
    'tables_borders'      = 'tables_borders.glyphs.txt'
    'tables_row_height'   = 'tables_row_height.glyphs.txt'
    'tables_stretch_prop' = 'tables_stretch_prop.glyphs.txt'
    'tables_header_id'    = 'tables_header_id.glyphs.txt'
    'tables_clip'         = 'tables_clip.glyphs.txt'
    'tables_auto_width'   = 'tables_auto_width.glyphs.txt'
    'tables_header_inrow' = 'tables_header_inrow.glyphs.txt'
    'tables_rowbg_headers' = 'tables_rowbg_headers.glyphs.txt'
    'tables_header_hover'  = 'tables_header_hover.glyphs.txt'
    'tables_header_active' = 'tables_header_active.glyphs.txt'
    'tables_sort_arrow'   = 'tables_sort_arrow.fixture.txt'
    'tables_sort_click'   = 'tables_sort_click.fixture.txt'
    'tables_reorder'      = 'tables_reorder.fixture.txt'
    'tables_sort_multi'   = 'tables_sort_multi.fixture.txt'
    'tables_scroll_child' = 'tables_scroll_child.glyphs.txt'
    'tables_scroll_bar'   = 'tables_scroll_bar.glyphs.txt'
    'tables_scroll_wheel' = 'tables_scroll_wheel.glyphs.txt'
    'tables_scroll_drag'  = 'tables_scroll_drag.glyphs.txt'
    'tables_rowbg_two_columns' = 'tables_rowbg_two_columns.glyphs.txt'
    'tables_column_enabled' = 'tables_column_enabled.glyphs.txt'
    'text_wrapped'        = 'text_wrapped.glyphs.txt'
    'menu_item_check'     = 'menu_item_check.fixture.txt'
    'ini_save'            = 'ini_save.glyphs.txt'
    'group'               = 'group.glyphs.txt'
    'align_text_frame_padding' = 'align_text_frame_padding.glyphs.txt'
    'layout_indent'       = 'layout_indent.glyphs.txt'
    'windows_queries'     = 'windows_queries.glyphs.txt'
    'frame_capture'       = 'frame_capture.glyphs.txt'
    'table_ini_save'     = 'table_ini_save.glyphs.txt'
    'text_newlines'      = 'text_newlines.glyphs.txt'
    'ime_input_queue'    = 'ime_input_queue.fixture.txt'
    'input_text_label'   = 'input_text_label.glyphs.txt'
    'window_size_constraints' = 'window_size_constraints.glyphs.txt'
    'window_pos_cond'   = 'window_pos_cond.glyphs.txt'
    'tables_borders_scroll' = 'tables_borders_scroll.glyphs.txt'
    'tables_stretch'      = 'tables_stretch.glyphs.txt'
    'tables_stretch_weights' = 'tables_stretch_weights.glyphs.txt'
    'tables_set_column'   = 'tables_set_column.glyphs.txt'
    'window_resize_edges' = 'window_resize_edges.lineuvs.txt'
    'window_resize_cursor' = 'window_resize_cursor.lineuvs.txt'
    'collapsing_header'   = 'collapsing_header.fixture.txt'
    'tree_node'           = 'tree_node.fixture.txt'
    'child_region'        = 'child_region.glyphs.txt'
    'selectable'          = 'selectable.glyphs.txt'
    'popup'               = 'popup.glyphs.txt'
    'popup_click'         = 'popup_click.glyphs.txt'
    'combo'               = 'combo.glyphs.txt'
    'tooltip'             = 'tooltip.glyphs.txt'
    'text_clip'           = 'text_clip.glyphs.txt'
    'input_text'          = 'input_text.glyphs.txt'
    'input_text_edit'     = 'input_text_edit.glyphs.txt'
    'input_text_clipboard' = 'input_text_clipboard.glyphs.txt'
    'input_text_mouse_undo' = 'input_text_mouse_undo.glyphs.txt'
    'menu_bar'            = 'menu_bar.glyphs.txt'
    'submenu'             = 'submenu.glyphs.txt'
    'window_icons'        = 'window_icons.fixture.txt'
    'window_icons_states' = 'window_icons_states.fixture.txt'
    'window_icons_drag'   = 'window_icons_drag.fixture.txt'
    'windows_order'       = 'windows_order.glyphs.txt'
    'windows_focus'       = 'windows_focus.glyphs.txt'
    'windows_collapse_api' = 'windows_collapse_api.glyphs.txt'
    'windows_set_pos'     = 'windows_set_pos.glyphs.txt'
    'windows_set_size'    = 'windows_set_size.glyphs.txt'
    'separator'           = 'separator.glyphs.txt'
    'separator_text'      = 'separator_text.glyphs.txt'
    'menu_bar_separator'  = 'menu_bar_separator.glyphs.txt'
    'disabled'            = 'disabled.glyphs.txt'
    'bullet'              = 'bullet.glyphs.txt'
    'progress_bar'        = 'progress_bar.glyphs.txt'
    'text_colors'         = 'text_colors.glyphs.txt'
    'label_text'          = 'label_text.glyphs.txt'
    'bullet_text'         = 'bullet_text.glyphs.txt'
    'separator_text_empty' = 'separator_text_empty.glyphs.txt'
    'spacing'             = 'spacing.glyphs.txt'
    'new_line'            = 'new_line.glyphs.txt'
    'indent'              = 'indent.glyphs.txt'
    'invisible_button'    = 'invisible_button.glyphs.txt'
    'windows_set_collapsed' = 'windows_set_collapsed.glyphs.txt'
    'windows_set_focus'   = 'windows_set_focus.glyphs.txt'
    'cursor_pos'          = 'cursor_pos.glyphs.txt'
    'window_bg_alpha'     = 'window_bg_alpha.glyphs.txt'
    'item_heights'        = 'item_heights.glyphs.txt'
    'cursor_pos_xy'       = 'cursor_pos_xy.glyphs.txt'
    'item_width'          = 'item_width.glyphs.txt'
    'content_avail'       = 'content_avail.glyphs.txt'
    'style_color'         = 'style_color.glyphs.txt'
    'style_var'           = 'style_var.glyphs.txt'
    'style_var_alpha'     = 'style_var_alpha.glyphs.txt'
    'calc_text_size'      = 'calc_text_size.glyphs.txt'
    'slider_label'        = 'slider_label.glyphs.txt'
    'set_next_item_open'  = 'set_next_item_open.glyphs.txt'
    'close_current_popup' = 'close_current_popup.glyphs.txt'
    'small_button'        = 'small_button.glyphs.txt'
    'same_line_offset'    = 'same_line_offset.glyphs.txt'
    'user_guide'          = 'user_guide.glyphs.txt'
    'tables_column_width' = 'tables_column_width.glyphs.txt'
    'text_link'           = 'text_link.glyphs.txt'
    'about_window'        = 'about_window.glyphs.txt'
    'child_scroll_flags'  = 'child_scroll_flags.glyphs.txt'
    'arrow_button'        = 'arrow_button.glyphs.txt'
    'rect_filled_aa'      = 'arrow_button.glyphs.txt'
    'progress_bar_indeterminate' = 'progress_bar_indeterminate.glyphs.txt'
}

foreach ($name in $scenarios) {
    $dump = Join-Path $outDir "dump-$name.txt"
    if ($fixture_names.ContainsKey($name)) {
        $fixture = Join-Path $fixtures $fixture_names[$name]
        & cmd /c "`"$driver`" $name `"$fixture`" > `"$dump`""
    } else {
        & cmd /c "`"$driver`" $name > `"$dump`""
    }
    if ($LASTEXITCODE -ne 0) { throw "driver failed for $name : $LASTEXITCODE" }

    $actual = Join-Path $outDir "rust-$name.txt"
    Push-Location (Join-Path $root 'rust')
    & cmd /c "cargo run -q -p oxidized-imgui-conformance --bin conformance-dump -- $name > `"$actual`""
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { throw "cargo run failed for $name : $code" }

    $diff = Compare-Bytes $dump $actual
    if ($diff) { throw "FAIL [$name]: Rust dump does not match the reference ($diff)" }

    Copy-Item $dump (Join-Path $golden "$name.txt") -Force
    Write-Host "PASS [$name]: matches the reference ($((Get-Item $dump).Length) bytes)"
}

# Negative test: one flipped bit must be caught, otherwise the comparison proves nothing.
$base = Join-Path $outDir 'dump-prim_rect.txt'
$text = [IO.File]::ReadAllText($base)
$needle = 'pos 41200000'
if (-not $text.Contains($needle)) { throw "FAIL: cannot find '$needle' to mutate" }
$mutated = Join-Path $outDir 'mutated.txt'
$text.Replace($needle, 'pos 41200001') | Set-Content -Path $mutated -NoNewline -Encoding ascii
$actualPrim = Join-Path $outDir 'rust-prim_rect.txt'
$diff = Compare-Bytes $mutated $actualPrim
if (-not $diff) { throw 'FAIL: the comparison did not detect a one-bit difference' }
Write-Host "PASS [negative]: one-bit mutation detected ($diff)"

