# Architecture

The mod is a Rust Windows DLL with an embedded catalog, translations, project logo, and UI. A guarded import observer extracts achievement ID and percentage reports, then passes the original request through. The shared progress transition handles recovery, deduplication, persistence, and notifications.

The renderer retains cached UI layers and rasterized achievement tiles while scrolling, clips work to the viewport, and reuses Windows DIB/DC resources. Dynamic selection and active animation are rendered separately. The offline preview and profiling examples exercise UI code without loading the game.

Public/default builds omit third-party achievement images. The optional `private-art` build feature reads local PNG/JPEG inputs during compilation and embeds them in the same DLL.
