---
title: "isFlashActive"
path: /documentation/avfoundation/avcapturedevice/isflashactive
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isflashactive
kind: property
module: AVFoundation
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isFlashActive

*Instance Property*

A Boolean value that indicates whether the flash is currently active.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isFlashActive: Bool { get }
```

## Discussion

When the flash is active, it flashes when capturing a photo.

This property is key-value observable.

## See Also

### Configuring flash settings

- [`hasFlash`](hasflash.md) — A Boolean value that indicates whether the capture device has a flash.
- [`isFlashAvailable`](isflashavailable.md) — A Boolean value that indicates whether the flash is currently available for use.
- [`flashMode`](flashmode-swift.property.md) — The device’s current flash mode. *(deprecated)*
- [`isFlashModeSupported(_:)`](isflashmodesupported(__)~999f89.md) — Returns a Boolean value that indicates whether the device supports the given flash mode. *(deprecated)*
- [`AVCaptureDevice.FlashMode`](flashmode-swift.enum.md) — Constants that specify the flash modes of a capture device.
