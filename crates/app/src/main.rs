use anyhow::{Context as _, Result};
use gpui_kit::{AppContext, QuitMode, TitlebarOptions, WindowOptions, assets::Assets};
use ndp_ui::Desktop;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let identity: serde_json::Value = serde_json::from_str(include_str!("../../../project.json"))
        .context("invalid project.json")?;
    let title = identity["name"]
        .as_str()
        .context("missing project name")?
        .to_owned();

    gpui_kit::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            gpui_kit::init(cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Desktop))
                .expect("failed to open the desktop window");
            cx.activate(true);
        });
    Ok(())
}
