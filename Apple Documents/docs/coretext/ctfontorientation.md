---
title: "CTFontOrientation"
path: /documentation/coretext/ctfontorientation
url: https://developer.apple.com/documentation/coretext/ctfontorientation
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontOrientation

*Enumeration*

The intended rendering orientation of the font for obtaining glyph metrics.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFontOrientation
```

## Overview

Use the values of this enumeration for [`kCTFontOrientationAttribute`](kctfontorientationattribute.md).

## Topics

### Font Orientations

- [`CTFontOrientation.default`](ctfontorientation/default.md) — The native orientation of the font.
- [`CTFontOrientation.horizontal`](ctfontorientation/horizontal.md) — The horizontal orientation.
- [`CTFontOrientation.vertical`](ctfontorientation/vertical.md) — The vertical orientation.

### Deprecated Constants

- [`kCTFontDefaultOrientation`](ctfontorientation/kctfontdefaultorientation.md) — The native orientation of the font. *(deprecated)*
- [`kCTFontHorizontalOrientation`](ctfontorientation/kctfonthorizontalorientation.md) — The horizontal orientation. *(deprecated)*
- [`kCTFontVerticalOrientation`](ctfontorientation/kctfontverticalorientation.md) — The vertical orientation. *(deprecated)*

### Initializers

- [`init(rawValue:)`](ctfontorientation/init(rawvalue_)~856649.md)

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

- [`kCTFontOrientationAttribute`](kctfontorientationattribute.md) — The orientation for the glyphs of the font.

### Accessing Font Attributes

- [Font Attributes](font-attributes.md) — The keys for accessing font attributes from a font descriptor.
- [`CTFontFormat`](ctfontformat.md) — The recognized format of the font.
- [`CTFontPriority`](ctfontpriority.md) — The priority of font descriptors when resolving duplicates and sorting match results.
