---
title: "Subscribers.Completion"
path: /documentation/combine/subscribers/completion
url: https://developer.apple.com/documentation/combine/subscribers/completion
kind: enum
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Subscribers.Completion

*Enumeration*

A signal that a publisher doesn’t produce additional elements, either due to normal completion or an error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen enum Completion<Failure> where Failure : Error
```

## Mentioned in

- [Receiving and Handling Events with Combine](../receiving-and-handling-events-with-combine.md)

## Topics

### Completion states

- [`Subscribers.Completion.finished`](completion/finished.md) — The publisher finished normally.
- [`Subscribers.Completion.failure(_:)`](completion/failure(__)~c3e453.md) — The publisher stopped publishing due to the indicated error.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Receiving life cycle events

- [`receive(subscription:)`](../subscriber/receive(subscription_)~ff78dc.md) — Tells the subscriber that it has successfully subscribed to the publisher and may request items.
- [`receive(completion:)`](../subscriber/receive(completion_)~1fb3fb.md) — Tells the subscriber that the publisher has completed publishing, either normally or with an error.
