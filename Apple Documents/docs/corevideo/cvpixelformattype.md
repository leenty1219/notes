---
title: "CVPixelFormatType"
path: /documentation/corevideo/cvpixelformattype
url: https://developer.apple.com/documentation/corevideo/cvpixelformattype
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatType

*Structure*

Identifier for a pixel format type

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CVPixelFormatType
```

## Topics

### Instance Properties

- [`isCompressionAvailable`](cvpixelformattype/iscompressionavailable.md) — True if any of the planes of this format are compressed and hardware support is available.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CVPixelFormatDescription`](cvpixelformatdescription.md) — Defines a pixel format which can be used to create custom pixel buffer types.
- [`CVFillExtendedPixelsCallBackData`](cvfillextendedpixelscallbackdata.md) — A structure for holding information that describes a custom extended pixel fill algorithm.
- [`CVSenselSitingOffsets`](cvsenselsitingoffsets.md) — Siting offsets, relative to pixel center, of individual sensels/components constituting each pixel.
- [`CVSenselArrayPattern`](cvsenselarraypattern.md) — Pattern indicating sensel arrangement.
