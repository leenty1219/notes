---
title: "upstream"
path: /documentation/combine/publishers/tryreduce/upstream
url: https://developer.apple.com/documentation/combine/publishers/tryreduce/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher from which this publisher receives elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`initial`](initial.md) — The initial value provided on the first-use of the closure.
- [`nextPartialResult`](nextpartialresult.md) — An error-throwing closure that takes the previously-accumulated value and the next element from the upstream to produce a new value.
