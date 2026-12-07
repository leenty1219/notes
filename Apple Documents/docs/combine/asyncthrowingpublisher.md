---
title: "AsyncThrowingPublisher"
path: /documentation/combine/asyncthrowingpublisher
url: https://developer.apple.com/documentation/combine/asyncthrowingpublisher
kind: struct
module: Combine
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AsyncThrowingPublisher

*Structure*

A publisher that exposes its elements as a throwing asynchronous sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AsyncThrowingPublisher<P> where P : Publisher
```

## Overview

`AsyncThrowingPublisher` conforms to [`AsyncSequence`](../swift/asyncsequence.md), which allows callers to receive values with the `for`-`await`-`in` syntax, rather than attaching a [`Subscriber`](subscriber.md). If the upstream publisher terminates with an error, `AsyncThrowingPublisher` throws the error to the awaiting caller.

Use the [`values`](publisher/values-v7nz.md) property of the [`Publisher`](publisher.md) protocol to wrap an existing publisher with an instance of this type.

## Topics

### Creating an asynchronous publisher

- [`init(_:)`](asyncthrowingpublisher/init(__)~00a2b9.md) — Creates a publisher that exposes elements received from an upstream publisher as a throwing asynchronous sequence.

### Creating an iterator

- [`makeAsyncIterator()`](asyncthrowingpublisher/makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.
- [`AsyncThrowingPublisher.Iterator`](asyncthrowingpublisher/iterator.md) — The iterator that produces elements of the asynchronous publisher sequence.

### Supporting types

- [`AsyncThrowingPublisher.Element`](asyncthrowingpublisher/element.md) — The type of element produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Asynchronous Publishers

- [`AsyncPublisher`](asyncpublisher.md) — A publisher that exposes its elements as an asynchronous sequence.
