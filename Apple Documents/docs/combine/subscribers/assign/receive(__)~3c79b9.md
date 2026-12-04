---
title: "receive(_:)"
path: /documentation/combine/subscribers/assign/receive(_:)
url: https://developer.apple.com/documentation/combine/subscribers/assign/receive(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(_:)

*Instance Method*

Tells the subscriber that the publisher has produced an element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final func receive(_ value: Input) -> Subscribers.Demand
```

## Discussion

A [`Subscribers.Demand`](../demand.md) instance indicating how many more elements the subscriber expects to receive.
