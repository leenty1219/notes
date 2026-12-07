---
title: "isWhiteBalanceModeSupported(_:)"
path: /documentation/avfoundation/avcapturedevice/iswhitebalancemodesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/iswhitebalancemodesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# isWhiteBalanceModeSupported(_:)

*Instance Method*

Returns a Boolean value that indicates whether the device supports the specified white balance mode.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func isWhiteBalanceModeSupported(_ whiteBalanceMode: AVCaptureDevice.WhiteBalanceMode) -> Bool
```

## Parameters

- `whiteBalanceMode`: A white balance mode to use.

## Return Value

[`true`](../../swift/true.md) if the device supports the white balance mode; otherwise, [`false`](../../swift/false.md).

## See Also

### Configuring automatic white balance

- [`whiteBalanceMode`](whitebalancemode-swift.property.md) — The current white balance mode.
- [`AVCaptureDevice.WhiteBalanceMode`](whitebalancemode-swift.enum.md) — Constants to specify the white balance mode of a capture device.
