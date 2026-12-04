---
title: "HKPrismBase"
path: /documentation/healthkit/hkprismbase
url: https://developer.apple.com/documentation/healthkit/hkprismbase
kind: enum
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKPrismBase

*Enumeration*

The orientation of the prism correction, represented by the location of the prism’s base (the thickest part of the prism).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum HKPrismBase
```

## Topics

### Prism Base

- [`HKPrismBase.none`](hkprismbase/none.md) — No prism correction.
- [`HKPrismBase.up`](hkprismbase/up.md) — The prism’s base is at the top of the lens.
- [`HKPrismBase.down`](hkprismbase/down.md) — The prism’s base is at the bottom of the lens.
- [`HKPrismBase.in`](hkprismbase/in.md) — The prism base is on the inside edge of the lens.
- [`HKPrismBase.out`](hkprismbase/out.md) — The prism base is on the outside edge of the lens.

### Initializers

- [`init(rawValue:)`](hkprismbase/init(rawvalue_)~856649.md)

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
- [`HKVisionEye`](hkvisioneye.md) — A value that specifies the eye for a vision prescription.
- [`amount`](hkvisionprism/amount.md) — The strength of the correction.
- [`angle`](hkvisionprism/angle.md) — The orientation of the adjustment.
- [`horizontalAmount`](hkvisionprism/horizontalamount.md) — The strength of the horizontal correction.
- [`horizontalBase`](hkvisionprism/horizontalbase.md) — The orientation of the horizontal portion of the correction.
- [`verticalAmount`](hkvisionprism/verticalamount.md) — The strength of the vertical correction.
- [`verticalBase`](hkvisionprism/verticalbase.md) — The orientation of the vertical portion of the correction.
