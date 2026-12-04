---
title: "handler"
path: /documentation/combine/publishers/catch/handler
url: https://developer.apple.com/documentation/combine/publishers/catch/handler
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# handler

*Instance Property*

A closure that accepts the upstream failure as input and returns a publisher to replace the upstream publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let handler: (Upstream.Failure) -> NewPublisher
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives its elements.
