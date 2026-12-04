---
title: "nextPartialResult"
path: /documentation/combine/publishers/tryreduce/nextpartialresult
url: https://developer.apple.com/documentation/combine/publishers/tryreduce/nextpartialresult
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# nextPartialResult

*Instance Property*

An error-throwing closure that takes the previously-accumulated value and the next element from the upstream to produce a new value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let nextPartialResult: (Output, Upstream.Output) throws -> Output
```

## Discussion

If this closure throws an error, the publisher fails and passes the error to its subscriber.

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`initial`](initial.md) — The initial value provided on the first-use of the closure.
