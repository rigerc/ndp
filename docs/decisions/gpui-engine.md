# GPUI engine: default or gpui-fast

Status: decided for now, Linux only. macOS and Windows are not yet measured.

## Decision

Segue keeps the default GPUI engine. The `gpui-fast` feature builds and runs,
but in this test it was not faster, so it stays an opt-in feature on `ndp-app`
(`cargo run --features gpui-fast`) until a measurement says otherwise.

## How it was measured

`ndp --bench-view` opens one window with a 50,000-row virtual list and a grid
of 2,000 cover cards, scrolls both continuously and records the time between
frames for 30 seconds. GPUI has no per-frame hook, so the harness counts the
intervals between render calls driven by `request_animation_frame`. Set
`NDP_BENCH_SECONDS` to change the length and `NDP_BENCH_OUT` to append the
summary to a file.

Both builds were release builds on Linux (Wayland, Hyprland), on the same
machine, one run each, with the window focused.

| Engine | Frames | Mean | Median | p95 | p99 | Over 16.7 ms |
| --- | --- | --- | --- | --- | --- | --- |
| default | 2402 | 12.5 ms | 3.2 ms | 38.9 ms | 40.8 ms | 25.5% |
| gpui-fast | 1450 | 20.6 ms | 6.1 ms | 41.5 ms | 43.2 ms | 45.2% |

The time spent inside our own render call was under 0.03 ms in both runs, so
the cost is in GPUI layout, painting and presentation, not in Segue's views.

## Caveats

- This is one run per engine on one machine. The medians are far below the
  means, which points to frames arriving in bursts, so treat the numbers as a
  rough comparison and not as a frame-rate claim.
- The numbers measure when GPUI asks for a frame, not when the compositor shows
  it. A GPU-side measurement is still needed.
- macOS and Windows have not been measured. Repeat the run on both before
  changing the default.
