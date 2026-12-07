---
title: "CustomCombineIdentifierConvertible"
path: /documentation/combine/customcombineidentifierconvertible
url: https://developer.apple.com/documentation/combine/customcombineidentifierconvertible
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CustomCombineIdentifierConvertible

*Protocol*

A protocol for uniquely identifying publisher streams.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol CustomCombineIdentifierConvertible
```

## Overview

If you create a custom [`Subscription`](subscription.md) or [`Subscriber`](subscriber.md) type, implement this protocol so that development tools can uniquely identify publisher chains in your app. If your type is a class, Combine provides an implementation of [`combineIdentifier`](customcombineidentifierconvertible/combineidentifier.md) for you. If your type is a structure, set up the identifier as follows:

```swift
let combineIdentifier = CombineIdentifier()
```

## Topics

### Identifying publisher streams

- [`combineIdentifier`](customcombineidentifierconvertible/combineidentifier.md) — A unique identifier for identifying publisher streams.

## Relationships

### Inherited By

- [`Subscriber`](subscriber.md) — A protocol that declares a type that can receive input from a publisher.
- [`Subscription`](subscription.md) — A protocol representing the connection of a subscriber to a publisher.

### Conforming Types

- [`AnySubscriber`](anysubscriber.md) — A type-erasing subscriber.
- [`Subscribers.Assign`](subscribers/assign.md) — A simple subscriber that assigns received elements to a property indicated by a key path.
- [`Subscribers.Sink`](subscribers/sink.md) — A simple subscriber that requests an unlimited number of values upon subscription.

## See Also

### Debugging Identifiers

- [`CombineIdentifier`](combineidentifier.md) — A unique identifier for identifying publisher streams.
