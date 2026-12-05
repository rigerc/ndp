//! The Segue desktop app.
//!
//! `ndp` opens the player window. Flags:
//!
//! * `--null-audio`: play to a software sink instead of a sound device.
//! * `--gallery`: open the component gallery.
//! * `--bench-view`: scroll a 50,000-row list and a 2,000-cover grid and log frame timings
//!   (see `docs/decisions/gpui-engine.md`).
//!
//! `NDP_CONFIG_ROOT=<dir>` keeps all state under `<dir>` with in-memory secrets, so tests
//! and screenshots never touch the real config or keyring.

use anyhow::{Context as _, Result};
use gpui_kit::{
    AppContext, QuitMode, Size, TitlebarOptions, WindowBackgroundAppearance, WindowOptions, px,
};
use ndp_ui::{assets::Assets, gallery::Gallery};

use ndp_app::bridge::Services;
use ndp_app::media::MediaBridge;
use ndp_app::shell::Shell;
use ndp_app::startup::{self, StartOptions};
use ndp_app::{actions, appearance, bench};

/// What the command line asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Launch {
    Desktop,
    Gallery,
    BenchView,
}

/// The parsed command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Args {
    launch: Launch,
    null_audio: bool,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args> {
    let mut parsed = Args {
        launch: Launch::Desktop,
        null_audio: false,
    };
    for arg in args {
        match arg.as_str() {
            "--gallery" => parsed.launch = Launch::Gallery,
            "--bench-view" => parsed.launch = Launch::BenchView,
            "--null-audio" => parsed.null_audio = true,
            other => anyhow::bail!(
                "unknown argument `{other}`; try `--null-audio`, `--gallery` or `--bench-view`"
            ),
        }
    }
    Ok(parsed)
}

fn project_name() -> Result<String> {
    let identity: serde_json::Value = serde_json::from_str(include_str!("../../../project.json"))
        .context("invalid project.json")?;
    Ok(identity["name"]
        .as_str()
        .context("missing project name")?
        .to_owned())
}

fn window_options(
    title: String,
    min: (f32, f32),
    background: WindowBackgroundAppearance,
) -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            ..Default::default()
        }),
        window_min_size: Some(Size {
            width: px(min.0),
            height: px(min.1),
        }),
        window_background: background,
        ..Default::default()
    }
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,ndp=info")),
        )
        .init();

    let args = parse_args(std::env::args().skip(1))?;
    let name = project_name()?;
    let title = match args.launch {
        Launch::Desktop => name,
        Launch::Gallery => format!("{name} components"),
        Launch::BenchView => format!("{name} view benchmark"),
    };

    // Core runs on its own threads and needs no window, so it starts first.
    let start_options = StartOptions::from_env(args.null_audio);
    let core = match args.launch {
        Launch::Desktop => Some(startup::start_core(&start_options)?),
        Launch::Gallery | Launch::BenchView => None,
    };
    let config_dir = match args.launch {
        Launch::Desktop => Some(startup::config_dir(&start_options)?),
        Launch::Gallery | Launch::BenchView => None,
    };
    let shutdown_core = core.clone();

    gpui_kit::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            gpui_kit::init(cx);
            ndp_ui::init(cx);
            actions::init(cx);
            let opened = match (args.launch, core.clone()) {
                (Launch::Desktop, Some(core)) => {
                    let config_dir = config_dir.clone().unwrap_or_default();
                    let services = Services::install(core.clone(), config_dir, cx);
                    // The remote server stops before the core it talks to.
                    let remote = services.remote.clone();
                    cx.on_app_quit(move |cx| {
                        remote.update(cx, |host, _| host.stop_now());
                        let core = core.clone();
                        async move { core.shutdown() }
                    })
                    .detach();
                    // Apply the saved appearance before the window opens.
                    let look = appearance::install(&services.model, cx);
                    gpui_kit::open_window(
                        window_options(title.clone(), (1100.0, 720.0), look.window_background()),
                        cx,
                        |window, cx| {
                            let media = MediaBridge::start(&services, window, cx);
                            cx.new(|cx| Shell::new(services.clone(), media, window, cx))
                        },
                    )
                    .map(|_| ())
                }
                (Launch::Gallery, _) => gpui_kit::open_window(
                    window_options(
                        title.clone(),
                        (640.0, 480.0),
                        WindowBackgroundAppearance::Opaque,
                    ),
                    cx,
                    |_, cx| cx.new(|_| Gallery::new()),
                )
                .map(|_| ()),
                (Launch::BenchView, _) => bench::open(
                    window_options(
                        title.clone(),
                        (1100.0, 720.0),
                        WindowBackgroundAppearance::Opaque,
                    ),
                    cx,
                ),
                (Launch::Desktop, None) => unreachable!("desktop launch always starts core"),
            };
            if let Err(error) = opened {
                tracing::error!(%error, "failed to open the window");
                cx.quit();
                return;
            }
            cx.activate(true);
        });
    if let Some(core) = shutdown_core {
        core.shutdown();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn no_flag_opens_the_desktop() {
        let parsed = parse_args(args(&[])).unwrap();
        assert_eq!(parsed.launch, Launch::Desktop);
        assert!(!parsed.null_audio);
    }

    #[test]
    fn gallery_flag_opens_the_gallery() {
        assert_eq!(
            parse_args(args(&["--gallery"])).unwrap().launch,
            Launch::Gallery
        );
    }

    #[test]
    fn bench_and_null_audio_flags_parse() {
        let parsed = parse_args(args(&["--bench-view"])).unwrap();
        assert_eq!(parsed.launch, Launch::BenchView);
        let parsed = parse_args(args(&["--null-audio"])).unwrap();
        assert!(parsed.null_audio);
    }

    #[test]
    fn unknown_flags_are_rejected() {
        assert!(parse_args(args(&["--nope"])).is_err());
    }

    #[test]
    fn project_name_is_segue() {
        assert_eq!(project_name().unwrap(), "Segue");
    }
}
