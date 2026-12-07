//! The debug log: a line is only recorded when its event bit is on, and the index follows the buffer.

use oxidized_imgui::{Context, debug_log};

#[test]
fn a_line_is_recorded_only_when_its_event_is_on() {
    let mut ctx = Context::new();
    // Nothing is on by default, so nothing is recorded.
    assert_eq!(ctx.debug_log_flags(), 0);
    ctx.debug_log_line(debug_log::EVENT_IO, "ignored\n");
    assert_eq!(ctx.debug_log_text(), "");

    ctx.set_debug_log_flags(debug_log::EVENT_IO);
    ctx.debug_log_line(debug_log::EVENT_IO, "first\n");
    ctx.debug_log_line(debug_log::EVENT_NAV, "still off\n");
    ctx.debug_log_line(debug_log::EVENT_IO, "second\n");
    assert_eq!(ctx.debug_log_text(), "first\nsecond\n");
    // Two lines, and the index knows where each starts.
    assert_eq!(ctx.debug_log_index().line_count(), 2);
    assert_eq!(
        ctx.debug_log_index().line_begin(ctx.debug_log_text(), 0),
        "first\nsecond\n"
    );
    assert_eq!(
        ctx.debug_log_index().line_begin(ctx.debug_log_text(), 1),
        "second\n"
    );

    ctx.clear_debug_log();
    assert_eq!(ctx.debug_log_text(), "");
    assert_eq!(ctx.debug_log_index().line_count(), 0);
}

#[test]
fn the_event_mask_covers_every_event_bit_and_nothing_else() {
    let mut bits = 0;
    for bit in [
        debug_log::EVENT_ERROR,
        debug_log::EVENT_ACTIVE_ID,
        debug_log::EVENT_FOCUS,
        debug_log::EVENT_POPUP,
        debug_log::EVENT_NAV,
        debug_log::EVENT_CLIPPER,
        debug_log::EVENT_SELECTION,
        debug_log::EVENT_IO,
        debug_log::EVENT_FONT,
        debug_log::EVENT_INPUT_ROUTING,
        debug_log::EVENT_DOCKING,
        debug_log::EVENT_VIEWPORT,
        debug_log::EVENT_TABLE,
    ] {
        assert_eq!(debug_log::EVENT_MASK & bit, bit, "the mask misses a bit");
        assert_eq!(bits & bit, 0, "a bit repeats");
        bits |= bit;
    }
    assert_eq!(bits, debug_log::EVENT_MASK);
    // The three output bits sit above the event ones and are not part of the mask.
    assert_eq!(debug_log::EVENT_MASK & debug_log::OUTPUT_TO_TTY, 0);
    assert_eq!(debug_log::EVENT_MASK & debug_log::OUTPUT_TO_DEBUGGER, 0);
    assert_eq!(debug_log::EVENT_MASK & debug_log::OUTPUT_TO_TEST_ENGINE, 0);
}
