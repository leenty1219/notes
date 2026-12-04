---
title: "isVideoMaxFrameDurationSupported"
path: /documentation/avfoundation/avcaptureconnection/isvideomaxframedurationsupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/isvideomaxframedurationsupported
kind: property
module: AVFoundation
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.9+"
---

# isVideoMaxFrameDurationSupported

*Instance Property*

A Boolean value that indicates whether the connection supports a maximum frame duration.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.9+

```swift
var isVideoMaxFrameDurationSupported: Bool { get }
```

## Discussion

The property indicates whether the connection honors the [`videoMaxFrameDuration`](videomaxframeduration.md) property for a video connection.

## See Also

### Configuring a video’s frame rate

- [`isVideoMinFrameDurationSupported`](isvideominframedurationsupported.md) — A Boolean value that indicates whether the connection supports a minimum frame duration. *(deprecated)*
- [`videoMinFrameDuration`](videominframeduration.md) — The smallest time interval the connection can apply between consecutive video frames. *(deprecated)*
- [`videoMaxFrameDuration`](videomaxframeduration.md) — The largest time interval the connection can apply between consecutive video frames. *(deprecated)*
