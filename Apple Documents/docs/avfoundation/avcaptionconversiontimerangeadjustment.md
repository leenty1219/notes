---
title: "AVCaptionConversionTimeRangeAdjustment"
path: /documentation/avfoundation/avcaptionconversiontimerangeadjustment
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversiontimerangeadjustment
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionConversionTimeRangeAdjustment

*Class*

An object that describes an adjustment to the time range of one or more captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionConversionTimeRangeAdjustment
```

## Topics

### Accessing time offsets

- [`startTimeOffset`](avcaptionconversiontimerangeadjustment/starttimeoffset.md) — The time value by which the system offsets the start times of captions to correct a problem.
- [`durationOffset`](avcaptionconversiontimerangeadjustment/durationoffset.md) — The time value by which the system offsets the durations of captions to correct a problem.

## Relationships

### Inherits From

- [`AVCaptionConversionAdjustment`](avcaptionconversionadjustment.md) — An object that describes an adjustment to correct a problem found during validation of a caption conversion.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the adjustment type

- [`adjustmentType`](avcaptionconversionadjustment/adjustmenttype-swift.property.md) — The type of caption conversion adjustment.
- [`AVCaptionConversionAdjustment.AdjustmentType`](avcaptionconversionadjustment/adjustmenttype-swift.struct.md) — Constants that indicate an adjustment type.
