---
title: "videoMinFrameDuration"
path: /documentation/avfoundation/avcaptureconnection/videominframeduration
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/videominframeduration
kind: property
module: AVFoundation
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.7+"
---

# videoMinFrameDuration

*Instance Property*

The smallest time interval the connection can apply between consecutive video frames.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.7+

```swift
var videoMinFrameDuration: CMTime { get set }
```

## Discussion

When [`isVideoMinFrameDurationSupported`](isvideominframedurationsupported.md) is [`true`](../../swift/true.md), the value of the property configures the lower bound for the amount of time a video connection separates consecutive frames. The value is equivalent to the reciprocal of the minimum frame rate.

You can set an unlimited frame rate with [`zero`](../../coremedia/cmtime/zero.md) or [`invalid`](../../coremedia/cmtime/invalid.md) (which is the default).

## See Also

### Configuring a video’s frame rate

- [`isVideoMinFrameDurationSupported`](isvideominframedurationsupported.md) — A Boolean value that indicates whether the connection supports a minimum frame duration. *(deprecated)*
- [`isVideoMaxFrameDurationSupported`](isvideomaxframedurationsupported.md) — A Boolean value that indicates whether the connection supports a maximum frame duration. *(deprecated)*
- [`videoMaxFrameDuration`](videomaxframeduration.md) — The largest time interval the connection can apply between consecutive video frames. *(deprecated)*
