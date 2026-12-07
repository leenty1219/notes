---
title: "AsyncThrowingPublisher.Iterator"
path: /documentation/combine/asyncthrowingpublisher/iterator
url: https://developer.apple.com/documentation/combine/asyncthrowingpublisher/iterator
kind: struct
module: Combine
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AsyncThrowingPublisher.Iterator

*Structure*

The iterator that produces elements of the asynchronous publisher sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Iterator
```

## Topics

### Iterating over elements

- [`next()`](iterator/next().md) — Produces the next element in the prefix sequence.

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.

## See Also

### Creating an iterator

- [`makeAsyncIterator()`](makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.
