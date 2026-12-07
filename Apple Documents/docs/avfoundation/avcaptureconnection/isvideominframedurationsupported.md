---
title: "isVideoMinFrameDurationSupported"
path: /documentation/avfoundation/avcaptureconnection/isvideominframedurationsupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/isvideominframedurationsupported
kind: property
module: AVFoundation
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.7+"
---

# isVideoMinFrameDurationSupported

*Instance Property*

A Boolean value that indicates whether the connection supports a minimum frame duration.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.7+

```swift
var isVideoMinFrameDurationSupported: Bool { get }
```

## Discussion

The property indicates whether the connection honors the [`videoMinFrameDuration`](videominframeduration.md) property for a video connection.

## See Also

### Configuring a video’s frame rate

- [`videoMinFrameDuration`](videominframeduration.md) — The smallest time interval the connection can apply between consecutive video frames. *(deprecated)*
- [`isVideoMaxFrameDurationSupported`](isvideomaxframedurationsupported.md) — A Boolean value that indicates whether the connection supports a maximum frame duration. *(deprecated)*
- [`videoMaxFrameDuration`](videomaxframeduration.md) — The largest time interval the connection can apply between consecutive video frames. *(deprecated)*
