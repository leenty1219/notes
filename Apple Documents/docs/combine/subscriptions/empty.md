---
title: "empty"
path: /documentation/combine/subscriptions/empty
url: https://developer.apple.com/documentation/combine/subscriptions/empty
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# empty

*Type Property*

Returns the “empty” subscription.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var empty: any Subscription { get }
```

## Discussion

Use the empty subscription when you need a [`Subscription`](../subscription.md) that ignores requests and cancellation.
