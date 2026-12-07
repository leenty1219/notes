---
title: "CVSenselSitingOffsets"
path: /documentation/corevideo/cvsenselsitingoffsets
url: https://developer.apple.com/documentation/corevideo/cvsenselsitingoffsets
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVSenselSitingOffsets

*Structure*

Siting offsets, relative to pixel center, of individual sensels/components constituting each pixel.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CVSenselSitingOffsets
```

## Topics

### Structures

- [`CVSenselSitingOffsets.Offset`](cvsenselsitingoffsets/offset.md) — Siting offset of a component, relative to pixel center.

### Initializers

- [`init(red:green:blue:alpha:)`](cvsenselsitingoffsets/init(red_green_blue_alpha_)~e9cfc9.md)

### Instance Properties

- [`alpha`](cvsenselsitingoffsets/alpha.md)
- [`blue`](cvsenselsitingoffsets/blue.md)
- [`green`](cvsenselsitingoffsets/green.md)
- [`red`](cvsenselsitingoffsets/red.md)

### Type Properties

- [`zero`](cvsenselsitingoffsets/zero.md)

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CVPixelFormatDescription`](cvpixelformatdescription.md) — Defines a pixel format which can be used to create custom pixel buffer types.
- [`CVFillExtendedPixelsCallBackData`](cvfillextendedpixelscallbackdata.md) — A structure for holding information that describes a custom extended pixel fill algorithm.
- [`CVPixelFormatType`](cvpixelformattype.md) — Identifier for a pixel format type
- [`CVSenselArrayPattern`](cvsenselarraypattern.md) — Pattern indicating sensel arrangement.
