---
title: "AVCaption.FontStyle"
path: /documentation/avfoundation/avcaption/fontstyle
url: https://developer.apple.com/documentation/avfoundation/avcaption/fontstyle
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.FontStyle

*Enumeration*

Font styles for caption text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum FontStyle
```

## Topics

### Font styles

- [`AVCaption.FontStyle.unknown`](fontstyle/unknown.md) — An unknown font style.
- [`AVCaption.FontStyle.normal`](fontstyle/normal.md) — A normal font style.
- [`AVCaption.FontStyle.italic`](fontstyle/italic.md) — An italic font style.

### Initializers

- [`init(rawValue:)`](fontstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing font styles

- [`fontStyle(at:)`](fontstyle(at_)~e972e0.md) — Returns the font style and range at the index position.
- [`fontWeight(at:)`](fontweight(at_)~7fd240.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`decoration(at:)`](decoration(at_)~78c120.md) — Returns the text decoration at the index position.
- [`AVCaption.Decoration`](decoration.md) — Text decorations for caption text.
