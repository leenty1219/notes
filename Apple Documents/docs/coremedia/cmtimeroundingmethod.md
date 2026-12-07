---
title: "CMTimeRoundingMethod"
path: /documentation/coremedia/cmtimeroundingmethod
url: https://developer.apple.com/documentation/coremedia/cmtimeroundingmethod
kind: enum
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRoundingMethod

*Enumeration*

An enumeration of rounding methods to use when performing time calculations.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum CMTimeRoundingMethod
```

## Topics

### Default Rounding Method

- [`default`](cmtimeroundingmethod/default.md) — The default rounding method.

### Rounding Methods

- [`CMTimeRoundingMethod.roundHalfAwayFromZero`](cmtimeroundingmethod/roundhalfawayfromzero.md) — Rounds half away from zero.
- [`CMTimeRoundingMethod.roundAwayFromZero`](cmtimeroundingmethod/roundawayfromzero.md) — Rounds away from zero.
- [`CMTimeRoundingMethod.roundTowardZero`](cmtimeroundingmethod/roundtowardzero.md) — Rounds toward zero.
- [`CMTimeRoundingMethod.quickTime`](cmtimeroundingmethod/quicktime.md) — Rounds using the QuickTime method.
- [`CMTimeRoundingMethod.roundTowardPositiveInfinity`](cmtimeroundingmethod/roundtowardpositiveinfinity.md) — Rounds toward positive infinity.
- [`CMTimeRoundingMethod.roundTowardNegativeInfinity`](cmtimeroundingmethod/roundtowardnegativeinfinity.md) — Rounds toward negative infinity.

### Initializers

- [`init(rawValue:)`](cmtimeroundingmethod/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Changing the Timescale

- [`CMTimeConvertScale(_:timescale:method:)`](cmtimeconvertscale(__timescale_method_)~879898.md) — Converts the source time to a new timescale using the specified rounding method.
