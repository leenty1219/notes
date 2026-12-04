---
title: "whiteBalanceMode"
path: /documentation/avfoundation/avcapturedevice/whitebalancemode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/whitebalancemode-swift.property
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# whiteBalanceMode

*Instance Property*

The current white balance mode.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var whiteBalanceMode: AVCaptureDevice.WhiteBalanceMode { get set }
```

## Discussion

Before changing the value of this property, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you’re done configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

This property is key-value observable.

## See Also

### Configuring automatic white balance

- [`isWhiteBalanceModeSupported(_:)`](iswhitebalancemodesupported(__)~60c53b.md) — Returns a Boolean value that indicates whether the device supports the specified white balance mode.
- [`AVCaptureDevice.WhiteBalanceMode`](whitebalancemode-swift.enum.md) — Constants to specify the white balance mode of a capture device.
