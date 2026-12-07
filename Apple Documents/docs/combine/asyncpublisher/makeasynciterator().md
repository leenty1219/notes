---
title: "makeAsyncIterator()"
path: /documentation/combine/asyncpublisher/makeasynciterator()
url: https://developer.apple.com/documentation/combine/asyncpublisher/makeasynciterator()
kind: method
module: Combine
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# makeAsyncIterator()

*Instance Method*

Creates the asynchronous iterator that produces elements of this asynchronous sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func makeAsyncIterator() -> AsyncPublisher<P>.Iterator
```

## Return Value

An instance of the `AsyncIterator` type used to produce elements of the asynchronous sequence.

## See Also

### Creating an iterator

- [`AsyncPublisher.Iterator`](iterator.md) — The iterator that produces elements of the asynchronous publisher sequence.
