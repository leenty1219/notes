---
title: "AVCaptureDevice.CenterStageControlMode"
path: /documentation/avfoundation/avcapturedevice/centerstagecontrolmode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/centerstagecontrolmode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 12.3+, tvOS 17.0+"
---

# AVCaptureDevice.CenterStageControlMode

*Enumeration*

Constants that indicate the current Center Stage control mode.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 12.3+, tvOS 17.0+

```swift
enum CenterStageControlMode
```

## Topics

### Control modes

- [`AVCaptureDevice.CenterStageControlMode.user`](centerstagecontrolmode-swift.enum/user.md) — The user controls Center Stage.
- [`AVCaptureDevice.CenterStageControlMode.app`](centerstagecontrolmode-swift.enum/app.md) — The app controls Center Stage.
- [`AVCaptureDevice.CenterStageControlMode.cooperative`](centerstagecontrolmode-swift.enum/cooperative.md) — A user and app cooperatively share control of Center Stage.

### Initializers

- [`init(rawValue:)`](centerstagecontrolmode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Center Stage

- [`isCenterStageActive`](iscenterstageactive.md) — A Boolean value that indicates whether Center Stage is active on a device.
- [`isCenterStageEnabled`](iscenterstageenabled.md) — A Boolean value that indicates whether a user or an app enabled Center Stage on a device.
- [`centerStageRectOfInterest`](centerstagerectofinterest.md) — The effective region within the output pixel buffer to perform Center Stage framing.
- [`centerStageControlMode`](centerstagecontrolmode-swift.type.property.md) — A value that indicates the current mode of Center Stage control.
