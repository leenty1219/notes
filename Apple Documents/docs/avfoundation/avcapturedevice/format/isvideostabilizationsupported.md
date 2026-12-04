---
title: "isVideoStabilizationSupported"
path: /documentation/avfoundation/avcapturedevice/format/isvideostabilizationsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/isvideostabilizationsupported
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isVideoStabilizationSupported

*Instance Property*

A Boolean value that indicates whether the format supports video stabilization.

**Availability:** iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isVideoStabilizationSupported: Bool { get }
```

## Discussion

If the format supports video stabilization, you can enable it on an [`AVCaptureConnection`](../../avcaptureconnection.md) instance.
