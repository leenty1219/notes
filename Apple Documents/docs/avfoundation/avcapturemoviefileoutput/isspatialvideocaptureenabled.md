---
title: "isSpatialVideoCaptureEnabled"
path: /documentation/avfoundation/avcapturemoviefileoutput/isspatialvideocaptureenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/isspatialvideocaptureenabled
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isSpatialVideoCaptureEnabled

*Instance Property*

A Boolean value that indicates whether a movie file output captures spatial videos.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isSpatialVideoCaptureEnabled: Bool { get set }
```

## Discussion

Spatial capture lets you record your favorite moments in 3D for playback on Apple Vision Pro. This feature isn’t supported on all devices, so you can only enable this property when [`isSpatialVideoCaptureSupported`](isspatialvideocapturesupported.md) is [`true`](../../swift/true.md).

The default value is [`false`](../../swift/false.md).

## See Also

### Enabling spatial capture

- [`isSpatialVideoCaptureSupported`](isspatialvideocapturesupported.md) — A Boolean value that indicates whether a movie file output supports capturing spatial videos.
