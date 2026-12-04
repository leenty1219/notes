---
title: "receive(completion:)"
path: /documentation/combine/subscribers/assign/receive(completion:)
url: https://developer.apple.com/documentation/combine/subscribers/assign/receive(completion:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(completion:)

*Instance Method*

Tells the subscriber that the publisher has completed publishing, either normally or with an error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final func receive(completion: Subscribers.Completion<Never>)
```

## Parameters

- `completion`: A [`Subscribers.Completion`](../completion.md) case indicating whether publishing completed normally or with an error.

## See Also

### Receiving life cycle events

- [`receive(subscription:)`](receive(subscription_)~ff78dc.md) — Tells the subscriber that it has successfully subscribed to the publisher and may request items.
