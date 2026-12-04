---
title: "send(completion:)"
path: /documentation/combine/subject/send(completion:)
url: https://developer.apple.com/documentation/combine/subject/send(completion:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# send(completion:)

*Instance Method*

Sends a completion signal to the subscriber.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func send(completion: Subscribers.Completion<Self.Failure>)
```

## Parameters

- `completion`: A `Completion` instance which indicates whether publishing has finished normally or failed with an error.

## Mentioned in

- [Using Combine for Your App’s Asynchronous Code](../using-combine-for-your-app-s-asynchronous-code.md)

## See Also

### Delivering life cycle events to subscribers

- [`send(subscription:)`](send(subscription_)~44b6c6.md) — Sends a subscription to the subscriber.
