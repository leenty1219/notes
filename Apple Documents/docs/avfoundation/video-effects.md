---
title: "Video effects"
path: /documentation/avfoundation/video-effects
url: https://developer.apple.com/documentation/avfoundation/video-effects
kind: collectionGroup
module: AVFoundation
---

# Video effects

*API Collection*

Define standard video transition effects, synchronize layer animations with media timing, and create custom video compositors.

## Topics

### Core Animation integration

- [`AVVideoCompositionCoreAnimationTool`](avvideocompositioncoreanimationtool.md) — An object used to incorporate Core Animation into a video composition.

### Built-in video compositing

- [Editing and playing HDR video](editing-and-playing-hdr-video.md) — Support high-dynamic-range (HDR) video content in your app by using the HDR editing and playback capabilities of AVFoundation.
- [Debugging AVFoundation audio mixes, compositions, and video compositions](debugging-avfoundation-audio-mixes-compositions-and-video-compositions.md) — Resolve common problems when creating compositions, video compositions, and audio mixes.
- [`AVVideoComposition`](avvideocomposition.md) — An object that describes how to compose video frames at particular points in time.
- [`AVVideoCompositionInstruction`](avvideocompositioninstruction-swift.class.md) — An operation that a compositor performs.
- [`AVVideoCompositionLayerInstruction`](avvideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a composition.
- [`AVMutableVideoComposition`](avmutablevideocomposition.md) — A mutable video composition subclass. *(deprecated)*
- [`AVMutableVideoCompositionInstruction`](avmutablevideocompositioninstruction.md) — A mutable video composition instruction subclass. *(deprecated)*
- [`AVMutableVideoCompositionLayerInstruction`](avmutablevideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition. *(deprecated)*

### Custom video compositing

- [Processing spatial video with a custom video compositor](processing-spatial-video-with-a-custom-video-compositor.md) — Create a custom video compositor to edit spatial video for playback and export.
- [`AVVideoCompositing`](avvideocompositing.md) — A protocol that defines the methods custom video compositors must implement.

## See Also

### Editing

- [Composite assets](composite-assets.md) — Combine tracks and segments of tracks from multiple assets into a composite asset that you can play or process.
- [QuickTime movies](quicktime-movies.md) — Access the contents of a QuickTime movie file, and perform sample-level edits of its media tracks.
- [Audio mixing](audio-mixing.md) — Define how to mix the audio levels from multiple audio tracks over an asset’s duration.
