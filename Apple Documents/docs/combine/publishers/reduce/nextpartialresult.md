---
title: "nextPartialResult"
path: /documentation/combine/publishers/reduce/nextpartialresult
url: https://developer.apple.com/documentation/combine/publishers/reduce/nextpartialresult
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# nextPartialResult

*Instance Property*

A closure that takes the previously-accumulated value and the next element from the upstream publisher to produce a new value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let nextPartialResult: (Output, Upstream.Output) -> Output
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`initial`](initial.md) — The initial value provided on the first invocation of the closure.
