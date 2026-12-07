---
title: "automaticallyAdjustsVideoMirroring"
path: /documentation/avfoundation/avcaptureconnection/automaticallyadjustsvideomirroring
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/automaticallyadjustsvideomirroring
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# automaticallyAdjustsVideoMirroring

*Instance Property*

A Boolean value that indicates whether you can enable mirroring based on a session’s configuration.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var automaticallyAdjustsVideoMirroring: Bool { get set }
```

## Discussion

For some session configurations, the connection mirrors the video data by default. When the value of this property is [`true`](../../swift/true.md), the value of [`isVideoMirrored`](isvideomirrored.md) may change, depending on the configuration of the session. For example, the value may change after switching to a different capture device input.

The default value is [`true`](../../swift/true.md).

## See Also

### Mirroring a video

- [`isVideoMirroringSupported`](isvideomirroringsupported.md) — A Boolean value that indicates whether the connection supports video mirroring.
- [`isVideoMirrored`](isvideomirrored.md) — A Boolean value that indicates whether the connection horizontally flips the video flowing through it.
