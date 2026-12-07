---
title: "receive(subscription:)"
path: /documentation/combine/subscribers/assign/receive(subscription:)
url: https://developer.apple.com/documentation/combine/subscribers/assign/receive(subscription:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(subscription:)

*Instance Method*

Tells the subscriber that it has successfully subscribed to the publisher and may request items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final func receive(subscription: any Subscription)
```

## Parameters

- `subscription`: A subscription that represents the connection between publisher and subscriber.

## Discussion

Use the received [`Subscription`](../../subscription.md) to request items from the publisher.

## See Also

### Receiving life cycle events

- [`receive(completion:)`](receive(completion_)~1fb3fb.md) — Tells the subscriber that the publisher has completed publishing, either normally or with an error.
