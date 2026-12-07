---
title: "AVCaption.Ruby.Position"
path: /documentation/avfoundation/avcaption/ruby/position-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaption/ruby/position-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.Ruby.Position

*Enumeration*

Constants that indicate ruby text positions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum Position
```

## Topics

### Ruby positions

- [`AVCaption.Ruby.Position.before`](position-swift.enum/before.md) — Display ruby text above horizontal text, or to the right of vertical text in a right-to-left block progression.
- [`AVCaption.Ruby.Position.after`](position-swift.enum/after.md) — Display ruby text below horizontal text, or to the left of vertical text in a right-to-left block progression.

### Initializers

- [`init(rawValue:)`](position-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing text properties

- [`text`](text.md) — The ruby text.
- [`position`](position-swift.property.md) — The ruby text position.
- [`alignment`](alignment-swift.property.md) — The ruby text alignment.
- [`AVCaption.Ruby.Alignment`](alignment-swift.enum.md) — Constants that indicate ruby text alignments.
