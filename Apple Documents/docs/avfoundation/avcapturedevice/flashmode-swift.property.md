---
title: "flashMode"
path: /documentation/avfoundation/avcapturedevice/flashmode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/flashmode-swift.property
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+"
---

# flashMode

*Instance Property*

The device’s current flash mode.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+

```swift
var flashMode: AVCaptureDevice.FlashMode { get set }
```

## Discussion

Before changing the value of this property, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

This property is key-value observable.

## See Also

### Configuring flash settings

- [`hasFlash`](hasflash.md) — A Boolean value that indicates whether the capture device has a flash.
- [`isFlashAvailable`](isflashavailable.md) — A Boolean value that indicates whether the flash is currently available for use.
- [`isFlashActive`](isflashactive.md) — A Boolean value that indicates whether the flash is currently active. *(deprecated)*
- [`isFlashModeSupported(_:)`](isflashmodesupported(__)~999f89.md) — Returns a Boolean value that indicates whether the device supports the given flash mode. *(deprecated)*
- [`AVCaptureDevice.FlashMode`](flashmode-swift.enum.md) — Constants that specify the flash modes of a capture device.
