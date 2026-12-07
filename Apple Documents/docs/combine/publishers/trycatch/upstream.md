---
title: "upstream"
path: /documentation/combine/publishers/trycatch/upstream
url: https://developer.apple.com/documentation/combine/publishers/trycatch/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher from which this publisher receives its elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`handler`](handler.md) — A closure that accepts the upstream failure as input and either returns a publisher to replace the upstream publisher or throws an error.
