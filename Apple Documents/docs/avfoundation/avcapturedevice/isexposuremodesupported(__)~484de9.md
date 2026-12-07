---
title: "isExposureModeSupported(_:)"
path: /documentation/avfoundation/avcapturedevice/isexposuremodesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isexposuremodesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# isExposureModeSupported(_:)

*Instance Method*

Returns a Boolean value that indicates whether a device supports the specified exposure mode.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func isExposureModeSupported(_ exposureMode: AVCaptureDevice.ExposureMode) -> Bool
```

## Parameters

- `exposureMode`: An exposure mode to query.

## Return Value

[`true`](../../swift/true.md) if `exposureMode` is supported; otherwise, [`false`](../../swift/false.md).

## See Also

### Managing the exposure mode

- [`exposureMode`](exposuremode-swift.property.md) — The exposure mode for the device.
- [`AVCaptureDevice.ExposureMode`](exposuremode-swift.enum.md) — Constants that specify the exposure mode of a capture device.
