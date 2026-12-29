mod core;
mod capture;

slint::include_modules!();

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let window = MainWindow::new()?;

    window.on_start_recording({
        let window = window.as_weak();
        move || {
            if let Some(window) = window.upgrade() {
                window.set_status_text("Capture engine is not connected yet".into());
                tracing::info!("record action requested; capture backend is pending");
            }
        }
    });

    window.on_stop_recording({
        let window = window.as_weak();
        move || {
            if let Some(window) = window.upgrade() {
                window.set_status_text("No active recording".into());
                tracing::info!("stop action requested");
            }
        }
    });

    window.run()?;
    Ok(())
}
