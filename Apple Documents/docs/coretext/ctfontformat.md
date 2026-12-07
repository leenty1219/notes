---
title: "CTFontFormat"
path: /documentation/coretext/ctfontformat
url: https://developer.apple.com/documentation/coretext/ctfontformat
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontFormat

*Enumeration*

The recognized format of the font.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFontFormat
```

## Overview

Use the values of this enumeration for [`kCTFontFormatAttribute`](kctfontformatattribute.md).

## Topics

### Font Formats

- [`CTFontFormat.unrecognized`](ctfontformat/unrecognized.md) — The font is not a recognized format.
- [`CTFontFormat.openTypePostScript`](ctfontformat/opentypepostscript.md) — The font is an OpenType format containing PostScript data.
- [`CTFontFormat.openTypeTrueType`](ctfontformat/opentypetruetype.md) — The font is an OpenType format containing TrueType data.
- [`CTFontFormat.trueType`](ctfontformat/truetype.md) — The font is a recognized TrueType format.
- [`CTFontFormat.postScript`](ctfontformat/postscript.md) — The font is a recognized PostScript format.
- [`CTFontFormat.bitmap`](ctfontformat/bitmap.md) — The font is a bitmap-only format.

### Initializers

- [`init(rawValue:)`](ctfontformat/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`kCTFontFormatAttribute`](kctfontformatattribute.md) — The recognized format of the font.

### Accessing Font Attributes

- [Font Attributes](font-attributes.md) — The keys for accessing font attributes from a font descriptor.
- [`CTFontOrientation`](ctfontorientation.md) — The intended rendering orientation of the font for obtaining glyph metrics.
- [`CTFontPriority`](ctfontpriority.md) — The priority of font descriptors when resolving duplicates and sorting match results.
