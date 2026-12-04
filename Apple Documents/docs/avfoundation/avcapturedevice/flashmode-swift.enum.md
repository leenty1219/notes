---
title: "AVCaptureDevice.FlashMode"
path: /documentation/avfoundation/avcapturedevice/flashmode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/flashmode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureDevice.FlashMode

*Enumeration*

Constants that specify the flash modes of a capture device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
enum FlashMode
```

## Topics

### Flash modes

- [`AVCaptureDevice.FlashMode.off`](flashmode-swift.enum/off.md) — A mode that indicates the flash is off.
- [`AVCaptureDevice.FlashMode.on`](flashmode-swift.enum/on.md) — A mode that indicates the flash is on.
- [`AVCaptureDevice.FlashMode.auto`](flashmode-swift.enum/auto.md) — A mode that indicates the device continuously monitors light levels and uses the flash when necessary.

### Initializers

- [`init(rawValue:)`](flashmode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring flash settings

- [`hasFlash`](hasflash.md) — A Boolean value that indicates whether the capture device has a flash.
- [`isFlashAvailable`](isflashavailable.md) — A Boolean value that indicates whether the flash is currently available for use.
- [`isFlashActive`](isflashactive.md) — A Boolean value that indicates whether the flash is currently active. *(deprecated)*
- [`flashMode`](flashmode-swift.property.md) — The device’s current flash mode. *(deprecated)*
- [`isFlashModeSupported(_:)`](isflashmodesupported(__)~999f89.md) — Returns a Boolean value that indicates whether the device supports the given flash mode. *(deprecated)*
