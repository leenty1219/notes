---
title: "AsyncCharacterSequence"
path: /documentation/foundation/asynccharactersequence
url: https://developer.apple.com/documentation/foundation/asynccharactersequence
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AsyncCharacterSequence

*Structure*

An asynchronous sequence of characters.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AsyncCharacterSequence<Base> where Base : AsyncSequence, Base.Element == UInt8
```

## Topics

### Type Aliases

- [`AsyncCharacterSequence.Element`](asynccharactersequence/element.md) — The type of elements produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`AsyncLineSequence`](asynclinesequence.md) — An asynchronous sequence of lines of text.
- [`AsyncUnicodeScalarSequence`](asyncunicodescalarsequence.md) — An asychronous sequence of Unicode scalar values.
- [`Expression`](expression.md)
- [`NSAttributedStringFormattingContextKey`](nsattributedstringformattingcontextkey.md) — A type that represents a key in the formatting context dictionary.
- [`NSKeyValueChangeKey`](nskeyvaluechangekey.md) — The keys that can appear in the change dictionary.
- [`NSKeyValueObservedChange`](nskeyvalueobservedchange.md)
- [`NSKeyValueOperator`](nskeyvalueoperator.md) — These constants define the available array operators. See [Using Collection Operators](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/CollectionOperators.html) for more information.
- [`PresentationIntent`](presentationintent.md) — A type that defines presentation intent for blocks of characters like paragraphs, lists, block quotes, and tables.
