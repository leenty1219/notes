---
title: "Subscribers.Sink"
path: /documentation/combine/subscribers/sink
url: https://developer.apple.com/documentation/combine/subscribers/sink
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Subscribers.Sink

*Class*

A simple subscriber that requests an unlimited number of values upon subscription.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class Sink<Input, Failure> where Failure : Error
```

## Mentioned in

- [Processing Published Elements with Subscribers](../processing-published-elements-with-subscribers.md)

## Topics

### Creating a sink subscriber

- [`init(receiveCompletion:receiveValue:)`](sink/init(receivecompletion_receivevalue_)~126dd1.md) — Initializes a sink with the provided closures.

### Inspecting subscriber properties

- [`receiveValue`](sink/receivevalue.md) — The closure to execute on receipt of a value.
- [`receiveCompletion`](sink/receivecompletion.md) — The closure to execute on completion.

## Relationships

### Conforms To

- [`Cancellable`](../cancellable.md) — A protocol indicating that an activity or action supports cancellation.
- [`CustomCombineIdentifierConvertible`](../customcombineidentifierconvertible.md) — A protocol for uniquely identifying publisher streams.
- [`CustomPlaygroundDisplayConvertible`](../../swift/customplaygrounddisplayconvertible.md) — A type that supplies a custom description for playground logging.
- [`CustomReflectable`](../../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Subscriber`](../subscriber.md) — A protocol that declares a type that can receive input from a publisher.

## See Also

### Using convenience subscribers

- [`Subscribers.Assign`](assign.md) — A simple subscriber that assigns received elements to a property indicated by a key path.
