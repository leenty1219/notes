---
title: "HKVisionEye"
path: /documentation/healthkit/hkvisioneye
url: https://developer.apple.com/documentation/healthkit/hkvisioneye
kind: enum
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKVisionEye

*Enumeration*

A value that specifies the eye for a vision prescription.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum HKVisionEye
```

## Topics

### Eyes

- [`HKVisionEye.left`](hkvisioneye/left.md) — The left eye.
- [`HKVisionEye.right`](hkvisioneye/right.md) — The right eye.

### Initializers

- [`init(rawValue:)`](hkvisioneye/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing lens specification data

- [`eye`](hkvisionprism/eye.md) — A value indicating which eye the correction applies to.
- [`amount`](hkvisionprism/amount.md) — The strength of the correction.
- [`angle`](hkvisionprism/angle.md) — The orientation of the adjustment.
- [`horizontalAmount`](hkvisionprism/horizontalamount.md) — The strength of the horizontal correction.
- [`horizontalBase`](hkvisionprism/horizontalbase.md) — The orientation of the horizontal portion of the correction.
- [`verticalAmount`](hkvisionprism/verticalamount.md) — The strength of the vertical correction.
- [`verticalBase`](hkvisionprism/verticalbase.md) — The orientation of the vertical portion of the correction.
- [`HKPrismBase`](hkprismbase.md) — The orientation of the prism correction, represented by the location of the prism’s base (the thickest part of the prism).
