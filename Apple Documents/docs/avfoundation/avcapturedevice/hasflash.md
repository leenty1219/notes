---
title: "hasFlash"
path: /documentation/avfoundation/avcapturedevice/hasflash
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/hasflash
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# hasFlash

*Instance Property*

A Boolean value that indicates whether the capture device has a flash.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var hasFlash: Bool { get }
```

## Discussion

This property is key-value observable.

## See Also

### Configuring flash settings

- [`isFlashAvailable`](isflashavailable.md) — A Boolean value that indicates whether the flash is currently available for use.
- [`isFlashActive`](isflashactive.md) — A Boolean value that indicates whether the flash is currently active. *(deprecated)*
- [`flashMode`](flashmode-swift.property.md) — The device’s current flash mode. *(deprecated)*
- [`isFlashModeSupported(_:)`](isflashmodesupported(__)~999f89.md) — Returns a Boolean value that indicates whether the device supports the given flash mode. *(deprecated)*
- [`AVCaptureDevice.FlashMode`](flashmode-swift.enum.md) — Constants that specify the flash modes of a capture device.
