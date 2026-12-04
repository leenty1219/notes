---
title: "AVCaptureDevice.Position"
path: /documentation/avfoundation/avcapturedevice/position-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/position-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureDevice.Position

*Enumeration*

Constants that indicate the physical position of a capture device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
enum Position
```

## Topics

### Positions

- [`AVCaptureDevice.Position.front`](position-swift.enum/front.md) — A position on the user-facing side of an iOS device.
- [`AVCaptureDevice.Position.back`](position-swift.enum/back.md) — A position on the subject-facing side of an iOS device.
- [`AVCaptureDevice.Position.unspecified`](position-swift.enum/unspecified.md) — A position that’s unspecified.

### Initializers

- [`init(rawValue:)`](position-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying a device

- [`uniqueID`](uniqueid.md) — An identifier that uniquely identifies the device.
- [`modelID`](modelid.md) — A model identifier for the device.
- [`localizedName`](localizedname.md) — A localized device name for display in the user interface.
- [`manufacturer`](manufacturer.md) — A human-readable string for the manufacturer of the device.
- [`deviceType`](devicetype-swift.property.md) — The type of device, such as a built-in microphone or wide-angle camera.
- [`AVCaptureDevice.DeviceType`](devicetype-swift.struct.md) — A structure that defines the device types the framework supports.
- [`position`](position-swift.property.md) — The physical position of the capture device hardware.
