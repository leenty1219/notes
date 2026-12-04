---
title: "predicate"
path: /documentation/combine/publishers/containswhere/predicate
url: https://developer.apple.com/documentation/combine/publishers/containswhere/predicate
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# predicate

*Instance Property*

The closure that determines whether the publisher should consider an element as a match.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let predicate: (Upstream.Output) -> Bool
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
