---
title: "isVideoFieldModeSupported"
path: /documentation/avfoundation/avcaptureconnection/isvideofieldmodesupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/isvideofieldmodesupported
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# isVideoFieldModeSupported

*Instance Property*

A Boolean value that indicates whether the connection supports setting a video field mode.

**Availability:** macOS 10.7+

```swift
var isVideoFieldModeSupported: Bool { get }
```

## Discussion

The property only applies to a video connection’s [`videoFieldMode`](videofieldmode.md) property.

## See Also

### Interlacing video

- [`videoFieldMode`](videofieldmode.md) — A setting that tells the connection how to interlace video flowing through it.
- [`AVVideoFieldMode`](../avvideofieldmode.md) — Constants that indicate which interlacing modes the connection applies to video flowing through it.
