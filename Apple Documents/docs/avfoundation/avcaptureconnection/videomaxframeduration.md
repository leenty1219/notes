---
title: "videoMaxFrameDuration"
path: /documentation/avfoundation/avcaptureconnection/videomaxframeduration
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/videomaxframeduration
kind: property
module: AVFoundation
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.9+"
---

# videoMaxFrameDuration

*Instance Property*

The largest time interval the connection can apply between consecutive video frames.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.9+

```swift
var videoMaxFrameDuration: CMTime { get set }
```

## Discussion

When [`isVideoMaxFrameDurationSupported`](isvideomaxframedurationsupported.md) is [`true`](../../swift/true.md), the value of the property configures the upper bound for the amount of time a video connection separates consecutive frames. The value is equivalent to the reciprocal of the minimum frame rate.

You can set an unlimited frame rate with [`zero`](../../coremedia/cmtime/zero.md) or [`invalid`](../../coremedia/cmtime/invalid.md) (which is the default).

## See Also

### Configuring a video’s frame rate

- [`isVideoMinFrameDurationSupported`](isvideominframedurationsupported.md) — A Boolean value that indicates whether the connection supports a minimum frame duration. *(deprecated)*
- [`videoMinFrameDuration`](videominframeduration.md) — The smallest time interval the connection can apply between consecutive video frames. *(deprecated)*
- [`isVideoMaxFrameDurationSupported`](isvideomaxframedurationsupported.md) — A Boolean value that indicates whether the connection supports a maximum frame duration. *(deprecated)*
