---
title: "Subscribers.Assign"
path: /documentation/combine/subscribers/assign
url: https://developer.apple.com/documentation/combine/subscribers/assign
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Subscribers.Assign

*Class*

A simple subscriber that assigns received elements to a property indicated by a key path.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class Assign<Root, Input>
```

## Mentioned in

- [Processing Published Elements with Subscribers](../processing-published-elements-with-subscribers.md)

## Topics

### Creating an assign subscriber

- [`init(object:keyPath:)`](assign/init(object_keypath_)~2de8c0.md) — Creates a subscriber to assign the value of a property indicated by a key path.

### Receiving elements

- [`receive(_:)`](assign/receive(__)~3c79b9.md) — Tells the subscriber that the publisher has produced an element.

### Receiving life cycle events

- [`receive(subscription:)`](assign/receive(subscription_)~ff78dc.md) — Tells the subscriber that it has successfully subscribed to the publisher and may request items.
- [`receive(completion:)`](assign/receive(completion_)~1fb3fb.md) — Tells the subscriber that the publisher has completed publishing, either normally or with an error.

### Inspecting the assigned property

- [`object`](assign/object.md) — The object that contains the property to assign.
- [`keyPath`](assign/keypath.md) — The key path that indicates the property to assign.

### Supporting Debugging

- [`customMirror`](assign/custommirror.md) — A mirror that reflects the subscriber.
- [`description`](assign/description.md) — A textual representation of this subscriber.
- [`playgroundDescription`](assign/playgrounddescription.md) — A custom playground description for this subscriber.

### Instance Methods

- [`cancel()`](assign/cancel().md) — Cancel the activity.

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

- [`Subscribers.Sink`](sink.md) — A simple subscriber that requests an unlimited number of values upon subscription.
