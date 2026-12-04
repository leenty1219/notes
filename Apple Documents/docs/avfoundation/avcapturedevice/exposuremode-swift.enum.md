---
title: "AVCaptureDevice.ExposureMode"
path: /documentation/avfoundation/avcapturedevice/exposuremode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/exposuremode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureDevice.ExposureMode

*Enumeration*

Constants that specify the exposure mode of a capture device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
enum ExposureMode
```

## Topics

### Exposure modes

- [`AVCaptureDevice.ExposureMode.locked`](exposuremode-swift.enum/locked.md) — A mode that locks exposure for the device.
- [`AVCaptureDevice.ExposureMode.autoExpose`](exposuremode-swift.enum/autoexpose.md) — A mode that automatically adjusts the exposure one time, and then locks exposure for the device.
- [`AVCaptureDevice.ExposureMode.continuousAutoExposure`](exposuremode-swift.enum/continuousautoexposure.md) — A mode that continuously monitors exposure levels and automatically adjusts exposure when necessary.
- [`AVCaptureDevice.ExposureMode.custom`](exposuremode-swift.enum/custom.md) — A mode where an app manually sets the exposure duration and ISO values.

### Initializers

- [`init(rawValue:)`](exposuremode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing the exposure mode

- [`isExposureModeSupported(_:)`](isexposuremodesupported(__)~484de9.md) — Returns a Boolean value that indicates whether a device supports the specified exposure mode.
- [`exposureMode`](exposuremode-swift.property.md) — The exposure mode for the device.
