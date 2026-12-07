---
title: "CVPixelFormatDescription.Compatibility"
path: /documentation/corevideo/cvpixelformatdescription/compatibility
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescription/compatibility
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatDescription.Compatibility

*Structure*

A set of options that control compatibility between different pixel formats.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Compatibility
```

## Topics

### Type Properties

- [`cgBitmapContext`](compatibility/cgbitmapcontext.md) — The pixel format is compatible with a Core Graphics bitmap context.
- [`cgImage`](compatibility/cgimage.md) — The pixel format is compatible with a Core Graphics image.
- [`ioSurfaceCoreAnimation`](compatibility/iosurfacecoreanimation.md) — The CVPixelBuffer’s IOSurface is compatible with CoreAnimation CALayer.
- [`metalTexture`](compatibility/metaltexture.md) — The pixel format is compatible with a Metal texture.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.
