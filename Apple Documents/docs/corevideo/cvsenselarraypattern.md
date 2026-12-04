---
title: "CVSenselArrayPattern"
path: /documentation/corevideo/cvsenselarraypattern
url: https://developer.apple.com/documentation/corevideo/cvsenselarraypattern
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVSenselArrayPattern

*Enumeration*

Pattern indicating sensel arrangement.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum CVSenselArrayPattern
```

## Topics

### Enumeration Cases

- [`CVSenselArrayPattern.bayerBGGR`](cvsenselarraypattern/bayerbggr.md) — Top-left sensel of the frame is blue-filtered.
- [`CVSenselArrayPattern.bayerGBRG`](cvsenselarraypattern/bayergbrg.md) — Top-left sensel of the frame is green-filtered, with the top row alternating between green and blue-filtered sensels.
- [`CVSenselArrayPattern.bayerGRBG`](cvsenselarraypattern/bayergrbg.md) — Top-left sensel of the frame is green-filtered, with the top row alternating between green and red-filtered sensels.
- [`CVSenselArrayPattern.bayerRGGB`](cvsenselarraypattern/bayerrggb.md) — Top-left sensel of the frame is red-filtered.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CVPixelFormatDescription`](cvpixelformatdescription.md) — Defines a pixel format which can be used to create custom pixel buffer types.
- [`CVFillExtendedPixelsCallBackData`](cvfillextendedpixelscallbackdata.md) — A structure for holding information that describes a custom extended pixel fill algorithm.
- [`CVPixelFormatType`](cvpixelformattype.md) — Identifier for a pixel format type
- [`CVSenselSitingOffsets`](cvsenselsitingoffsets.md) — Siting offsets, relative to pixel center, of individual sensels/components constituting each pixel.
