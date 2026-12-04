---
title: "activeVideoStabilizationMode"
path: /documentation/avfoundation/avcaptureconnection/activevideostabilizationmode
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/activevideostabilizationmode
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# activeVideoStabilizationMode

*Instance Property*

The connection’s current stabilization mode.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var activeVideoStabilizationMode: AVCaptureVideoStabilizationMode { get }
```

## Discussion

The property only applies to a video connection, and it explicitly indicates whether it’s using stabilization, which means the value is never [`AVCaptureVideoStabilizationMode.auto`](../avcapturevideostabilizationmode/auto.md).

> **Note**
>
>  Devices with a video stabilization feature may only support a subset of available source formats.

You can monitor this property to detect when the connection applies video stabilization to its video data with key-value observation. See [NSKeyValueObserving](../../objectivec/nskeyvalueobserving.md) and [Using Key-Value Observing in Swift](../../swift/using-key-value-observing-in-swift.md) for more information.

## See Also

### Stabilizing video

- [`isVideoStabilizationSupported`](isvideostabilizationsupported.md) — A Boolean value that indicates whether this connection supports video stabilization.
- [`preferredVideoStabilizationMode`](preferredvideostabilizationmode.md) — The stabilization mode that’s the most appropriate for a video connection.
