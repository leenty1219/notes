---
title: "CVPixelFormatDescription.Components"
path: /documentation/corevideo/cvpixelformatdescription/components-swift.struct
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescription/components-swift.struct
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatDescription.Components

*Structure*

Defines the color components represented by pixels in the buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Components
```

## Topics

### Type Properties

- [`alpha`](components-swift.struct/alpha.md) — Format contains alpha transparency data.
- [`grayscale`](components-swift.struct/grayscale.md) — Format contains grayscale color data.
- [`rgb`](components-swift.struct/rgb.md) — Format contains RGB color data.
- [`senselArray`](components-swift.struct/senselarray.md) — Format contains sensel data (for example Bayer RAW data).
- [`yCbCr`](components-swift.struct/ycbcr.md) — Format contains YCbCr color data.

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
