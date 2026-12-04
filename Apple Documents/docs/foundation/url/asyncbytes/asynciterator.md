---
title: "URL.AsyncBytes.AsyncIterator"
path: /documentation/foundation/url/asyncbytes/asynciterator
url: https://developer.apple.com/documentation/foundation/url/asyncbytes/asynciterator
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# URL.AsyncBytes.AsyncIterator

*Structure*

The iterator type that produces elements of this asynchronous sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct AsyncIterator
```

## Topics

### Producing iterator values

- [`next()`](asynciterator/next().md) — Asynchronously advances to the next element and returns it, or ends the sequence if there is no next element.

### Supporting types

- [`URL.AsyncBytes.Element`](element.md) — The type of element produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating an iterator

- [`makeAsyncIterator()`](makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.
