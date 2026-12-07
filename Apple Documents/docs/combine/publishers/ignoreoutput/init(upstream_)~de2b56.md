---
title: "init(upstream:)"
path: /documentation/combine/publishers/ignoreoutput/init(upstream:)
url: https://developer.apple.com/documentation/combine/publishers/ignoreoutput/init(upstream:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:)

*Initializer*

Creates a publisher that ignores all upstream elements, but passes along the upstream publisher’s completion state (finish or failed).

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
