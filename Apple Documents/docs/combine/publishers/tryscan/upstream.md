---
title: "upstream"
path: /documentation/combine/publishers/tryscan/upstream
url: https://developer.apple.com/documentation/combine/publishers/tryscan/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher that this publisher receives elements from.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`initialResult`](initialresult.md) — The previous result returned by the `nextPartialResult` closure.
- [`nextPartialResult`](nextpartialresult.md) — An error-throwing closure that takes as its arguments the previous value returned by the closure and the next element emitted from the upstream publisher.
