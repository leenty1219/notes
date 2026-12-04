---
title: "AVSemanticSegmentationMatte.MatteType"
path: /documentation/avfoundation/avsemanticsegmentationmatte/mattetype-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte/mattetype-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSemanticSegmentationMatte.MatteType

*Structure*

A structure that defines the types of segmentation matte images that you can capture along with the primary image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MatteType
```

## Topics

### Matte types

- [`hair`](mattetype-swift.struct/hair.md) — A matting image that segments the hair from all people in the visible field of view of an image.
- [`skin`](mattetype-swift.struct/skin.md) — A matting image that segments the skin from all people in the visible field of view of an image.
- [`teeth`](mattetype-swift.struct/teeth.md) — A matting image that segments the teeth from all people in the visible field of view of an image.
- [`glasses`](mattetype-swift.struct/glasses.md) — A matting image that segments eyeglasses and sunglasses from all people in the visible field of view of an image.

### Initializers

- [`init(rawValue:)`](mattetype-swift.struct/init(rawvalue_)~856649.md) — Creates a matte type with a string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a segmentation matte

- [`matteType`](mattetype-swift.property.md) — The semantic segmentation matte image type.
- [`mattingImage`](mattingimage.md) — The semantic segmentation matte’s internal image.
- [`pixelFormatType`](pixelformattype.md) — The pixel format type for this object’s internal matting image.
