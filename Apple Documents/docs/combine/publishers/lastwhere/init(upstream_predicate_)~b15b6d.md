---
title: "init(upstream:predicate:)"
path: /documentation/combine/publishers/lastwhere/init(upstream:predicate:)
url: https://developer.apple.com/documentation/combine/publishers/lastwhere/init(upstream:predicate:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:predicate:)

*Initializer*

Creates a publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies a predicate closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, predicate: @escaping (Publishers.LastWhere<Upstream>.Output) -> Bool)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `predicate`: The closure that determines whether to publish an element.
