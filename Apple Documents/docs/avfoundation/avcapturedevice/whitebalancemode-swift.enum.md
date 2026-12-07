---
title: "AVCaptureDevice.WhiteBalanceMode"
path: /documentation/avfoundation/avcapturedevice/whitebalancemode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/whitebalancemode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureDevice.WhiteBalanceMode

*Enumeration*

Constants to specify the white balance mode of a capture device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
enum WhiteBalanceMode
```

## Topics

### White balance modes

- [`AVCaptureDevice.WhiteBalanceMode.locked`](whitebalancemode-swift.enum/locked.md) — A mode that locks the white balance state.
- [`AVCaptureDevice.WhiteBalanceMode.autoWhiteBalance`](whitebalancemode-swift.enum/autowhitebalance.md) — A mode that automatically manages white balance.
- [`AVCaptureDevice.WhiteBalanceMode.continuousAutoWhiteBalance`](whitebalancemode-swift.enum/continuousautowhitebalance.md) — A mode that continuously monitors white balance and adjusts when necessary.

### Initializers

- [`init(rawValue:)`](whitebalancemode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring automatic white balance

- [`isWhiteBalanceModeSupported(_:)`](iswhitebalancemodesupported(__)~60c53b.md) — Returns a Boolean value that indicates whether the device supports the specified white balance mode.
- [`whiteBalanceMode`](whitebalancemode-swift.property.md) — The current white balance mode.
