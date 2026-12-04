---
title: "AVCaptureDevice.SystemPressureState.Level"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureDevice.SystemPressureState.Level

*Structure*

A structure that defines system pressure state levels.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
struct Level
```

## Topics

### System pressure levels

- [`nominal`](level-swift.struct/nominal.md) — A level that indicates the system pressure is normal and not under pressure.
- [`fair`](level-swift.struct/fair.md) — A level that indicates that system pressure is slightly elevated.
- [`serious`](level-swift.struct/serious.md) — A level that indicates that system pressure is highly elevated.
- [`critical`](level-swift.struct/critical.md) — System pressure is critically elevated.
- [`shutdown`](level-swift.struct/shutdown.md) — System pressure is beyond critical, so the capture system has shut down.

### Initializers

- [`init(rawValue:)`](level-swift.struct/init(rawvalue_)~856649.md) — Creates a system pressure level from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Overall level

- [`level`](level-swift.property.md) — The overall level of performance constraints on the capture system.
