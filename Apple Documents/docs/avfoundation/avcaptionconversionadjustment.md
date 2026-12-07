---
title: "AVCaptionConversionAdjustment"
path: /documentation/avfoundation/avcaptionconversionadjustment
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionadjustment
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionConversionAdjustment

*Class*

An object that describes an adjustment to correct a problem found during validation of a caption conversion.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaptionConversionAdjustment
```

## Topics

### Accessing the adjustment type

- [`adjustmentType`](avcaptionconversionadjustment/adjustmenttype-swift.property.md) — The type of caption conversion adjustment.
- [`AVCaptionConversionAdjustment.AdjustmentType`](avcaptionconversionadjustment/adjustmenttype-swift.struct.md) — Constants that indicate an adjustment type.
- [`AVCaptionConversionTimeRangeAdjustment`](avcaptionconversiontimerangeadjustment.md) — An object that describes an adjustment to the time range of one or more captions.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCaptionConversionTimeRangeAdjustment`](avcaptionconversiontimerangeadjustment.md) — An object that describes an adjustment to the time range of one or more captions.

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

### Inspecting the warning

- [`warningType`](avcaptionconversionwarning/warningtype-swift.property.md) — A type that indicates the nature of the validation warning.
- [`rangeOfCaptions`](avcaptionconversionwarning/rangeofcaptions.md) — The range of the captions for which the system issued a warning.
- [`adjustment`](avcaptionconversionwarning/adjustment.md) — A correction the converter makes when it converts a caption to a specific format.
- [`AVCaptionConversionWarning.WarningType`](avcaptionconversionwarning/warningtype-swift.struct.md) — The type of a caption conversion warning.
