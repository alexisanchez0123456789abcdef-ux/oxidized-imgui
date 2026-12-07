//! `ImGuiDebugLogFlags_` and the debug log the debug windows read: the reference's `g.DebugLogFlags`,
//! `g.DebugLogBuf` and `g.DebugLogIndex`, and the `IMGUI_DEBUG_LOG_XXX` macros that feed them.
//!
//! Each event type has its own bit; a line is only recorded when its bit is on, which is what makes the
//! debug log cheap when nobody is watching it. The three output bits send the line elsewhere as well and
//! are not modelled here, because a crate has no TTY of its own.

/// `ImGuiDebugLogFlags_EventError`: an error submitted by `IM_ASSERT_USER_ERROR`.
pub const EVENT_ERROR: u32 = 1 << 0;
/// `ImGuiDebugLogFlags_EventActiveId`.
pub const EVENT_ACTIVE_ID: u32 = 1 << 1;
/// `ImGuiDebugLogFlags_EventFocus`.
pub const EVENT_FOCUS: u32 = 1 << 2;
/// `ImGuiDebugLogFlags_EventPopup`.
pub const EVENT_POPUP: u32 = 1 << 3;
/// `ImGuiDebugLogFlags_EventNav`.
pub const EVENT_NAV: u32 = 1 << 4;
/// `ImGuiDebugLogFlags_EventClipper`.
pub const EVENT_CLIPPER: u32 = 1 << 5;
/// `ImGuiDebugLogFlags_EventSelection`.
pub const EVENT_SELECTION: u32 = 1 << 6;
/// `ImGuiDebugLogFlags_EventIO`.
pub const EVENT_IO: u32 = 1 << 7;
/// `ImGuiDebugLogFlags_EventFont`.
pub const EVENT_FONT: u32 = 1 << 8;
/// `ImGuiDebugLogFlags_EventInputRouting`.
pub const EVENT_INPUT_ROUTING: u32 = 1 << 9;
/// `ImGuiDebugLogFlags_EventDocking`.
pub const EVENT_DOCKING: u32 = 1 << 10;
/// `ImGuiDebugLogFlags_EventViewport`.
pub const EVENT_VIEWPORT: u32 = 1 << 11;
/// `ImGuiDebugLogFlags_EventTable`.
pub const EVENT_TABLE: u32 = 1 << 12;

/// `ImGuiDebugLogFlags_EventMask_`: every event bit, and nothing else.
pub const EVENT_MASK: u32 = EVENT_ERROR
    | EVENT_ACTIVE_ID
    | EVENT_FOCUS
    | EVENT_POPUP
    | EVENT_NAV
    | EVENT_CLIPPER
    | EVENT_SELECTION
    | EVENT_IO
    | EVENT_FONT
    | EVENT_INPUT_ROUTING
    | EVENT_DOCKING
    | EVENT_VIEWPORT
    | EVENT_TABLE;

/// `ImGuiDebugLogFlags_OutputToTTY`: also sent to the terminal.
pub const OUTPUT_TO_TTY: u32 = 1 << 20;
/// `ImGuiDebugLogFlags_OutputToDebugger`: also sent to the debugger's console.
pub const OUTPUT_TO_DEBUGGER: u32 = 1 << 21;
/// `ImGuiDebugLogFlags_OutputToTestEngine`: also sent to the test engine.
pub const OUTPUT_TO_TEST_ENGINE: u32 = 1 << 22;
