---
title: "AnyCancellable"
path: /documentation/combine/anycancellable
url: https://developer.apple.com/documentation/combine/anycancellable
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AnyCancellable

*Class*

A type-erasing cancellable object that executes a provided closure when canceled.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class AnyCancellable
```

## Mentioned in

- [Controlling Publishing with Connectable Publishers](controlling-publishing-with-connectable-publishers.md)

## Overview

Subscriber implementations can use this type to provide a “cancellation token” that makes it possible for a caller to cancel a publisher, but not to use the [`Subscription`](subscription.md) object to request items.

An [`AnyCancellable`](anycancellable.md) instance automatically calls [`cancel()`](cancellable/cancel().md) when deinitialized.

## Topics

### Creating a type-erased cancellable

- [`init(_:)`](anycancellable/init(__)-3icn3~e5cd6a.md) — Initializes the cancellable object with the given cancel-time closure.
- [`init(_:)`](anycancellable/init(__)-48fh3~010fd8.md)

### Storing instances

- [`store(in:)`](anycancellable/store(in_)-6cr9i~3baa83.md) — Stores this type-erasing cancellable instance in the specified collection.
- [`store(in:)`](anycancellable/store(in_)-3hyxs~ad27dd.md) — Stores this type-erasing cancellable instance in the specified set.

### Operators

- [`==(_:_:)`](anycancellable/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two instances are equal, as determined by comparing whether their references point to the same instance.

## Relationships

### Conforms To

- [`Cancellable`](cancellable.md) — A protocol indicating that an activity or action supports cancellation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Publishers

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.
- [`Publishers`](publishers.md) — A namespace for types that serve as publishers.
- [`AnyPublisher`](anypublisher.md) — A publisher that performs type erasure by wrapping another publisher.
- [`Published`](published.md) — A type that publishes a property marked with an attribute.
- [`Cancellable`](cancellable.md) — A protocol indicating that an activity or action supports cancellation.
