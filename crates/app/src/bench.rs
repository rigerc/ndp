//! `ndp --bench-view`: a frame-timing harness for the list and grid views.
//!
//! The window holds a 50,000-row virtual list and a 2,000-cover grid built from generated
//! data. Both scroll programmatically for [`DEFAULT_SECONDS`] seconds (override with
//! `NDP_BENCH_SECONDS`), sweeping up and down at several thousand pixels per second. GPUI
//! exposes no frame-time hook, so the harness asks for an animation frame from every
//! render and measures the interval between consecutive `render` calls. With vsync that is
//! one refresh period (16.7 ms at 60 Hz) when the frame budget holds, and longer when it
//! does not. It also records how long `render` itself takes. The summary is logged and,
//! when `NDP_BENCH_OUT` names a file, appended there.

use std::time::{Duration, Instant};

use gpui_kit::{
    App, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    UniformListScrollHandle, Window, WindowOptions, div, point, px, uniform_list,
};
use ndp_ui::components::{AlbumCard, Cover};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, radius};

/// How long the benchmark scrolls unless `NDP_BENCH_SECONDS` says otherwise.
pub const DEFAULT_SECONDS: u64 = 30;
/// Rows in the virtual list.
pub const LIST_ROWS: usize = 50_000;
/// Covers in the grid.
pub const GRID_COVERS: usize = 2_000;
const GRID_COLUMNS: usize = 6;
const ROW_HEIGHT: f32 = 40.0;
const CARD_ROW_HEIGHT: f32 = 190.0;
/// Scroll speeds in pixels per second.
const LIST_SPEED: f32 = 9_000.0;
const GRID_SPEED: f32 = 5_000.0;
/// One 60 Hz frame, in milliseconds.
const BUDGET_MS: f32 = 1000.0 / 60.0;

/// Percentiles and counts of a set of durations in milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    /// Number of samples.
    pub count: usize,
    /// Mean.
    pub mean: f32,
    /// Median.
    pub p50: f32,
    /// 95th percentile.
    pub p95: f32,
    /// 99th percentile.
    pub p99: f32,
    /// Slowest sample.
    pub max: f32,
    /// Share of samples above the 60 Hz budget, in percent.
    pub over_budget_pct: f32,
}

impl Stats {
    /// Summarise `samples` (milliseconds). Empty input gives all zeros.
    pub fn of(samples: &[f32]) -> Self {
        if samples.is_empty() {
            return Self {
                count: 0,
                mean: 0.0,
                p50: 0.0,
                p95: 0.0,
                p99: 0.0,
                max: 0.0,
                over_budget_pct: 0.0,
            };
        }
        let mut sorted = samples.to_vec();
        sorted.sort_by(f32::total_cmp);
        let at = |q: f32| sorted[((sorted.len() - 1) as f32 * q).round() as usize];
        let over = sorted.iter().filter(|&&s| s > BUDGET_MS * 1.5).count();
        Self {
            count: sorted.len(),
            mean: sorted.iter().sum::<f32>() / sorted.len() as f32,
            p50: at(0.5),
            p95: at(0.95),
            p99: at(0.99),
            max: *sorted.last().unwrap_or(&0.0),
            over_budget_pct: over as f32 * 100.0 / sorted.len() as f32,
        }
    }
}

impl std::fmt::Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "n={} mean={:.2}ms p50={:.2}ms p95={:.2}ms p99={:.2}ms max={:.2}ms over-budget={:.1}%",
            self.count, self.mean, self.p50, self.p95, self.p99, self.max, self.over_budget_pct
        )
    }
}

/// Position of a triangle wave: sweeps `0..=span` and back at `speed` per second.
pub fn sweep(elapsed: f32, speed: f32, span: f32) -> f32 {
    if span <= 0.0 {
        return 0.0;
    }
    let travelled = (elapsed * speed) % (span * 2.0);
    if travelled <= span {
        travelled
    } else {
        span * 2.0 - travelled
    }
}

/// The benchmark window.
pub struct BenchView {
    list: UniformListScrollHandle,
    grid: UniformListScrollHandle,
    started: Option<Instant>,
    last_render: Option<Instant>,
    intervals: Vec<f32>,
    render_costs: Vec<f32>,
    duration: Duration,
    reported: bool,
}

impl BenchView {
    fn new(duration: Duration) -> Self {
        Self {
            list: UniformListScrollHandle::new(),
            grid: UniformListScrollHandle::new(),
            started: None,
            last_render: None,
            intervals: Vec::new(),
            render_costs: Vec::new(),
            duration,
            reported: false,
        }
    }

    fn report(&mut self, cx: &mut App) {
        if self.reported {
            return;
        }
        self.reported = true;
        // The first frames include start-up work; drop them.
        let skip = self.intervals.len().min(5);
        let frames = Stats::of(&self.intervals[skip..]);
        let costs = Stats::of(&self.render_costs[skip.min(self.render_costs.len())..]);
        let engine = if gpui_kit::GPUI_FAST {
            "gpui-fast"
        } else {
            "gpui"
        };
        let summary = format!(
            "engine={engine} list_rows={LIST_ROWS} grid_covers={GRID_COVERS}\n  frame interval: {frames}\n  render call:    {costs}"
        );
        tracing::info!("view benchmark finished\n  {summary}");
        if let Some(path) = std::env::var_os("NDP_BENCH_OUT")
            && let Err(error) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .and_then(|mut file| {
                    use std::io::Write as _;
                    writeln!(file, "{summary}")
                })
        {
            tracing::warn!(%error, "could not write the benchmark summary");
        }
        cx.quit();
    }
}

