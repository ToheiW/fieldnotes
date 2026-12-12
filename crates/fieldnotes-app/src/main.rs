use anyhow::Context as _;
use fieldnotes_app::db_actor::DbActor;
use fieldnotes_app::theme;
use fieldnotes_app::views::{AppShell, CloseOverlay, FocusSearch, OpenQuickCapture};
use fieldnotes_core::YearMonth;
use gpui_kit::*;
use time::{OffsetDateTime, UtcOffset};

actions!(
    fieldnotes_app,
    [Quit, Hide, HideOthers, ShowAll, NewWindow, CloseWindow]
);

fn current_local_offset() -> UtcOffset {
    // Capture local offset on the main thread before spawning background worker threads.
    OffsetDateTime::now_local()
        .map(OffsetDateTime::offset)
        .unwrap_or(UtcOffset::UTC)
}

fn current_year_month(local_offset: UtcOffset) -> YearMonth {
    let now = OffsetDateTime::now_utc().to_offset(local_offset);
    YearMonth::new(now.year().clamp(1900, 9999) as u16, u8::from(now.month()))
        .unwrap_or(YearMonth::FALLBACK)
}

fn open_or_focus_main_window(db: &DbActor, local_offset: UtcOffset, cx: &mut App) {
    // Reuse an existing window (e.g. minimized or behind another app) instead of opening duplicates.
    if let Some(window) = cx.windows().into_iter().next() {
        let _ = window.update(cx, |_, window, _| window.activate_window());
        cx.activate(true);
        return;
    }

    let db_for_window = db.clone();
    let initial_month = current_year_month(local_offset);
    match open_window(
        WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("FieldNotes".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        cx,
        move |window, cx| {
            cx.new(|cx| AppShell::new(db_for_window, initial_month, local_offset, window, cx))
        },
    ) {
        Ok(_) => {
            // Unbundled macOS binaries launched via `cargo run` start inactive;
            // without activation, `makeKeyAndOrderFront` leaves the window hidden
            // behind the foreground app or on another Space.
            cx.activate(true);
        }
        Err(err) => {
            eprintln!("failed to open FieldNotes window: {err}");
        }
    }
}

fn main() -> anyhow::Result<()> {
    let local_offset = current_local_offset();
    let db = DbActor::spawn_default().context("failed to start FieldNotes database actor")?;

    let app = application().with_assets(assets::Assets);
    let db_for_reopen = db.clone();
    app.on_reopen(move |cx| {
        // macOS keeps the app running when the last window closes; clicking the Dock icon
        // or relaunching via Spotlight triggers `applicationShouldHandleReopen`.
        open_or_focus_main_window(&db_for_reopen, local_offset, cx);
    });

    app.run(move |cx| {
        init(cx);
        theme::apply_theme(cx);

        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        let db_for_new_window = db.clone();
        cx.on_action(move |_: &NewWindow, cx| {
            open_or_focus_main_window(&db_for_new_window, local_offset, cx);
        });
        cx.on_action(|_: &CloseWindow, cx| {
            if let Some(window) = cx.active_window() {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
        });

        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("alt-cmd-h", HideOthers, None),
            KeyBinding::new("cmd-n", NewWindow, None),
            KeyBinding::new("cmd-w", CloseWindow, None),
            KeyBinding::new("cmd-k", OpenQuickCapture, None),
            KeyBinding::new("cmd-f", FocusSearch, None),
            KeyBinding::new("escape", CloseOverlay, None),
        ]);

        // Set menus after `bind_keys` so macOS displays the key equivalents.
        cx.set_menus(vec![
            Menu::new("FieldNotes").items([
                MenuItem::os_submenu("Services", SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action("Hide FieldNotes", Hide),
                MenuItem::action("Hide Others", HideOthers),
                MenuItem::action("Show All", ShowAll),
                MenuItem::separator(),
                MenuItem::action("Quit FieldNotes", Quit),
            ]),
            Menu::new("File").items([
                MenuItem::action("New Window", NewWindow),
                MenuItem::action("Close Window", CloseWindow),
            ]),
        ]);

        open_or_focus_main_window(&db, local_offset, cx);
    });

    Ok(())
}
