---
title: "isFlashAvailable"
path: /documentation/avfoundation/avcapturedevice/isflashavailable
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isflashavailable
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# isFlashAvailable

*Instance Property*

A Boolean value that indicates whether the flash is currently available for use.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var isFlashAvailable: Bool { get }
```

## Discussion

The flash may become unavailable if, for example, the device overheats and needs to cool off.

This property is key-value observable.

## See Also

### Configuring flash settings

- [`hasFlash`](hasflash.md) — A Boolean value that indicates whether the capture device has a flash.
- [`isFlashActive`](isflashactive.md) — A Boolean value that indicates whether the flash is currently active. *(deprecated)*
- [`flashMode`](flashmode-swift.property.md) — The device’s current flash mode. *(deprecated)*
- [`isFlashModeSupported(_:)`](isflashmodesupported(__)~999f89.md) — Returns a Boolean value that indicates whether the device supports the given flash mode. *(deprecated)*
- [`AVCaptureDevice.FlashMode`](flashmode-swift.enum.md) — Constants that specify the flash modes of a capture device.
