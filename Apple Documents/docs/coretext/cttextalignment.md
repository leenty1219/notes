---
title: "CTTextAlignment"
path: /documentation/coretext/cttextalignment
url: https://developer.apple.com/documentation/coretext/cttextalignment
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTTextAlignment

*Enumeration*

Constants that specify text alignment.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTTextAlignment
```

## Topics

### Constants

- [`CTTextAlignment.left`](cttextalignment/left.md) — Text is visually left-aligned.
- [`CTTextAlignment.right`](cttextalignment/right.md) — Text is visually right-aligned.
- [`CTTextAlignment.center`](cttextalignment/center.md) — Text is visually center-aligned.
- [`CTTextAlignment.justified`](cttextalignment/justified.md) — Text is fully justified.
- [`CTTextAlignment.natural`](cttextalignment/natural.md) — Text uses the natural alignment of the text’s script.

### Initializers

- [`init(_:)`](cttextalignment/init(__)~00a2b9.md) — Converts a UIKit text alignment constant value to the matching constant value that Core Text uses.
- [`init(rawValue:)`](cttextalignment/init(rawvalue_)~856649.md)

### Deprecated

- [`kCTLeftTextAlignment`](cttextalignment/kctlefttextalignment.md) — Text is visually left-aligned. *(deprecated)*
- [`kCTRightTextAlignment`](cttextalignment/kctrighttextalignment.md) — Text is visually right-aligned. *(deprecated)*
- [`kCTCenterTextAlignment`](cttextalignment/kctcentertextalignment.md) — Text is visually center-aligned. *(deprecated)*
- [`kCTJustifiedTextAlignment`](cttextalignment/kctjustifiedtextalignment.md) — Text is fully justified. *(deprecated)*
- [`kCTNaturalTextAlignment`](cttextalignment/kctnaturaltextalignment.md) — Text uses the natural alignment of the text’s script. *(deprecated)*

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

- [`CTLineBreakMode`](ctlinebreakmode.md) — These constants specify what happens when a line is too long for its frame.
- [`CTWritingDirection`](ctwritingdirection.md) — These constants specify the writing direction.
- [`CTParagraphStyleSpecifier`](ctparagraphstylespecifier.md) — Constants used to query and modify a paragraph style object.
