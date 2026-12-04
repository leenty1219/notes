---
title: "AVCaptionConversionAdjustment.AdjustmentType"
path: /documentation/avfoundation/avcaptionconversionadjustment/adjustmenttype-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionadjustment/adjustmenttype-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionConversionAdjustment.AdjustmentType

*Structure*

Constants that indicate an adjustment type.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
struct AdjustmentType
```

## Topics

### Adjustment types

- [`timeRange`](adjustmenttype-swift.struct/timerange.md) — Indicates a timing adjustment.

### Initializers

- [`init(rawValue:)`](adjustmenttype-swift.struct/init(rawvalue_)~856649.md) — Creates an adjustment type with a string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the adjustment type

- [`adjustmentType`](adjustmenttype-swift.property.md) — The type of caption conversion adjustment.
- [`AVCaptionConversionTimeRangeAdjustment`](../avcaptionconversiontimerangeadjustment.md) — An object that describes an adjustment to the time range of one or more captions.
