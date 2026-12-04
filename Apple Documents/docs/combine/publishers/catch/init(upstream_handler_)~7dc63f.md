---
title: "init(upstream:handler:)"
path: /documentation/combine/publishers/catch/init(upstream:handler:)
url: https://developer.apple.com/documentation/combine/publishers/catch/init(upstream:handler:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:handler:)

*Initializer*

Creates a publisher that handles errors from an upstream publisher by replacing the failed publisher with another publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, handler: @escaping (Upstream.Failure) -> NewPublisher)
```

## Parameters

- `upstream`: The publisher from which this publisher receives its elements.
- `handler`: A closure that accepts the upstream failure as input and returns a publisher to replace the upstream publisher.
