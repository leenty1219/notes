---
title: "CGColorConversionInfoTransformType"
path: /documentation/coregraphics/cgcolorconversioninfotransformtype
url: https://developer.apple.com/documentation/coregraphics/cgcolorconversioninfotransformtype
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGColorConversionInfoTransformType

*Enumeration*

Constants describing how a color conversion uses color spaces.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGColorConversionInfoTransformType
```

## Topics

### Enumeration Cases

- [`CGColorConversionInfoTransformType.transformApplySpace`](cgcolorconversioninfotransformtype/transformapplyspace.md) — Specifies a color conversion between one color profile and another.
- [`CGColorConversionInfoTransformType.transformFromSpace`](cgcolorconversioninfotransformtype/transformfromspace.md) — Specifies a color conversion from a device color space to a color profile.
- [`CGColorConversionInfoTransformType.transformToSpace`](cgcolorconversioninfotransformtype/transformtospace.md) — Specifies a color conversion from a color profile to a device color space.

### Initializers

- [`init(rawValue:)`](cgcolorconversioninfotransformtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Color Conversion

- [`init(src:dst:)`](cgcolorconversioninfo/init(src_dst_)~7c52fd.md) — Creates a conversion between two specified color spaces.
- [`init(optionsSrc:dst:options:)`](cgcolorconversioninfo/init(optionssrc_dst_options_)~7fc5cf.md)
