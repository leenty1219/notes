---
title: "videoFieldMode"
path: /documentation/avfoundation/avcaptureconnection/videofieldmode
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/videofieldmode
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# videoFieldMode

*Instance Property*

A setting that tells the connection how to interlace video flowing through it.

**Availability:** macOS 10.7+

```swift
var videoFieldMode: AVVideoFieldMode { get set }
```

## Discussion

The property only applies to a video connection and when [`isVideoFieldModeSupported`](isvideofieldmodesupported.md) is [`true`](../../swift/true.md).

## See Also

### Interlacing video

- [`isVideoFieldModeSupported`](isvideofieldmodesupported.md) — A Boolean value that indicates whether the connection supports setting a video field mode.
- [`AVVideoFieldMode`](../avvideofieldmode.md) — Constants that indicate which interlacing modes the connection applies to video flowing through it.
