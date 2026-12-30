use super::*;

fn no_env(_key: &str) -> Option<String> {
    None
}

fn windows_terminal(key: &str) -> Option<String> {
    (key == "WT_SESSION").then(|| "guid".to_owned())
}

#[test]
fn windows_terminal_is_told_apart_by_its_window_class_and_session_variable() {
    assert_eq!(
        terminal_kind(
            Platform::Windows,
            &no_env,
            Some(PSEUDO_CONSOLE_WINDOW_CLASS)
        ),
        TerminalKind::WindowsTerminal
    );
    assert_eq!(
        terminal_kind(
            Platform::Windows,
            &windows_terminal,
            Some(PSEUDO_CONSOLE_WINDOW_CLASS)
        ),
        TerminalKind::WindowsTerminal
    );
    assert_eq!(
        terminal_kind(
            Platform::Windows,
            &windows_terminal,
            Some(CLASSIC_CONSOLE_WINDOW_CLASS)
        ),
        TerminalKind::ClassicConsole
    );
    assert_eq!(
        terminal_kind(
            Platform::Windows,
            &no_env,
            Some(CLASSIC_CONSOLE_WINDOW_CLASS)
        ),
        TerminalKind::ClassicConsole
    );
    assert_eq!(
        terminal_kind(Platform::Windows, &windows_terminal, None),
        TerminalKind::WindowsTerminal
    );
    assert_eq!(
        terminal_kind(Platform::Windows, &no_env, None),
        TerminalKind::ClassicConsole
    );
    assert_eq!(
        terminal_kind(Platform::Windows, &windows_terminal, Some("OtherWindow")),
        TerminalKind::WindowsTerminal
    );
    assert_eq!(
        terminal_kind(Platform::Windows, &no_env, Some("OtherWindow")),
        TerminalKind::ClassicConsole
    );
}

#[test]
fn other_platforms_have_their_own_kind() {
    assert_eq!(
        terminal_kind(
            Platform::Linux,
            &windows_terminal,
            Some(PSEUDO_CONSOLE_WINDOW_CLASS)
        ),
        TerminalKind::Linux
    );
    assert_eq!(
        terminal_kind(Platform::MacOs, &no_env, Some(CLASSIC_CONSOLE_WINDOW_CLASS)),
        TerminalKind::MacOs
    );
}

#[test]
fn verify_mode_result_rejects_unchanged_or_unreadable_mode() {
    assert!(verify_mode_result(true, Ok(true)).is_ok());
    assert!(verify_mode_result(false, Ok(false)).is_ok());
    assert_eq!(
        verify_mode_result(true, Ok(false)).unwrap_err().kind(),
        io::ErrorKind::Unsupported
    );
    assert_eq!(
        verify_mode_result(false, Ok(true)).unwrap_err().kind(),
        io::ErrorKind::Unsupported
    );
    assert_eq!(
        verify_mode_result(true, Err(io::ErrorKind::PermissionDenied.into()))
            .unwrap_err()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
}

#[cfg(not(windows))]
#[test]
fn a_platform_without_a_console_api_refuses() {
    let mut window = ConsoleWindow::default();
    assert!(!window.set_full_screen(true));
    assert!(!window.set_window_size(130, 40));
    assert_eq!(window.refit_window(), WindowFit::Kept);
    assert!(!window.entered);
}
