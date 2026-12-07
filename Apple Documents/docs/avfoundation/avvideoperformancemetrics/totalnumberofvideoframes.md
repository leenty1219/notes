---
title: "totalNumberOfVideoFrames"
path: /documentation/avfoundation/avvideoperformancemetrics/totalnumberofvideoframes
url: https://developer.apple.com/documentation/avfoundation/avvideoperformancemetrics/totalnumberofvideoframes
kind: property
module: AVFoundation
---

# totalNumberOfVideoFrames

*Instance Property*

```occ
@property (nonatomic, readonly) unsigned long totalNumberOfVideoFrames;
```

## Discussion

[SPI] The total number of frames that would have been displayed if no frames are dropped. Same as totalNumberOfFrames.

## See Also

### Inspecting metrics

- [`numberOfCorruptedFrames`](numberofcorruptedframes.md) — The total number of corrupted frames.
- [`numberOfCorruptedVideoFrames`](numberofcorruptedvideoframes.md)
- [`numberOfDisplayCompositedVideoFrames`](numberofdisplaycompositedvideoframes.md)
- [`numberOfDroppedFrames`](numberofdroppedframes.md) — The total number of frames the system drops prior to decoding or from missing the display deadline.
- [`numberOfDroppedVideoFrames`](numberofdroppedvideoframes.md)
- [`numberOfFramesDisplayedUsingOptimizedCompositing`](numberofframesdisplayedusingoptimizedcompositing.md) — The total number of full screen frames rendered in a special power-efficient mode that didn’t require compositing with other UI elements.
- [`numberOfNonDisplayCompositedVideoFrames`](numberofnondisplaycompositedvideoframes.md)
- [`totalAccumulatedFrameDelay`](totalaccumulatedframedelay.md) — The accumulated amount of time between the prescribed presentation times of displayed video frames and their actual time of display.
- [`totalFrameDelay`](totalframedelay.md)
- [`totalNumberOfFrames`](totalnumberofframes.md) — The total number of frames that display if no frames drop.
