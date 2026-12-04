---
title: "droppedFrameReplacementPolicy"
path: /documentation/avfoundation/avcapturebroadcastvideooutput/droppedframereplacementpolicy-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutput/droppedframereplacementpolicy-swift.property
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# droppedFrameReplacementPolicy

*Instance Property*

The strategy used to replace dropped video frames.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var droppedFrameReplacementPolicy: AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy { get set }
```

## Discussion

This property determines how the broadcast video output handles dropped frames. The default value is `AVCaptureBroadcastVideoOutputDroppedFrameReplacementPolicyRepeatPreviousFrame`.

## See Also

### Related Documentation

- [`AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy`](droppedframereplacementpolicy-swift.enum.md) — Constants indicating the replacement policy when a video frame is dropped.

### Managing Video Output

- [`videoSettings`](videosettings.md) — The current video output settings for the broadcast video output.
- [`maxBufferedFrameCount`](maxbufferedframecount.md) — This represents the maximum count of buffered frames. By default the value is 0, which means late frames are immediately dropped to maintain minimal latency.
- [`maxSupportedBufferedFrameCount`](maxsupportedbufferedframecount.md) — The maximum value supported for maxBufferedFrameCount.
- [`resetFrameBuffer()`](resetframebuffer().md) — Tells the broadcast video output to reset the frame buffer and drop all currently buffered frames.
