mod observation_actions;
mod quick_capture_actions;
mod settings_actions;
mod shell;
mod unsorted_actions;

use gpui_kit::actions;

actions!(fieldnotes, [OpenQuickCapture, FocusSearch, CloseOverlay]);

pub use shell::AppShell;
