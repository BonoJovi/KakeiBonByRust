use super::keep_user_window_state;

// The window fit runs on every page load. It used to unmaximize the
// window first, so a maximized window dropped back to its default size
// on every screen change.
#[test]
fn should_leave_the_window_alone_when_it_is_maximized_or_fullscreen() {
    assert!(keep_user_window_state(true, false));
    assert!(keep_user_window_state(false, true));
    assert!(keep_user_window_state(true, true));
}

#[test]
fn should_fit_the_window_when_it_is_neither_maximized_nor_fullscreen() {
    assert!(!keep_user_window_state(false, false));
}
