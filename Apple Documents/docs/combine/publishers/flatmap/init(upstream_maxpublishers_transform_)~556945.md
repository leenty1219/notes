---
title: "init(upstream:maxPublishers:transform:)"
path: /documentation/combine/publishers/flatmap/init(upstream:maxpublishers:transform:)
url: https://developer.apple.com/documentation/combine/publishers/flatmap/init(upstream:maxpublishers:transform:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:maxPublishers:transform:)

*Initializer*

Creates a publisher that transforms elements from an upstream publisher into a new publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, maxPublishers: Subscribers.Demand, transform: @escaping (Upstream.Output) -> NewPublisher)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `maxPublishers`: The maximum number of concurrent publisher subscriptions.
- `transform`: A closure that takes an element as a parameter and returns a publisher that produces elements of that type.
