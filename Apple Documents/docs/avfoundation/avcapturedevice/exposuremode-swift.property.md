---
title: "exposureMode"
path: /documentation/avfoundation/avcapturedevice/exposuremode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/exposuremode-swift.property
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# exposureMode

*Instance Property*

The exposure mode for the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var exposureMode: AVCaptureDevice.ExposureMode { get set }
```

## Discussion

Before changing the value of this property, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you’re done configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

This property is key-value observable.

## See Also

### Managing the exposure mode

- [`isExposureModeSupported(_:)`](isexposuremodesupported(__)~484de9.md) — Returns a Boolean value that indicates whether a device supports the specified exposure mode.
- [`AVCaptureDevice.ExposureMode`](exposuremode-swift.enum.md) — Constants that specify the exposure mode of a capture device.
