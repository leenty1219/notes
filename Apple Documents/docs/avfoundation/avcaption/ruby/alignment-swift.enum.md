---
title: "AVCaption.Ruby.Alignment"
path: /documentation/avfoundation/avcaption/ruby/alignment-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaption/ruby/alignment-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.Ruby.Alignment

*Enumeration*

Constants that indicate ruby text alignments.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum Alignment
```

## Topics

### Text alignments

- [`AVCaption.Ruby.Alignment.start`](alignment-swift.enum/start.md) — An alignment with the ruby base and text at the left edge of horizontal text in a left-to-right inline progression, or at top of the vertical text in a top-to-bottom inline progression.
- [`AVCaption.Ruby.Alignment.center`](alignment-swift.enum/center.md) — An alignment with the ruby text at the center of ruby base.
- [`AVCaption.Ruby.Alignment.distributeSpaceBetween`](alignment-swift.enum/distributespacebetween.md) — An alignment with the ruby text so the spaces between the ruby text characters are equal.
- [`AVCaption.Ruby.Alignment.distributeSpaceAround`](alignment-swift.enum/distributespacearound.md) — An alignment with the ruby text so the spaces around each ruby text character are equal.

### Initializers

- [`init(rawValue:)`](alignment-swift.enum/init(rawvalue_)~856649.md)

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
- [`AVCaption.Ruby.Position`](position-swift.enum.md) — Constants that indicate ruby text positions.
- [`alignment`](alignment-swift.property.md) — The ruby text alignment.
