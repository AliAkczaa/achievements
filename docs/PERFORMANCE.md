# Performance

The offline renderer harness at 1440p-equivalent scale measured warm-scroll p95 at 0.795 ms for V1 and 0.941 ms for V2. These are software-renderer benchmark figures, not game frametime.

No controlled in-game A/B has measured closed-overlay CPU/GPU cost, frametime, VRR/G-Sync, DLSS Frame Generation/Multi Frame Generation, or Streamline. Do not treat the offline benchmark as evidence for those paths.

For a local A/B, use the same save, route, resolution, settings, frame cap, FG mode, and VRR state. Warm shaders, then capture three 60-second runs without the DLL and three with V2 loaded and the overlay closed. Compare p50/p95/p99 frametime, 1% lows, spikes, CPU/GPU, RAM/VRAM, and base/generated FPS separately when available. Alternate A/B runs to reduce drift.
