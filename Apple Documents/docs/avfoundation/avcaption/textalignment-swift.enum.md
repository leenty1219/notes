---
title: "AVCaption.TextAlignment"
path: /documentation/avfoundation/avcaption/textalignment-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaption/textalignment-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.TextAlignment

*Enumeration*

Text alignment options for a caption.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum TextAlignment
```

## Topics

### Text alignments

- [`AVCaption.TextAlignment.start`](textalignment-swift.enum/start.md) — An alignment of the text to the start of the inline progression direction.
- [`AVCaption.TextAlignment.end`](textalignment-swift.enum/end.md) — An alignment of the text to the end of the inline progression direction.
- [`AVCaption.TextAlignment.center`](textalignment-swift.enum/center.md) — An alignment of the text to the center of the display.
- [`AVCaption.TextAlignment.left`](textalignment-swift.enum/left.md) — An alignment of the text to the left in horizontal writing mode, and top in vertical writing mode.
- [`AVCaption.TextAlignment.right`](textalignment-swift.enum/right.md) — An alignment of the text to the right in horizontal writing mode, and bottom in vertical writing mode.

### Initializers

- [`init(rawValue:)`](textalignment-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing alignment

- [`textAlignment`](textalignment-swift.property.md) — The alignment for the caption text.
