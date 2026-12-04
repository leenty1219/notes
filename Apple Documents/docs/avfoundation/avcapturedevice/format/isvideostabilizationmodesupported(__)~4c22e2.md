---
title: "isVideoStabilizationModeSupported(_:)"
path: /documentation/avfoundation/avcapturedevice/format/isvideostabilizationmodesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/isvideostabilizationmodesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVideoStabilizationModeSupported(_:)

*Instance Method*

A Boolean value that indicates whether the format supports a given video stabilization mode.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func isVideoStabilizationModeSupported(_ videoStabilizationMode: AVCaptureVideoStabilizationMode) -> Bool
```

## Parameters

- `videoStabilizationMode`: The stabilization mode to test.

## Return Value

[`true`](../../../swift/true.md) if video stabilization is supported; otherwise, [`false`](../../../swift/false.md).

## See Also

### Determining video stabilization support

- [`AVCaptureVideoStabilizationMode`](../../avcapturevideostabilizationmode.md) — An enumeration of video stabilization modes that capture devices and formats support.
