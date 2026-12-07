---
title: "AVCaptureVideoOrientation"
path: /documentation/avfoundation/avcapturevideoorientation
url: https://developer.apple.com/documentation/avfoundation/avcapturevideoorientation
kind: enum
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+ (deprecated 17.0), macOS 10.7+ (deprecated 14.0)"
---

# AVCaptureVideoOrientation

*Enumeration*

Constants indicating video orientation.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+ (deprecated 17.0), macOS 10.7+ (deprecated 14.0)

```swift
enum AVCaptureVideoOrientation
```

## Overview

You can set these constants to [`videoOrientation`](avcaptureconnection/videoorientation.md) for a connection that has an [`AVCaptureVideoPreviewLayer`](avcapturevideopreviewlayer.md) output.

## Topics

### Constants

- [`AVCaptureVideoOrientation.portrait`](avcapturevideoorientation/portrait.md) — Indicates that video should be oriented vertically, top at the top.
- [`AVCaptureVideoOrientation.portraitUpsideDown`](avcapturevideoorientation/portraitupsidedown.md) — Indicates that video should be oriented vertically, top at the bottom.
- [`AVCaptureVideoOrientation.landscapeRight`](avcapturevideoorientation/landscaperight.md) — Indicates that video should be oriented horizontally, top on the left.
- [`AVCaptureVideoOrientation.landscapeLeft`](avcapturevideoorientation/landscapeleft.md) — Indicates that video should be oriented horizontally, top on the right.

### Initializers

- [`init(rawValue:)`](avcapturevideoorientation/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`isVideoStabilizationEnabled`](avcaptureconnection/isvideostabilizationenabled.md) — A Boolean value that indicates whether video stabilization is active for the connection. *(deprecated)*
- [`enablesVideoStabilizationWhenAvailable`](avcaptureconnection/enablesvideostabilizationwhenavailable.md) — A Boolean value that indicates whether the system enables video stabilization when it’s available. *(deprecated)*
- [`isVideoOrientationSupported`](avcaptureconnection/isvideoorientationsupported.md) — A Boolean value that indicates whether the connection supports changing the orientation of the video. *(deprecated)*
- [`videoOrientation`](avcaptureconnection/videoorientation.md) — An orientation that tells the connection how to rotate a video flowing through it. *(deprecated)*
