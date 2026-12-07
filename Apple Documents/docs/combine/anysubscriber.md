---
title: "AnySubscriber"
path: /documentation/combine/anysubscriber
url: https://developer.apple.com/documentation/combine/anysubscriber
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AnySubscriber

*Structure*

A type-erasing subscriber.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct AnySubscriber<Input, Failure> where Failure : Error
```

## Overview

Use an [`AnySubscriber`](anysubscriber.md) to wrap an existing subscriber whose details you don’t want to expose. You can also use [`AnySubscriber`](anysubscriber.md) to create a custom subscriber by providing closures for the methods defined in [`Subscriber`](subscriber.md), rather than implementing [`Subscriber`](subscriber.md) directly.

## Topics

### Creating a type-erased subscriber

- [`init(_:)`](anysubscriber/init(__)-2dbfs~8d8616.md) — Creates a type-erasing subscriber to wrap an existing subscriber.
- [`init(_:)`](anysubscriber/init(__)-3t3eh~fa0351.md) — Creates a type-erasing subscriber to wrap an existing subscriber.
- [`init(receiveSubscription:receiveValue:receiveCompletion:)`](anysubscriber/init(receivesubscription_receivevalue_receivecompletion_)~dc64e5.md) — Creates a type-erasing subscriber that executes the provided closures.

## Relationships

### Conforms To

- [`CustomCombineIdentifierConvertible`](customcombineidentifierconvertible.md) — A protocol for uniquely identifying publisher streams.
- [`CustomPlaygroundDisplayConvertible`](../swift/customplaygrounddisplayconvertible.md) — A type that supplies a custom description for playground logging.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Subscriber`](subscriber.md) — A protocol that declares a type that can receive input from a publisher.

## See Also

### Subscribers

- [Processing Published Elements with Subscribers](processing-published-elements-with-subscribers.md) — Apply back pressure to precisely control when publishers produce elements.
- [`Subscriber`](subscriber.md) — A protocol that declares a type that can receive input from a publisher.
- [`Subscribers`](subscribers.md) — A namespace for types that serve as subscribers.
- [`Subscription`](subscription.md) — A protocol representing the connection of a subscriber to a publisher.
- [`Subscriptions`](subscriptions.md) — A namespace for symbols related to subscriptions.
