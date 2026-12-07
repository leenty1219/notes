---
title: "Data.Iterator"
path: /documentation/foundation/data/iterator
url: https://developer.apple.com/documentation/foundation/data/iterator
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Data.Iterator

*Structure*

An iterator that operates over the contents of data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Iterator
```

## Relationships

### Conforms To

- [`IteratorProtocol`](../../swift/iteratorprotocol.md) — A type that supplies the values of a sequence one at a time.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Iterating Over Bytes

- [`makeIterator()`](makeiterator().md) — Returns an iterator over the contents of the data.
- [`enumerateBytes(_:)`](enumeratebytes(__)~6bc357.md) — Enumerates the contents of the data’s buffer.
