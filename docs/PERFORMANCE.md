# Performance

The renderer caches static layers and complete achievement tiles, clips drawing to visible content, retains buffers, and updates the layered window only when the image changes. The closed overlay sleeps without continuously redrawing.

The offline profiling example measures the CPU rendering path; it does not include Windows desktop composition or game frame pacing. Smooth scrolling was confirmed by the user in the target game with the private build from `adf9aa0`. No controlled A/B measurement of CPU/GPU frametimes, DLSS Frame Generation/MFG, Streamline, or VRR/G-Sync has been recorded.
