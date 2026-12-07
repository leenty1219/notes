---
title: "maxPublishers"
path: /documentation/combine/publishers/flatmap/maxpublishers
url: https://developer.apple.com/documentation/combine/publishers/flatmap/maxpublishers
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# maxPublishers

*Instance Property*

The maximum number of concurrent publisher subscriptions

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let maxPublishers: Subscribers.Demand
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`transform`](transform.md) — A closure that takes an element as a parameter and returns a publisher that produces elements of that type.
