---
title: "init(upstream:count:)"
path: /documentation/combine/publishers/drop/init(upstream:count:)
url: https://developer.apple.com/documentation/combine/publishers/drop/init(upstream:count:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:count:)

*Initializer*

Creates a publisher that omits a specified number of elements before republishing later elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, count: Int)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `count`: The number of elements to drop.
