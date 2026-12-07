---
title: "init(upstream:count:)"
path: /documentation/combine/publishers/collectbycount/init(upstream:count:)
url: https://developer.apple.com/documentation/combine/publishers/collectbycount/init(upstream:count:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:count:)

*Initializer*

Creates a publisher that buffers a maximum number of items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, count: Int)
```

## Parameters

- `upstream`: The publisher that this publisher receives elements from.
- `count`: The maximum number of received elements to buffer before publishing.
