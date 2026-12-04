---
title: "init(upstream:predicate:)"
path: /documentation/combine/publishers/dropwhile/init(upstream:predicate:)
url: https://developer.apple.com/documentation/combine/publishers/dropwhile/init(upstream:predicate:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:predicate:)

*Initializer*

Creates a publisher that omits elements from an upstream publisher until a given closure returns false.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, predicate: @escaping (Publishers.DropWhile<Upstream>.Output) -> Bool)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `predicate`: The closure that indicates whether to drop the element.
