---
title: "initial"
path: /documentation/combine/publishers/tryreduce/initial
url: https://developer.apple.com/documentation/combine/publishers/tryreduce/initial
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# initial

*Instance Property*

The initial value provided on the first-use of the closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let initial: Output
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`nextPartialResult`](nextpartialresult.md) — An error-throwing closure that takes the previously-accumulated value and the next element from the upstream to produce a new value.
