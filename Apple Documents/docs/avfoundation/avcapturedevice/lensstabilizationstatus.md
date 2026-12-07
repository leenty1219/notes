---
title: "AVCaptureDevice.LensStabilizationStatus"
path: /documentation/avfoundation/avcapturedevice/lensstabilizationstatus
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/lensstabilizationstatus
kind: enum
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDevice.LensStabilizationStatus

*Enumeration*

Constants that indicate the status of optical image stabilization hardware during a bracketed photo capture.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
enum LensStabilizationStatus
```

## Topics

### Lens stabilization values

- [`AVCaptureDevice.LensStabilizationStatus.unsupported`](lensstabilizationstatus/unsupported.md) — Lens stabilization isn’t available on the device or device configuration that captured this photo.
- [`AVCaptureDevice.LensStabilizationStatus.off`](lensstabilizationstatus/off.md) — Lens stabilization isn’t specified for this photo capture.
- [`AVCaptureDevice.LensStabilizationStatus.active`](lensstabilizationstatus/active.md) — Lens stabilization was active for the full duration of the photo capture.
- [`AVCaptureDevice.LensStabilizationStatus.outOfRange`](lensstabilizationstatus/outofrange.md) — Lens stabilization was enabled for the photo capture, but device motion or capture duration exceeded the stabilization module’s correction limits.
- [`AVCaptureDevice.LensStabilizationStatus.unavailable`](lensstabilizationstatus/unavailable.md) — Lens stabilization was temporarily unavailable during the photo capture.

### Initializers

- [`init(rawValue:)`](lensstabilizationstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
