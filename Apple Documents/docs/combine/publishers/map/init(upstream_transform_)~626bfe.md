---
title: "init(upstream:transform:)"
path: /documentation/combine/publishers/map/init(upstream:transform:)
url: https://developer.apple.com/documentation/combine/publishers/map/init(upstream:transform:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:transform:)

*Initializer*

Creates a publisher that transforms all elements from the upstream publisher with a provided closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, transform: @escaping (Upstream.Output) -> Output)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `transform`: The closure that transforms elements from the upstream publisher.
