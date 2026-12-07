---
title: "CGTextEncoding"
path: /documentation/coregraphics/cgtextencoding
url: https://developer.apple.com/documentation/coregraphics/cgtextencoding
kind: enum
module: Core Graphics
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CGTextEncoding

*Enumeration*

Text encodings for fonts.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
enum CGTextEncoding
```

## Overview

For more information on setting the font in a graphics context, see [`selectFont(name:size:textEncoding:)`](cgcontext/selectfont(name_size_textencoding_)~b769b4.md).

## Topics

### Constants

- [`CGTextEncoding.encodingFontSpecific`](cgtextencoding/encodingfontspecific.md) — The built-in encoding of the font.
- [`CGTextEncoding.encodingMacRoman`](cgtextencoding/encodingmacroman.md) — The MacRoman encoding. MacRoman is an ASCII variant originally created for use in the Mac OS, in which characters 127 and lower are ASCII, and characters 128 and higher are non-English characters and symbols.

### Initializers

- [`init(rawValue:)`](cgtextencoding/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`CGPathFillRule`](cgpathfillrule.md) — Rules for determining which regions are interior to a path, used by the [`fillPath(using:)`](cgcontext/fillpath(using_)~fdc08a.md) and [`clip(using:)`](cgcontext/clip(using_)~38d95c.md) methods.
