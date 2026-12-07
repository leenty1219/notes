---
title: "AsyncPublisher"
path: /documentation/combine/asyncpublisher
url: https://developer.apple.com/documentation/combine/asyncpublisher
kind: struct
module: Combine
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AsyncPublisher

*Structure*

A publisher that exposes its elements as an asynchronous sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AsyncPublisher<P> where P : Publisher, P.Failure == Never
```

## Overview

`AsyncPublisher` conforms to [`AsyncSequence`](../swift/asyncsequence.md), which allows callers to receive values with the `for`-`await`-`in` syntax, rather than attaching a [`Subscriber`](subscriber.md).

Use the [`values`](publisher/values-1dm9r.md) property of the [`Publisher`](publisher.md) protocol to wrap an existing publisher with an instance of this type.

## Topics

### Creating an asynchronous publisher

- [`init(_:)`](asyncpublisher/init(__)~00a2b9.md) — Creates a publisher that exposes elements received from an upstream publisher as an asynchronous sequence.

### Creating an iterator

- [`makeAsyncIterator()`](asyncpublisher/makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.
- [`AsyncPublisher.Iterator`](asyncpublisher/iterator.md) — The iterator that produces elements of the asynchronous publisher sequence.

### Supporting types

- [`AsyncPublisher.Element`](asyncpublisher/element.md) — The type of element produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Asynchronous Publishers

- [`AsyncThrowingPublisher`](asyncthrowingpublisher.md) — A publisher that exposes its elements as a throwing asynchronous sequence.
