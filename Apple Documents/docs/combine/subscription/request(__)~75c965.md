---
title: "request(_:)"
path: /documentation/combine/subscription/request(_:)
url: https://developer.apple.com/documentation/combine/subscription/request(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# request(_:)

*Instance Method*

Tells a publisher that it may send more values to the subscriber.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func request(_ demand: Subscribers.Demand)
```

## Mentioned in

- [Processing Published Elements with Subscribers](../processing-published-elements-with-subscribers.md)

## See Also

### Requesting elements

- [`Subscribers.Demand`](../subscribers/demand.md) — A requested number of items, sent to a publisher from a subscriber through the subscription.
