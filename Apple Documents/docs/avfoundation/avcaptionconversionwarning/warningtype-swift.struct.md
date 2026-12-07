---
title: "AVCaptionConversionWarning.WarningType"
path: /documentation/avfoundation/avcaptionconversionwarning/warningtype-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcaptionconversionwarning/warningtype-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionConversionWarning.WarningType

*Structure*

The type of a caption conversion warning.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
struct WarningType
```

## Topics

### Warning types

- [`excessMediaData`](warningtype-swift.struct/excessmediadata.md) — A type that indicates one or more captions exceed the media data capacity for media of the type and subtype that the conversion settings specify.

### Initializers

- [`init(rawValue:)`](warningtype-swift.struct/init(rawvalue_)~856649.md) — Creates a warning type with a string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the warning

- [`warningType`](warningtype-swift.property.md) — A type that indicates the nature of the validation warning.
- [`rangeOfCaptions`](rangeofcaptions.md) — The range of the captions for which the system issued a warning.
- [`adjustment`](adjustment.md) — A correction the converter makes when it converts a caption to a specific format.
- [`AVCaptionConversionAdjustment`](../avcaptionconversionadjustment.md) — An object that describes an adjustment to correct a problem found during validation of a caption conversion.
