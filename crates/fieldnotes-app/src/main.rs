use anyhow::Context as _;
use fieldnotes_app::db_actor::DbActor;
use fieldnotes_app::theme;
use fieldnotes_app::views::{AppShell, CloseOverlay, FocusSearch, OpenQuickCapture};
use fieldnotes_core::YearMonth;
use gpui_kit::component::Root;
use gpui_kit::*;
use time::{OffsetDateTime, UtcOffset};

fn current_year_month_and_offset() -> (YearMonth, UtcOffset) {
    // Capture local offset on the main thread before spawning background worker threads.
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let ym = YearMonth::new(now.year().clamp(1900, 9999) as u16, u8::from(now.month()))
        .unwrap_or_else(|_| YearMonth::new(2026, 1).unwrap_or_else(|_| unreachable_fallback()));
    (ym, now.offset())
}

fn unreachable_fallback() -> YearMonth {
    match "2026-01".parse::<YearMonth>() {
        Ok(ym) => ym,
        Err(_) => {
            // YearMonth::new(2026, 1) is always valid; avoid unwrap/expect to satisfy clippy lints.
            std::process::abort()
        }
    }
}

fn main() -> anyhow::Result<()> {
    let (initial_month, local_offset) = current_year_month_and_offset();
    let db = DbActor::spawn_default().context("failed to start FieldNotes database actor")?;

    application().with_assets(assets::Assets).run(move |cx| {
        init(cx);
        theme::apply_theme(cx);
        cx.bind_keys([
            KeyBinding::new("cmd-k", OpenQuickCapture, None),
            KeyBinding::new("cmd-f", FocusSearch, None),
            KeyBinding::new("escape", CloseOverlay, None),
        ]);

        let db_for_window = db.clone();
        if let Err(err) = open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("FieldNotes".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            move |window, cx| {
                let shell = cx.new(|cx| {
                    AppShell::new(db_for_window, initial_month, local_offset, window, cx)
                });
                cx.new(|cx| Root::new(shell, window, cx))
            },
        ) {
            eprintln!("failed to open FieldNotes window: {err}");
        }
    });

    Ok(())
}
