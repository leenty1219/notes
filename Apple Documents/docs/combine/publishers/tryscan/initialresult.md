---
title: "initialResult"
path: /documentation/combine/publishers/tryscan/initialresult
url: https://developer.apple.com/documentation/combine/publishers/tryscan/initialresult
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# initialResult

*Instance Property*

The previous result returned by the `nextPartialResult` closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let initialResult: Output
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher that this publisher receives elements from.
- [`nextPartialResult`](nextpartialresult.md) — An error-throwing closure that takes as its arguments the previous value returned by the closure and the next element emitted from the upstream publisher.
