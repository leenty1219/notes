---
title: "CTLineBreakMode"
path: /documentation/coretext/ctlinebreakmode
url: https://developer.apple.com/documentation/coretext/ctlinebreakmode
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTLineBreakMode

*Enumeration*

These constants specify what happens when a line is too long for its frame.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTLineBreakMode
```

## Topics

### Constants

- [`CTLineBreakMode.byWordWrapping`](ctlinebreakmode/bywordwrapping.md)
- [`CTLineBreakMode.byCharWrapping`](ctlinebreakmode/bycharwrapping.md)
- [`CTLineBreakMode.byClipping`](ctlinebreakmode/byclipping.md)
- [`CTLineBreakMode.byTruncatingHead`](ctlinebreakmode/bytruncatinghead.md)
- [`CTLineBreakMode.byTruncatingTail`](ctlinebreakmode/bytruncatingtail.md)
- [`CTLineBreakMode.byTruncatingMiddle`](ctlinebreakmode/bytruncatingmiddle.md)

### Initializers

- [`init(rawValue:)`](ctlinebreakmode/init(rawvalue_)~856649.md)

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

- [`CTTextAlignment`](cttextalignment.md) — Constants that specify text alignment.
- [`CTWritingDirection`](ctwritingdirection.md) — These constants specify the writing direction.
- [`CTParagraphStyleSpecifier`](ctparagraphstylespecifier.md) — Constants used to query and modify a paragraph style object.
