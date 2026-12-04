---
title: "AVCaption.Decoration"
path: /documentation/avfoundation/avcaption/decoration
url: https://developer.apple.com/documentation/avfoundation/avcaption/decoration
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.Decoration

*Structure*

Text decorations for caption text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
struct Decoration
```

## Topics

### Decorations

- [`underline`](decoration/underline.md) — A decoration representing a line under the text.
- [`lineThrough`](decoration/linethrough.md) — A decoration representing a line through the text.
- [`overline`](decoration/overline.md) — A decoration representing a line over the text.

### Initializers

- [`init(rawValue:)`](decoration/init(rawvalue_)~856649.md) — Creates a caption decoration by using a string.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing font styles

- [`fontStyle(at:)`](fontstyle(at_)~e972e0.md) — Returns the font style and range at the index position.
- [`AVCaption.FontStyle`](fontstyle.md) — Font styles for caption text.
- [`fontWeight(at:)`](fontweight(at_)~7fd240.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](fontweight.md) — Font weights for a caption.
- [`decoration(at:)`](decoration(at_)~78c120.md) — Returns the text decoration at the index position.
