---
title: "isIncluded"
path: /documentation/combine/publishers/filter/isincluded
url: https://developer.apple.com/documentation/combine/publishers/filter/isincluded
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isIncluded

*Instance Property*

A closure that indicates whether to republish an element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let isIncluded: (Upstream.Output) -> Bool
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
