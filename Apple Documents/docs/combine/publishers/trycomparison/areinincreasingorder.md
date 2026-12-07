---
title: "areInIncreasingOrder"
path: /documentation/combine/publishers/trycomparison/areinincreasingorder
url: https://developer.apple.com/documentation/combine/publishers/trycomparison/areinincreasingorder
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# areInIncreasingOrder

*Instance Property*

A closure that receives two elements and returns true if they are in increasing order.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let areInIncreasingOrder: (Upstream.Output, Upstream.Output) throws -> Bool
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives its elements.
