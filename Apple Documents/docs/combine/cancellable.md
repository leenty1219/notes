---
title: "Cancellable"
path: /documentation/combine/cancellable
url: https://developer.apple.com/documentation/combine/cancellable
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Cancellable

*Protocol*

A protocol indicating that an activity or action supports cancellation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol Cancellable
```

## Mentioned in

- [Receiving and Handling Events with Combine](receiving-and-handling-events-with-combine.md)
- [Controlling Publishing with Connectable Publishers](controlling-publishing-with-connectable-publishers.md)

## Overview

Calling [`cancel()`](cancellable/cancel().md) frees up any allocated resources. It also stops side effects such as timers, network access, or disk I/O.

## Topics

### Canceling actions

- [`cancel()`](cancellable/cancel().md) — Cancel the activity.

### Storing instances

- [`store(in:)`](cancellable/store(in_)-35vnt~3dabb6.md) — Stores this cancellable instance in the specified collection.
- [`store(in:)`](cancellable/store(in_)-95sfl~966b24.md) — Stores this cancellable instance in the specified set.

### Instance Methods

- [`storeWhileEntityActive(_:)`](cancellable/storewhileentityactive(__)~684cf6.md) — Retains the `Cancellable` as long as the entity is active (see `Entity.isActive`). If the entity is deactivated, the `Cancellable` is released.

## Relationships

### Inherited By

- [`Subscription`](subscription.md) — A protocol representing the connection of a subscriber to a publisher.

### Conforming Types

- [`AnyCancellable`](anycancellable.md) — A type-erasing cancellable object that executes a provided closure when canceled.
- [`Subscribers.Assign`](subscribers/assign.md) — A simple subscriber that assigns received elements to a property indicated by a key path.
- [`Subscribers.Sink`](subscribers/sink.md) — A simple subscriber that requests an unlimited number of values upon subscription.

## See Also

### Publishers

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.
- [`Publishers`](publishers.md) — A namespace for types that serve as publishers.
- [`AnyPublisher`](anypublisher.md) — A publisher that performs type erasure by wrapping another publisher.
- [`Published`](published.md) — A type that publishes a property marked with an attribute.
- [`AnyCancellable`](anycancellable.md) — A type-erasing cancellable object that executes a provided closure when canceled.