fn list_row(index: usize, cx: &App) -> impl IntoElement + use<> {
    let t = cx.tokens();
    let id = index.to_string();
    div()
        .id(("bench-row", index))
        .flex()
        .items_center()
        .gap(px(12.0))
        .h(px(ROW_HEIGHT))
        .px(px(12.0))
        .border_b_1()
        .border_color(t.line)
        .child(
            Cover::new(format!("album-{}", index / 12))
                .size(28.0)
                .radius(radius::XS),
        )
        .child(
            div()
                .flex_1()
                .truncate()
                .text_color(t.ink)
                .child(format!("Track number {index}")),
        )
        .child(
            div()
                .w(px(160.0))
                .truncate()
                .text_color(t.muted)
                .child(format!("Artist {}", index / 40)),
        )
        .child(
            div()
                .w(px(160.0))
                .truncate()
                .text_color(t.muted)
                .child(format!("Album {}", index / 12)),
        )
        .child(
            div()
                .w(px(48.0))
                .font_family(FONT_MONO)
                .text_size(px(font_size::SMALL))
                .text_color(t.muted)
                .child(format!("{}:{:02}", 2 + index % 5, index % 60)),
        )
        .child(id)
}

impl Render for BenchView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let began = Instant::now();
        let started = *self.started.get_or_insert(began);
        if let Some(last) = self.last_render.replace(began) {
            self.intervals.push((began - last).as_secs_f32() * 1000.0);
        }
        let elapsed = (began - started).as_secs_f32();
        if began - started >= self.duration {
            self.report(cx);
        } else {
            window.request_animation_frame();
        }

        // Drive both scrolls from the clock.
        let list_span = LIST_ROWS as f32 * ROW_HEIGHT;
        let grid_rows = GRID_COVERS.div_ceil(GRID_COLUMNS);
        let grid_span = grid_rows as f32 * CARD_ROW_HEIGHT;
        self.list
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.0), px(-sweep(elapsed, LIST_SPEED, list_span))));
        self.grid
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.0), px(-sweep(elapsed, GRID_SPEED, grid_span))));

        let t = cx.tokens();
        let tree = div()
            .size_full()
            .flex()
            .bg(t.canvas)
            .text_color(t.ink)
            .child(
                div().flex_1().min_w_0().h_full().child(
                    uniform_list("bench-list", LIST_ROWS, |range, _, cx| {
                        range.map(|i| list_row(i, cx)).collect()
                    })
                    .track_scroll(&self.list)
                    .size_full(),
                ),
            )
            .child(
                div().flex_1().min_w_0().h_full().p(px(12.0)).child(
                    uniform_list("bench-grid", grid_rows, |range, _, _| {
                        range
                            .map(|row| {
                                div().flex().gap(px(12.0)).h(px(CARD_ROW_HEIGHT)).children(
                                    (0..GRID_COLUMNS).filter_map(|col| {
                                        let index = row * GRID_COLUMNS + col;
                                        (index < GRID_COVERS).then(|| {
                                            div().flex_1().min_w_0().child(AlbumCard::new(
                                                ("bench-card", index),
                                                format!("album-{index}"),
                                                format!("Album {index}"),
                                                format!("Artist {}", index / 5),
                                            ))
                                        })
                                    }),
                                )
                            })
                            .collect()
                    })
                    .track_scroll(&self.grid)
                    .size_full(),
                ),
            );
        self.render_costs
            .push(began.elapsed().as_secs_f32() * 1000.0);
        tree
    }
}

/// Open the benchmark window.
pub fn open(options: WindowOptions, cx: &mut App) -> gpui_kit::Result<()> {
    let seconds = std::env::var("NDP_BENCH_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_SECONDS);
    tracing::info!(seconds, "starting the view benchmark");
    gpui_kit::open_window(options, cx, |_, cx| {
        cx.new(|_| BenchView::new(Duration::from_secs(seconds)))
    })
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_report_percentiles() {
        let samples: Vec<f32> = (1..=100).map(|n| n as f32).collect();
        let stats = Stats::of(&samples);
        assert_eq!(stats.count, 100);
        assert_eq!(stats.max, 100.0);
        assert!((stats.p50 - 50.0).abs() <= 1.0);
        assert!((stats.p95 - 95.0).abs() <= 1.0);
        assert_eq!(Stats::of(&[]).count, 0);
    }

    #[test]
    fn sweep_bounces_between_the_ends() {
        assert_eq!(sweep(0.0, 100.0, 500.0), 0.0);
        assert_eq!(sweep(5.0, 100.0, 500.0), 500.0);
        assert_eq!(sweep(7.5, 100.0, 500.0), 250.0);
        assert_eq!(sweep(10.0, 100.0, 500.0), 0.0);
    }
}
