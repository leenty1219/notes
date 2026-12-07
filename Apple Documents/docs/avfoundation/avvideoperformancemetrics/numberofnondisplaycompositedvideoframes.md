---
title: "numberOfNonDisplayCompositedVideoFrames"
path: /documentation/avfoundation/avvideoperformancemetrics/numberofnondisplaycompositedvideoframes
url: https://developer.apple.com/documentation/avfoundation/avvideoperformancemetrics/numberofnondisplaycompositedvideoframes
kind: property
module: AVFoundation
---

# numberOfNonDisplayCompositedVideoFrames

*Instance Property*

```occ
@property (nonatomic, readonly) unsigned long numberOfNonDisplayCompositedVideoFrames;
```

## Discussion

[SPI] The total number of frames that were composited in undetached mode.

## See Also

### Inspecting metrics

- [`numberOfCorruptedFrames`](numberofcorruptedframes.md) — The total number of corrupted frames.
- [`numberOfCorruptedVideoFrames`](numberofcorruptedvideoframes.md)
- [`numberOfDisplayCompositedVideoFrames`](numberofdisplaycompositedvideoframes.md)
- [`numberOfDroppedFrames`](numberofdroppedframes.md) — The total number of frames the system drops prior to decoding or from missing the display deadline.
- [`numberOfDroppedVideoFrames`](numberofdroppedvideoframes.md)
- [`numberOfFramesDisplayedUsingOptimizedCompositing`](numberofframesdisplayedusingoptimizedcompositing.md) — The total number of full screen frames rendered in a special power-efficient mode that didn’t require compositing with other UI elements.
- [`totalAccumulatedFrameDelay`](totalaccumulatedframedelay.md) — The accumulated amount of time between the prescribed presentation times of displayed video frames and their actual time of display.
- [`totalFrameDelay`](totalframedelay.md)
- [`totalNumberOfFrames`](totalnumberofframes.md) — The total number of frames that display if no frames drop.
- [`totalNumberOfVideoFrames`](totalnumberofvideoframes.md)
