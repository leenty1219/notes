---
title: "isFlashModeSupported(_:)"
path: /documentation/avfoundation/avcapturedevice/isflashmodesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isflashmodesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+"
---

# isFlashModeSupported(_:)

*Instance Method*

Returns a Boolean value that indicates whether the device supports the given flash mode.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+

```swift
func isFlashModeSupported(_ flashMode: AVCaptureDevice.FlashMode) -> Bool
```

## Parameters

- `flashMode`: A flash mode to test if the device supports.

## Return Value

[`true`](../../swift/true.md) if the device supports the flash mode; otherwise, [`false`](../../swift/false.md).

## See Also

### Configuring flash settings

- [`hasFlash`](hasflash.md) — A Boolean value that indicates whether the capture device has a flash.
- [`isFlashAvailable`](isflashavailable.md) — A Boolean value that indicates whether the flash is currently available for use.
- [`isFlashActive`](isflashactive.md) — A Boolean value that indicates whether the flash is currently active. *(deprecated)*
- [`flashMode`](flashmode-swift.property.md) — The device’s current flash mode. *(deprecated)*
- [`AVCaptureDevice.FlashMode`](flashmode-swift.enum.md) — Constants that specify the flash modes of a capture device.
