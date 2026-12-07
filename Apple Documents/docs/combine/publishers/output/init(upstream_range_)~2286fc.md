---
title: "init(upstream:range:)"
path: /documentation/combine/publishers/output/init(upstream:range:)
url: https://developer.apple.com/documentation/combine/publishers/output/init(upstream:range:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:range:)

*Initializer*

Creates a publisher that publishes elements specified by a range.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, range: CountableRange<Int>)
```

## Parameters

- `upstream`: The publisher from which this publisher receives its elements.
- `range`: The range of elements to publish.
