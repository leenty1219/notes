---
title: "receive(subscription:)"
path: /documentation/combine/subscriber/receive(subscription:)
url: https://developer.apple.com/documentation/combine/subscriber/receive(subscription:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(subscription:)

*Instance Method*

Tells the subscriber that it has successfully subscribed to the publisher and may request items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func receive(subscription: any Subscription)
```

## Parameters

- `subscription`: A subscription that represents the connection between publisher and subscriber.

## Discussion

Use the received [`Subscription`](../subscription.md) to request items from the publisher.

## See Also

### Receiving life cycle events

- [`receive(completion:)`](receive(completion_)~1fb3fb.md) — Tells the subscriber that the publisher has completed publishing, either normally or with an error.
- [`Subscribers.Completion`](../subscribers/completion.md) — A signal that a publisher doesn’t produce additional elements, either due to normal completion or an error.
