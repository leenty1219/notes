---
title: "send(subscription:)"
path: /documentation/combine/subject/send(subscription:)
url: https://developer.apple.com/documentation/combine/subject/send(subscription:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# send(subscription:)

*Instance Method*

Sends a subscription to the subscriber.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func send(subscription: any Subscription)
```

## Parameters

- `subscription`: The subscription instance through which the subscriber can request elements.

## Discussion

This call provides the [`Subject`](../subject.md) an opportunity to establish demand for any new upstream subscriptions.

## See Also

### Delivering life cycle events to subscribers

- [`send(completion:)`](send(completion_)~649b9f.md) — Sends a completion signal to the subscriber.
